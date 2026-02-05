use axum::{
    extract::Path,
    http::StatusCode,
    Json,
};
use db_mask_core::{config::MaskingRule, PresetManager, ScriptPreset};

use crate::error::{ApiError, ApiResult};
use crate::models::{MaskRule, PresetListResponse, PresetRequest, PresetResponse};

/// 預設檔案路徑
const PRESET_FILE: &str = "config/script-presets.json";

/// 列出所有預設腳本
pub async fn list_presets() -> ApiResult<Json<PresetListResponse>> {
    let manager = PresetManager::new(PRESET_FILE)
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    let presets = manager
        .load_all()
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    let response_presets = presets
        .into_iter()
        .map(|p| PresetResponse {
            id: p.id,
            system_name: p.system_name,
            scenario_name: p.scenario_name,
            source_connection: p.source_connection,
            target_connection: p.target_connection,
            in_place: p.in_place,
            rules: p.rules.into_iter().map(convert_rule_to_api).collect(),
            created_at: p.created_at,
            updated_at: p.updated_at,
        })
        .collect();

    Ok(Json(PresetListResponse {
        presets: response_presets,
    }))
}

/// 取得單一預設腳本
pub async fn get_preset(Path(id): Path<String>) -> ApiResult<Json<PresetResponse>> {
    let manager = PresetManager::new(PRESET_FILE)
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    let preset = manager
        .get(&id)
        .map_err(|e| ApiError::InternalError(e.to_string()))?
        .ok_or_else(|| ApiError::NotFound(format!("找不到預設: {}", id)))?;

    Ok(Json(PresetResponse {
        id: preset.id,
        system_name: preset.system_name,
        scenario_name: preset.scenario_name,
        source_connection: preset.source_connection,
        target_connection: preset.target_connection,
        in_place: preset.in_place,
        rules: preset.rules.into_iter().map(convert_rule_to_api).collect(),
        created_at: preset.created_at,
        updated_at: preset.updated_at,
    }))
}

/// 新增預設腳本
pub async fn create_preset(
    Json(payload): Json<PresetRequest>,
) -> ApiResult<(StatusCode, Json<PresetResponse>)> {
    let manager = PresetManager::new(PRESET_FILE)
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    // 驗證輸入
    validate_preset_request(&payload)?;

    // 生成 ID
    let id = payload.id.unwrap_or_else(|| {
        format!(
            "{}-{}",
            payload.system_name.replace(' ', "-").to_lowercase(),
            payload.scenario_name.replace(' ', "-").to_lowercase()
        )
    });

    let preset = ScriptPreset {
        id,
        system_name: payload.system_name,
        scenario_name: payload.scenario_name,
        source_connection: payload.source_connection,
        target_connection: payload.target_connection,
        in_place: payload.in_place,
        rules: payload
            .rules
            .into_iter()
            .map(|r| convert_api_rule_to_core(&r))
            .collect::<ApiResult<Vec<_>>>()?,
        created_at: String::new(),
        updated_at: String::new(),
    };

    let created = manager
        .add(preset)
        .map_err(|e| ApiError::InvalidRequest(e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(PresetResponse {
            id: created.id,
            system_name: created.system_name,
            scenario_name: created.scenario_name,
            source_connection: created.source_connection,
            target_connection: created.target_connection,
            in_place: created.in_place,
            rules: created.rules.into_iter().map(convert_rule_to_api).collect(),
            created_at: created.created_at,
            updated_at: created.updated_at,
        }),
    ))
}

