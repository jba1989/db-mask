use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::MaskingRule;

/// 腳本預設配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptPreset {
    /// 唯一識別碼
    pub id: String,
    /// 系統名稱
    pub system_name: String,
    /// 情境名稱
    pub scenario_name: String,
    /// 來源資料庫連線字串
    #[serde(default)]
    pub source_connection: String,
    /// 目標資料庫連線字串（可選）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_connection: Option<String>,
    /// 是否就地覆寫
    #[serde(default)]
    pub in_place: bool,
    /// 遮罩規則
    pub rules: Vec<MaskingRule>,
    /// 創建時間
    #[serde(default = "default_timestamp")]
    pub created_at: String,
    /// 更新時間
    #[serde(default = "default_timestamp")]
    pub updated_at: String,
}

fn default_timestamp() -> String {
    chrono::Utc::now().to_rfc3339()
}

/// 預設腳本容器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetCollection {
    pub presets: Vec<ScriptPreset>,
}

impl Default for PresetCollection {
    fn default() -> Self {
        Self {
            presets: Vec::new(),
        }
    }
}

/// 預設腳本管理器
pub struct PresetManager {
    file_path: PathBuf,
}

impl PresetManager {
    /// 創建新的管理器
    pub fn new<P: AsRef<Path>>(file_path: P) -> Result<Self> {
        let path = file_path.as_ref().to_path_buf();

        // 確保目錄存在
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .context("無法創建配置目錄")?;
        }

        // 如果檔案不存在，創建空的預設集合
        if !path.exists() {
            let empty = PresetCollection::default();
            let json = serde_json::to_string_pretty(&empty)?;
            fs::write(&path, json)
                .context("無法創建預設檔案")?;
        }

        Ok(Self { file_path: path })
    }

    /// 讀取所有預設
    pub fn load_all(&self) -> Result<Vec<ScriptPreset>> {
        let content = fs::read_to_string(&self.file_path)
            .context("無法讀取預設檔案")?;
        let collection: PresetCollection = serde_json::from_str(&content)
            .context("無法解析預設檔案")?;
        Ok(collection.presets)
    }

    /// 取得單一預設
    pub fn get(&self, id: &str) -> Result<Option<ScriptPreset>> {
        let presets = self.load_all()?;
        Ok(presets.into_iter().find(|p| p.id == id))
    }

    /// 新增預設
    pub fn add(&self, mut preset: ScriptPreset) -> Result<ScriptPreset> {
        let mut presets = self.load_all()?;

        // 檢查 ID 是否重複
        if presets.iter().any(|p| p.id == preset.id) {
            anyhow::bail!("預設 ID 已存在: {}", preset.id);
        }

        // 設定時間戳記
        let now = chrono::Utc::now().to_rfc3339();
        preset.created_at = now.clone();
        preset.updated_at = now;

        presets.push(preset.clone());
        self.save_all(&presets)?;
        Ok(preset)
    }

    /// 更新預設
    pub fn update(&self, id: &str, mut updated: ScriptPreset) -> Result<ScriptPreset> {
        let mut presets = self.load_all()?;

        let index = presets.iter().position(|p| p.id == id)
            .ok_or_else(|| anyhow::anyhow!("找不到預設: {}", id))?;

        // 保留創建時間，更新修改時間
        updated.created_at = presets[index].created_at.clone();
        updated.updated_at = chrono::Utc::now().to_rfc3339();
        updated.id = id.to_string();

        presets[index] = updated.clone();
        self.save_all(&presets)?;
        Ok(updated)
    }

    /// 刪除預設
    pub fn delete(&self, id: &str) -> Result<()> {
        let mut presets = self.load_all()?;
        let original_len = presets.len();

        presets.retain(|p| p.id != id);

        if presets.len() == original_len {
            anyhow::bail!("找不到預設: {}", id);
        }

        self.save_all(&presets)?;
        Ok(())
    }

    /// 儲存所有預設
    fn save_all(&self, presets: &[ScriptPreset]) -> Result<()> {
        let collection = PresetCollection {
            presets: presets.to_vec(),
        };
        let json = serde_json::to_string_pretty(&collection)?;
        fs::write(&self.file_path, json)
            .context("無法寫入預設檔案")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_preset_manager() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("presets.json");

        let manager = PresetManager::new(&file_path).unwrap();

        // 新增預設
        let preset = ScriptPreset {
            id: "test-1".to_string(),
            system_name: "系統A".to_string(),
            scenario_name: "情境1".to_string(),
            source_connection: "postgresql://localhost/test".to_string(),
            target_connection: None,
            in_place: true,
            rules: vec![],
            created_at: String::new(),
            updated_at: String::new(),
        };

        let added = manager.add(preset).unwrap();
        assert!(!added.created_at.is_empty());

        // 讀取所有
        let all = manager.load_all().unwrap();
        assert_eq!(all.len(), 1);

        // 取得單一
        let found = manager.get("test-1").unwrap();
        assert!(found.is_some());

        // 更新
        let mut updated = found.unwrap();
        updated.scenario_name = "情境2".to_string();
        manager.update("test-1", updated).unwrap();

        let found = manager.get("test-1").unwrap().unwrap();
        assert_eq!(found.scenario_name, "情境2");

        // 刪除
        manager.delete("test-1").unwrap();
        let all = manager.load_all().unwrap();
        assert_eq!(all.len(), 0);
    }
}
