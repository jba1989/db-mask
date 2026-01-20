use serde::{Deserialize, Serialize};
use crate::masker::MaskType;
use anyhow::Result;

/// 遮罩設定檔
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskingConfig {
    /// 遮罩規則
    pub rules: Vec<MaskingRule>,
}

/// 單一遮罩規則
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskingRule {
    /// 資料表名稱
    pub table_name: String,
    /// 欄位名稱
    pub column_name: String,
    /// 遮罩類型
    pub mask_type: MaskType,
    /// 是否啟用
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

impl MaskingConfig {
    /// 從 JSON 字串載入設定
    pub fn from_json(json: &str) -> Result<Self> {
        let config = serde_json::from_str(json)?;
        Ok(config)
    }

    /// 轉換為 JSON 字串
    pub fn to_json(&self) -> Result<String> {
        let json = serde_json::to_string_pretty(self)?;
        Ok(json)
    }

    /// 從 TOML 字串載入設定
    pub fn from_toml(toml_str: &str) -> Result<Self> {
        let config = toml::from_str(toml_str)?;
        Ok(config)
    }

    /// 取得特定資料表和欄位的遮罩規則
    pub fn get_rule(&self, table: &str, column: &str) -> Option<&MaskingRule> {
        self.rules.iter().find(|rule| {
            rule.enabled && rule.table_name == table && rule.column_name == column
        })
    }

    /// 新增規則
    pub fn add_rule(&mut self, rule: MaskingRule) {
        self.rules.push(rule);
    }

    /// 移除規則
    pub fn remove_rule(&mut self, table: &str, column: &str) {
        self.rules.retain(|rule| {
            !(rule.table_name == table && rule.column_name == column)
        });
    }

    /// 取得所有啟用的規則
    pub fn enabled_rules(&self) -> Vec<&MaskingRule> {
        self.rules.iter().filter(|rule| rule.enabled).collect()
    }
}

impl Default for MaskingConfig {
    fn default() -> Self {
        Self { rules: Vec::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_json() {
        let mut config = MaskingConfig::default();
        config.add_rule(MaskingRule {
            table_name: "users".to_string(),
            column_name: "name".to_string(),
            mask_type: MaskType::ChineseName,
            enabled: true,
        });

        let json = config.to_json().unwrap();
        println!("Config JSON:\n{}", json);

        let loaded = MaskingConfig::from_json(&json).unwrap();
        assert_eq!(loaded.rules.len(), 1);
    }

    #[test]
    fn test_get_rule() {
        let mut config = MaskingConfig::default();
        config.add_rule(MaskingRule {
            table_name: "users".to_string(),
            column_name: "email".to_string(),
            mask_type: MaskType::Email,
            enabled: true,
        });

        let rule = config.get_rule("users", "email");
        assert!(rule.is_some());

        let no_rule = config.get_rule("users", "age");
        assert!(no_rule.is_none());
    }
}
