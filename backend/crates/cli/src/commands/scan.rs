use anyhow::{Result, Context};
use db_mask_core::{DatabaseConnector, db::DatabaseConfig};
use std::fs;
use tracing::info;

/// 掃描資料庫 schema
pub async fn execute(source: &str, output: &str) -> Result<()> {
    info!("開始掃描資料庫: {}", source);

    // 解析連線字串
    let config = parse_connection_string(source)?;

    // 連接資料庫
    let connector = DatabaseConnector::connect(&config)
        .await
        .context("無法連接資料庫")?;

    // 測試連線
    connector.test_connection().await?;
    info!("資料庫連線成功");

    // 取得所有欄位
    let columns = connector.get_all_columns().await?;
    info!("找到 {} 個欄位", columns.len());

    // 輸出 JSON
    let json = serde_json::to_string_pretty(&columns)?;
    fs::write(output, json)?;

    info!("Schema 已儲存至: {}", output);

    Ok(())
}

pub fn parse_connection_string(conn_str: &str) -> Result<DatabaseConfig> {
    use db_mask_core::db::DatabaseType;

    // 正規化連線字串（加上 :// 如果缺少）
    let normalized = if conn_str.contains("://") {
        conn_str.to_string()
    } else if conn_str.starts_with("postgresql:") {
        conn_str.replacen("postgresql:", "postgresql://", 1)
    } else if conn_str.starts_with("postgres:") {
        conn_str.replacen("postgres:", "postgres://", 1)
    } else if conn_str.starts_with("mysql:") {
        conn_str.replacen("mysql:", "mysql://", 1)
    } else {
        conn_str.to_string()
    };

    // SQLite 特殊處理
    if normalized.starts_with("sqlite://") {
        let db_path = normalized.strip_prefix("sqlite://").unwrap();
        return Ok(DatabaseConfig {
            db_type: DatabaseType::SQLite,
            host: None,
            port: None,
            username: None,
            password: None,
            database: db_path.to_string(),
        });
    }

    // 解析其他資料庫類型
    let (db_type, default_port) = if normalized.starts_with("postgresql://") || normalized.starts_with("postgres://") {
        (DatabaseType::PostgreSQL, 5432)
    } else if normalized.starts_with("mysql://") {
        (DatabaseType::MySQL, 3306)
    } else {
        anyhow::bail!("不支援的連線字串格式。支援格式：postgresql://, mysql://, sqlite://");
    };

    // 移除協議前綴
    let without_protocol = normalized
        .strip_prefix("postgresql://")
        .or_else(|| normalized.strip_prefix("postgres://"))
        .or_else(|| normalized.strip_prefix("mysql://"))
        .unwrap_or(&normalized);

    // 分割 @ 前後（用戶資訊 和 主機資訊）
    let parts: Vec<&str> = without_protocol.split('@').collect();

    let (username, password, host_part) = if parts.len() == 2 {
        // 格式: user[:pass]@host:port/db
        let user_info = parts[0];
        let user_parts: Vec<&str> = user_info.split(':').collect();
        let username = user_parts[0].to_string();
        let password = if user_parts.len() > 1 {
            user_parts[1].to_string()
        } else {
            String::new()
        };
        (Some(username), Some(password), parts[1])
    } else {
        // 格式: host:port/db (無用戶資訊)
        (None, None, without_protocol)
    };

    // 分割主機和資料庫 (host:port/database)
    let host_db_parts: Vec<&str> = host_part.split('/').collect();
    let host_port = host_db_parts[0];
    let database = if host_db_parts.len() > 1 {
        host_db_parts[1].to_string()
    } else {
        String::new()
    };

    // 分割主機和 port
    let host_port_parts: Vec<&str> = host_port.split(':').collect();
    let host = host_port_parts[0].to_string();
    let port = if host_port_parts.len() > 1 {
        host_port_parts[1].parse::<u16>()
            .unwrap_or(default_port)
    } else {
        default_port
    };

    Ok(DatabaseConfig {
        db_type,
        host: Some(host),
        port: Some(port),
        username,
        password,
        database,
    })
}
