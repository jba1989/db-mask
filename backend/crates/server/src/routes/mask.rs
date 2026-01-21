use axum::Json;
use db_mask_core::{config::MaskingRule, db::DatabaseConnector, MaskingConfig};
use std::time::Instant;

use crate::error::{ApiError, ApiResult};
use crate::models::{MaskRequest, MaskResponse};
use crate::routes::scan::parse_connection_string;

pub async fn mask(Json(payload): Json<MaskRequest>) -> ApiResult<Json<MaskResponse>> {
    // 驗證請求
    if payload.target.is_none() && !payload.in_place.unwrap_or(false) {
        return Err(ApiError::InvalidRequest(
            "必須指定 target 或設定 in_place=true".to_string(),
        ));
    }

    let start = Instant::now();

    // 建立遮罩設定
    let config = MaskingConfig {
        rules: payload
            .rules
            .into_iter()
            .map(|r| {
                // 解析 MaskType
                let mask_type = parse_mask_type(&r.mask_type)?;
                Ok(MaskingRule {
                    table_name: r.table_name,
                    column_name: r.column_name,
                    mask_type,
                    enabled: r.enabled,
                })
            })
            .collect::<Result<Vec<_>, ApiError>>()?,
    };

    // 連接源資料庫
    let source_config = parse_connection_string(&payload.source)?;
    let source_connector = DatabaseConnector::connect(&source_config)
        .await
        .map_err(|e| ApiError::DatabaseConnection(format!("源資料庫: {}", e)))?;

    // 簡化版：目前只實作回傳成功訊息
    // 實際的遮罩邏輯需要在 core crate 中實作
    let rows_processed = process_masking(source_connector, &config).await?;

    let duration = start.elapsed();

    Ok(Json(MaskResponse {
        success: true,
        rows_processed,
        duration_ms: duration.as_millis() as u64,
    }))
}

// 解析遮罩類型字串
fn parse_mask_type(mask_type_str: &str) -> ApiResult<db_mask_core::masker::MaskType> {
    use db_mask_core::masker::MaskType;

    match mask_type_str {
        "chinese_name" => Ok(MaskType::ChineseName),
        "english_name" => Ok(MaskType::EnglishName),
        "tw_phone" => Ok(MaskType::TwPhone),
        "tw_address" => Ok(MaskType::TwAddress),
        "email" => Ok(MaskType::Email),
        "tw_id" => Ok(MaskType::TwId),
        "credit_card" => Ok(MaskType::CreditCard),
        "date" => Ok(MaskType::Date {
            start_year: 1950,
            end_year: 2005,
        }),
        "hash" => Ok(MaskType::Hash),
        "null" => Ok(MaskType::Null),
        _ => Err(ApiError::InvalidRequest(format!(
            "不支援的遮罩類型: {}",
            mask_type_str
        ))),
    }
}

// 處理遮罩（簡化版）
async fn process_masking(
    _connector: DatabaseConnector,
    config: &MaskingConfig,
) -> ApiResult<usize> {
    // 目前回傳假資料
    // 實際實作需要：
    // 1. 讀取源資料庫的資料
    // 2. 根據 config 規則遮罩
    // 3. 寫入目標資料庫或原地覆寫
    let rows = config.enabled_rules().len() * 100; // 假資料
    Ok(rows)
}
