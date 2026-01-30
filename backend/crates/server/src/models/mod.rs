use serde::{Deserialize, Serialize};

/// 掃描資料庫請求
#[derive(Debug, Deserialize)]
pub struct ScanRequest {
    pub connection_string: String,
}

/// 資料表資訊
#[derive(Debug, Serialize)]
pub struct TableInfo {
    pub name: String,
    pub columns: Vec<ColumnInfo>,
}

/// 欄位資訊
#[derive(Debug, Serialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
}

/// 掃描回應
#[derive(Debug, Serialize)]
pub struct ScanResponse {
    pub tables: Vec<TableInfo>,
}

/// 偵測機敏欄位請求
#[derive(Debug, Deserialize)]
pub struct DetectRequest {
    pub connection_string: String,
}

/// 機敏欄位資訊
#[derive(Debug, Serialize)]
pub struct SensitiveField {
    pub table: String,
    pub column: String,
    pub suggested_mask_type: db_mask_core::masker::MaskType,
    pub confidence: f32,
}

/// 偵測回應
#[derive(Debug, Serialize)]
pub struct DetectResponse {
    pub sensitive_fields: Vec<SensitiveField>,
}

/// 遮罩規則
#[derive(Debug, Deserialize, Serialize)]
pub struct MaskRule {
    pub table_name: String,
    pub column_name: String,
    pub mask_type: db_mask_core::masker::MaskType,
    pub enabled: bool,
}

/// 執行遮罩請求
#[derive(Debug, Deserialize)]
pub struct MaskRequest {
    pub source: String,
    pub target: Option<String>,
    pub in_place: Option<bool>,
    pub rules: Vec<MaskRule>,
}

/// 執行遮罩回應
#[derive(Debug, Serialize)]
pub struct MaskResponse {
    pub success: bool,
    pub rows_processed: usize,
    pub duration_ms: u64,
}

/// 遮罩類型資訊
#[derive(Debug, Serialize)]
pub struct MaskTypeInfo {
    #[serde(rename = "type")]
    pub type_name: String,
    pub description: String,
    pub example: String,
}

/// 遮罩類型列表回應
#[derive(Debug, Serialize)]
pub struct MaskTypesResponse {
    pub mask_types: Vec<MaskTypeInfo>,
}

/// 健康檢查回應
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

/// 預設腳本請求
#[derive(Debug, Deserialize)]
pub struct PresetRequest {
    pub id: Option<String>,
    pub system_name: String,
    pub scenario_name: String,
    pub source_connection: String,
    pub target_connection: Option<String>,
    #[serde(default)]
    pub in_place: bool,
    pub rules: Vec<MaskRule>,
}

/// 預設腳本回應
#[derive(Debug, Serialize)]
pub struct PresetResponse {
    pub id: String,
    pub system_name: String,
    pub scenario_name: String,
    pub source_connection: String,
    pub target_connection: Option<String>,
    pub in_place: bool,
    pub rules: Vec<MaskRule>,
    pub created_at: String,
    pub updated_at: String,
}

/// 預設腳本列表回應
#[derive(Debug, Serialize)]
pub struct PresetListResponse {
    pub presets: Vec<PresetResponse>,
}