/// 更新預設腳本
pub async fn update_preset(
    Path(id): Path<String>,
    Json(payload): Json<PresetRequest>,
) -> ApiResult<Json<PresetResponse>> {
    let manager = PresetManager::new(PRESET_FILE)
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    // 驗證輸入
    validate_preset_request(&payload)?;

    let preset = ScriptPreset {
        id: id.clone(),
        system_name: payload.system_name,
        scenario_name: payload.scenario_name,
        source_connection: payload.source_connection,
        target_connection: payload.target_connection,
        in_place: payload.in_place,
        rules: payload
            .rules
            .into_iter()
            .map(|r| convert_api_rule_to_core(&r))
            .collect::<ApiResult<Vec<_>>>()?,
        created_at: String::new(),
        updated_at: String::new(),
    };

    let updated = manager
        .update(&id, preset)
        .map_err(|e| ApiError::NotFound(e.to_string()))?;

    Ok(Json(PresetResponse {
        id: updated.id,
        system_name: updated.system_name,
        scenario_name: updated.scenario_name,
        source_connection: updated.source_connection,
        target_connection: updated.target_connection,
        in_place: updated.in_place,
        rules: updated.rules.into_iter().map(convert_rule_to_api).collect(),
        created_at: updated.created_at,
        updated_at: updated.updated_at,
    }))
}

/// 刪除預設腳本
pub async fn delete_preset(Path(id): Path<String>) -> ApiResult<StatusCode> {
    let manager = PresetManager::new(PRESET_FILE)
        .map_err(|e| ApiError::InternalError(e.to_string()))?;

    manager
        .delete(&id)
        .map_err(|e| ApiError::NotFound(e.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

// 輔助函數：轉換 Core 規則到 API 規則
fn convert_rule_to_api(rule: MaskingRule) -> MaskRule {
    MaskRule {
        table_name: rule.table_name,
        column_name: rule.column_name,
        mask_type: rule.mask_type,
        enabled: rule.enabled,
    }
}

// 輔助函數：轉換 API 規則到 Core 規則
fn convert_api_rule_to_core(rule: &MaskRule) -> ApiResult<MaskingRule> {
    Ok(MaskingRule {
        table_name: rule.table_name.clone(),
        column_name: rule.column_name.clone(),
        mask_type: rule.mask_type.clone(),
        enabled: rule.enabled,
    })
}

// 驗證預設請求 (防止 XSS)
fn validate_preset_request(payload: &PresetRequest) -> ApiResult<()> {
    fn is_safe_str(s: &str) -> bool {
        // 僅允許英數字、中文、空格、底線、連字號、點
        s.chars().all(|c| {
            c.is_alphanumeric()
            || c == ' '
            || c == '_'
            || c == '-'
            || c == '.'
            || (c >= '\u{4E00}' && c <= '\u{9FFF}') // 中文範圍
        })
    }

    if !is_safe_str(&payload.system_name) {
        return Err(ApiError::InvalidRequest(
            "系統名稱包含非法字元".to_string(),
        ));
    }

    if !is_safe_str(&payload.scenario_name) {
        return Err(ApiError::InvalidRequest(
            "情境名稱包含非法字元".to_string(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::MaskRule;

    #[test]
    fn test_validate_preset_request_valid() {
        let payload = PresetRequest {
            id: None,
            system_name: "My System 123".to_string(),
            scenario_name: "Test-Scenario_01".to_string(),
            source_connection: "sqlite://test.db".to_string(),
            target_connection: None,
            in_place: false,
            rules: vec![],
        };
        assert!(validate_preset_request(&payload).is_ok());

        let payload_chinese = PresetRequest {
            id: None,
            system_name: "測試系統".to_string(),
            scenario_name: "場景一".to_string(),
            source_connection: "sqlite://test.db".to_string(),
            target_connection: None,
            in_place: false,
            rules: vec![],
        };
        assert!(validate_preset_request(&payload_chinese).is_ok());
    }

    #[test]
    fn test_validate_preset_request_invalid() {
        // XSS Payload
        let payload_xss = PresetRequest {
            id: None,
            system_name: "<script>alert(1)</script>".to_string(),
            scenario_name: "ValidName".to_string(),
            source_connection: "sqlite://test.db".to_string(),
            target_connection: None,
            in_place: false,
            rules: vec![],
        };
        assert!(validate_preset_request(&payload_xss).is_err());

        // SQL Injection chars
        let payload_sql = PresetRequest {
            id: None,
            system_name: "System'; DROP TABLE users; --".to_string(),
            scenario_name: "ValidName".to_string(),
            source_connection: "sqlite://test.db".to_string(),
            target_connection: None,
            in_place: false,
            rules: vec![],
        };
        assert!(validate_preset_request(&payload_sql).is_err());
    }
}

