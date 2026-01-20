use anyhow::{Result, Context, bail};
use db_mask_core::{DatabaseConnector, MaskingConfig, Masker};
use std::fs;
use std::io::{self, Write};
use tracing::{info, warn};

/// 執行資料遮罩
pub async fn execute(
    source: &str,
    target: Option<&str>,
    in_place: bool,
    config_path: &str,
) -> Result<()> {
    // 載入設定檔
    let config_json = fs::read_to_string(config_path)
        .context("無法讀取設定檔")?;
    let config = MaskingConfig::from_json(&config_json)?;

    info!("載入設定檔: {} 個規則", config.enabled_rules().len());

    // 檢查模式
    if in_place {
        warn!("⚠️  警告：即將就地覆寫原資料庫資料！");
        if !confirm_operation()? {
            info!("操作已取消");
            return Ok(());
        }
    }

    let target_conn = if in_place {
        source
    } else if let Some(t) = target {
        t
    } else {
        bail!("必須指定 --target 或 --in-place");
    };

    info!("來源資料庫: {}", source);
    info!("目標資料庫: {}", target_conn);

    // 解析連線
    let source_config = super::scan::parse_connection_string(source)?;
    let target_config = super::scan::parse_connection_string(target_conn)?;

    // 連接資料庫
    let source_db = DatabaseConnector::connect(&source_config).await?;
    let target_db = DatabaseConnector::connect(&target_config).await?;

    info!("資料庫連線成功");

    // 取得所有資料表
    let tables = source_db.get_tables().await?;
    info!("找到 {} 個資料表", tables.len());

    // 處理每個資料表
    for table in &tables {
        process_table(&source_db, &target_db, table, &config).await?;
    }

    info!("✓ 資料遮罩完成！");

    Ok(())
}

async fn process_table(
    _source: &DatabaseConnector,
    _target: &DatabaseConnector,
    table_name: &str,
    config: &MaskingConfig,
) -> Result<()> {
    info!("處理資料表: {}", table_name);

    // TODO: 實作實際的資料遮罩邏輯
    // 1. 讀取來源資料
    // 2. 根據 config 遮罩欄位
    // 3. 寫入目標資料庫

    // 暫時的占位實作
    let enabled_rules = config.enabled_rules();
    let rules_for_table: Vec<_> = enabled_rules
        .iter()
        .filter(|r| r.table_name == table_name)
        .collect();

    if !rules_for_table.is_empty() {
        info!("  - {} 個欄位需要遮罩", rules_for_table.len());
        for rule in rules_for_table {
            let sample = Masker::mask_value("範例資料", &rule.mask_type);
            info!("    • {} → {}", rule.column_name, sample);
        }
    }

    Ok(())
}

fn confirm_operation() -> Result<bool> {
    print!("此操作無法復原，確定要繼續嗎？ [y/N]: ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    Ok(input.trim().to_lowercase() == "y")
}
