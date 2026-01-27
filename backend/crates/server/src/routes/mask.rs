use axum::Json;
use db_mask_core::{config::MaskingRule, db::DatabaseConnector, MaskingConfig};
use std::time::Instant;

use crate::error::{ApiError, ApiResult};
use crate::models::{MaskRequest, MaskResponse};
use crate::routes::scan::parse_connection_string;

pub async fn mask(Json(payload): Json<MaskRequest>) -> ApiResult<Json<MaskResponse>> {
    let start = Instant::now();

    // 決定目標資料庫
    let target_conn_str = if let Some(target) = &payload.target {
        // 空字串視為未設置
        if target.is_empty() {
            if payload.in_place.unwrap_or(false) {
                payload.source.clone()
            } else {
                return Err(ApiError::InvalidRequest(
                    "必須指定 target 或設定 in_place=true".to_string(),
                ));
            }
        } else {
            // 如果有指定 target，則連線到 target 資料庫進行操作
            // 假設 target 資料庫已經是 source 的複製
            target.clone()
        }
    } else if payload.in_place.unwrap_or(false) {
        // 如果指定 in_place，則直接修改 source
        payload.source.clone()
    } else {
        return Err(ApiError::InvalidRequest(
            "必須指定 target 或設定 in_place=true".to_string(),
        ));
    };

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

    // 連接資料庫
    let db_config = parse_connection_string(&target_conn_str)?;
    let connector = DatabaseConnector::connect(&db_config)
        .await
        .map_err(|e| ApiError::DatabaseConnection(format!("目標資料庫: {}", e)))?;

    // 實際執行遮罩
    let rows_processed = process_masking(connector, &config).await?;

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

// 處理遮罩
async fn process_masking(
    connector: DatabaseConnector,
    config: &MaskingConfig,
) -> ApiResult<usize> {
    let enabled_rules = config.enabled_rules();
    tracing::info!("開始處理遮罩，共 {} 條啟用規則", enabled_rules.len());

    // 從環境變數讀取批次大小
    let batch_size = std::env::var("MASK_BATCH_SIZE")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(500);
    tracing::info!("使用批次大小: {}", batch_size);

    // 從環境變數讀取平行 worker 數
    let workers = std::env::var("MASK_PARALLEL_WORKERS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(4); // 上限 4

    // 判斷是否啟用平行處理
    if enabled_rules.len() > 5 && workers > 0 {
        tracing::info!("啟用平行處理，worker 數: {}", workers);
        process_masking_parallel(connector, enabled_rules, batch_size, workers).await
    } else {
        tracing::info!("使用序列處理");
        process_masking_sequential(connector, enabled_rules, batch_size).await
    }
}

// 序列處理（原有邏輯）
async fn process_masking_sequential(
    connector: DatabaseConnector,
    enabled_rules: Vec<&db_mask_core::config::MaskingRule>,
    batch_size: usize,
) -> ApiResult<usize> {
    use db_mask_core::masker::Masker;

    let mut total_rows = 0;

    for rule in enabled_rules {
        tracing::info!("處理規則: table={}, column={}, mask_type={:?}",
            rule.table_name, rule.column_name, rule.mask_type);
        // 1. 取得主鍵
        let pk_col = match connector.get_primary_key(&rule.table_name).await {
            Ok(pk) => pk,
            Err(e) => {
                tracing::warn!("跳過資料表 {}: {}", rule.table_name, e);
                continue;
            }
        };

        // 2. 讀取資料
        let rows = connector
            .fetch_column_values(&rule.table_name, &pk_col, &rule.column_name)
            .await
            .map_err(|e| ApiError::DatabaseOperation(e.to_string()))?;

        tracing::info!("從 {}.{} 讀取到 {} 筆資料", rule.table_name, rule.column_name, rows.len());

        // 3. 批次處理資料
        let updates: Vec<(String, String)> = rows
            .iter()
            .map(|(id, original_val)| {
                let masked_val = Masker::mask_value(original_val, &rule.mask_type);
                (id.clone(), masked_val)
            })
            .collect();

        // 4. 分批更新資料庫
        for chunk in updates.chunks(batch_size) {
            let affected = connector
                .batch_update_column_values(&rule.table_name, &pk_col, &rule.column_name, chunk)
                .await
                .map_err(|e| ApiError::DatabaseOperation(e.to_string()))?;

            total_rows += affected;
            tracing::debug!("批次更新 {} 筆資料", affected);
        }
    }

    tracing::info!("遮罩處理完成，總計處理 {} 筆資料", total_rows);
    Ok(total_rows)
}

// 平行處理
async fn process_masking_parallel(
    connector: DatabaseConnector,
    enabled_rules: Vec<&db_mask_core::config::MaskingRule>,
    batch_size: usize,
    workers: usize,
) -> ApiResult<usize> {
    use db_mask_core::masker::Masker;
    use futures::stream::{FuturesUnordered, StreamExt};
    use std::sync::Arc;
    use tokio::sync::Semaphore;

    let semaphore = Arc::new(Semaphore::new(workers));
    let connector = Arc::new(connector);

    let mut tasks = FuturesUnordered::new();

    for rule in enabled_rules {
        let sem = semaphore.clone();
        let conn = connector.clone();
        let rule = rule.clone();

        let task = async move {
            let _permit = sem.acquire().await.unwrap();

            tracing::info!("處理規則: table={}, column={}, mask_type={:?}",
                rule.table_name, rule.column_name, rule.mask_type);

            // 1. 取得主鍵
            let pk_col = match conn.get_primary_key(&rule.table_name).await {
                Ok(pk) => pk,
                Err(e) => {
                    tracing::warn!("跳過資料表 {}: {}", rule.table_name, e);
                    return Ok(0);
                }
            };

            // 2. 讀取資料
            let rows = conn
                .fetch_column_values(&rule.table_name, &pk_col, &rule.column_name)
                .await
                .map_err(|e| ApiError::DatabaseOperation(e.to_string()))?;

            tracing::info!("從 {}.{} 讀取到 {} 筆資料", rule.table_name, rule.column_name, rows.len());

            // 3. 批次處理資料
            let updates: Vec<(String, String)> = rows
                .iter()
                .map(|(id, original_val)| {
                    let masked_val = Masker::mask_value(original_val, &rule.mask_type);
                    (id.clone(), masked_val)
                })
                .collect();

            // 4. 分批更新資料庫
            let mut count = 0;
            for chunk in updates.chunks(batch_size) {
                let affected = conn
                    .batch_update_column_values(&rule.table_name, &pk_col, &rule.column_name, chunk)
                    .await
                    .map_err(|e| ApiError::DatabaseOperation(e.to_string()))?;

                count += affected;
                tracing::debug!("批次更新 {} 筆資料", affected);
            }

            Ok::<usize, ApiError>(count)
        };

        tasks.push(task);
    }

    let mut total_rows = 0;
    while let Some(result) = tasks.next().await {
        total_rows += result?;
    }

    tracing::info!("遮罩處理完成，總計處理 {} 筆資料", total_rows);
    Ok(total_rows)
}

