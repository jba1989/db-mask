use anyhow::{Result, Context};
use db_mask_core::{DatabaseConnector, FieldDetector};
use std::fs;
use tracing::info;

/// 偵測機敏欄位
pub async fn execute(source: &str, output: Option<&str>) -> Result<()> {
    info!("開始偵測機敏欄位: {}", source);

    // 解析連線字串（使用 scan.rs 的函數）
    let config = super::scan::parse_connection_string(source)?;

    // 連接資料庫
    let connector = DatabaseConnector::connect(&config)
        .await
        .context("無法連接資料庫")?;

    // 取得所有欄位
    let columns = connector.get_all_columns().await?;
    info!("掃描 {} 個欄位", columns.len());

    // 偵測機敏欄位
    let detector = FieldDetector::new();
    let results = detector.detect_batch(
        columns
            .into_iter()
            .map(|c| (c.table_name, c.column_name, c.data_type))
            .collect(),
    );

    // 只保留有建議遮罩的欄位
    let sensitive_fields: Vec<_> = results
        .into_iter()
        .filter(|r| r.suggested_mask.is_some())
        .collect();

    info!("偵測到 {} 個機敏欄位", sensitive_fields.len());

    // 輸出結果
    let json = serde_json::to_string_pretty(&sensitive_fields)?;

    if let Some(output_path) = output {
        fs::write(output_path, &json)?;
        info!("偵測結果已儲存至: {}", output_path);
    } else {
        println!("{}", json);
    }

    Ok(())
}
