use axum::Json;
use db_mask_core::db::{DatabaseConfig, DatabaseConnector};

use crate::error::{ApiError, ApiResult};
use crate::models::{ColumnInfo, ScanRequest, ScanResponse, TableInfo};

pub async fn scan(Json(payload): Json<ScanRequest>) -> ApiResult<Json<ScanResponse>> {
    // 解析連線字串
    let config = parse_connection_string(&payload.connection_string)?;

    let connector = DatabaseConnector::connect(&config)
        .await
        .map_err(|e| ApiError::DatabaseConnection(e.to_string()))?;

    let tables_names = connector
        .get_tables()
        .await
        .map_err(|e| ApiError::DatabaseOperation(e.to_string()))?;

    let mut tables = Vec::new();

    for table_name in tables_names {
        let columns_info = connector
            .get_columns(&table_name)
            .await
            .map_err(|e| ApiError::DatabaseOperation(e.to_string()))?;

        let columns = columns_info
            .into_iter()
            .map(|col| ColumnInfo {
                name: col.column_name,
                data_type: col.data_type,
            })
            .collect();

        tables.push(TableInfo {
            name: table_name,
            columns,
        });
    }

    Ok(Json(ScanResponse { tables }))
}

// 簡單的連線字串解析
pub fn parse_connection_string(conn_str: &str) -> ApiResult<DatabaseConfig> {
    use db_mask_core::db::DatabaseType;

    if conn_str.starts_with("postgresql://") || conn_str.starts_with("postgres://") {
        // 從連線字串解析各部分
        // postgresql://user:pass@host:port/database
        let url = url::Url::parse(conn_str)
            .map_err(|e| ApiError::InvalidRequest(format!("無效的連線字串: {}", e)))?;

        let host = url
            .host_str()
            .ok_or_else(|| ApiError::InvalidRequest("缺少主機名".to_string()))?
            .to_string();

        let port = url.port().unwrap_or(5432);

        let username = url.username().to_string();
        let password = url.password().map(|s| s.to_string());

        let database = url
            .path()
            .trim_start_matches('/')
            .to_string();

        Ok(DatabaseConfig {
            db_type: DatabaseType::PostgreSQL,
            host: Some(host),
            port: Some(port),
            username: Some(username),
            password,
            database,
        })
    } else if conn_str.starts_with("mysql://") {
        let url = url::Url::parse(conn_str)
            .map_err(|e| ApiError::InvalidRequest(format!("無效的連線字串: {}", e)))?;

        let host = url
            .host_str()
            .ok_or_else(|| ApiError::InvalidRequest("缺少主機名".to_string()))?
            .to_string();

        let port = url.port().unwrap_or(3306);
        let username = url.username().to_string();
        let password = url.password().map(|s| s.to_string());
        let database = url.path().trim_start_matches('/').to_string();

        Ok(DatabaseConfig {
            db_type: DatabaseType::MySQL,
            host: Some(host),
            port: Some(port),
            username: Some(username),
            password,
            database,
        })
    } else if conn_str.starts_with("sqlite://") || conn_str.ends_with(".db") {
        Ok(DatabaseConfig {
            db_type: DatabaseType::SQLite,
            host: None,
            port: None,
            username: None,
            password: None,
            database: conn_str.trim_start_matches("sqlite://").to_string(),
        })
    } else {
        Err(ApiError::InvalidRequest(
            "不支援的資料庫類型，請使用 postgresql://, mysql:// 或 sqlite://".to_string(),
        ))
    }
}
