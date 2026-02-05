use sqlx::{Row, PgPool, MySqlPool, SqlitePool};
use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};

/// 資料庫類型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseType {
    PostgreSQL,
    MySQL,
    SQLite,
    MariaDB,
}

impl DatabaseType {
    /// 處理 SQL Identifier 跳脫 (防止 SQL Injection)
    pub fn escape(&self, name: &str) -> String {
        match self {
            DatabaseType::PostgreSQL | DatabaseType::SQLite => {
                format!("\"{}\"", name.replace('"', "\"\""))
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                format!("`{}`", name.replace('`', "``"))
            }
        }
    }
}

/// 資料庫連線設定
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub db_type: DatabaseType,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub database: String,
}

impl DatabaseConfig {
    /// 建立連線字串
    pub fn connection_string(&self) -> String {
        match self.db_type {
            DatabaseType::PostgreSQL => {
                format!(
                    "postgresql://{}:{}@{}:{}/{}",
                    self.username.as_ref().unwrap_or(&"postgres".to_string()),
                    self.password.as_ref().unwrap_or(&"".to_string()),
                    self.host.as_ref().unwrap_or(&"localhost".to_string()),
                    self.port.unwrap_or(5432),
                    self.database
                )
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                format!(
                    "mysql://{}:{}@{}:{}/{}",
                    self.username.as_ref().unwrap_or(&"root".to_string()),
                    self.password.as_ref().unwrap_or(&"".to_string()),
                    self.host.as_ref().unwrap_or(&"localhost".to_string()),
                    self.port.unwrap_or(3306),
                    self.database
                )
            }
            DatabaseType::SQLite => {
                format!("sqlite://{}", self.database)
            }
        }
    }
}

/// 資料表欄位資訊
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub table_name: String,
    pub column_name: String,
    pub data_type: String,
    pub is_nullable: bool,
}

/// Pool enum 包裝不同的資料庫連線池
enum DbPool {
    Postgres(PgPool),
    MySql(MySqlPool),
    Sqlite(SqlitePool),
}

/// 資料庫連接器
pub struct DatabaseConnector {
    pool: DbPool,
    db_type: DatabaseType,
}

impl DatabaseConnector {
    /// 處理 SQL Identifier 跳脫 (防止 SQL Injection)
    pub(crate) fn escape_identifier(&self, name: &str) -> String {
        self.db_type.escape(name)
    }

    /// 建立資料庫連線
    pub async fn connect(config: &DatabaseConfig) -> Result<Self> {
        let conn_str = config.connection_string();

        let pool = match config.db_type {
            DatabaseType::PostgreSQL => {
                let pg_pool = PgPool::connect(&conn_str)
                    .await
                    .context("無法連接 PostgreSQL 資料庫")?;
                DbPool::Postgres(pg_pool)
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                let mysql_pool = MySqlPool::connect(&conn_str)
                    .await
                    .context("無法連接 MySQL 資料庫")?;
                DbPool::MySql(mysql_pool)
            }
            DatabaseType::SQLite => {
                let sqlite_pool = SqlitePool::connect(&conn_str)
                    .await
                    .context("無法連接 SQLite 資料庫")?;
                DbPool::Sqlite(sqlite_pool)
            }
        };

        Ok(Self {
            pool,
            db_type: config.db_type.clone(),
        })
    }

    /// 測試連線
    pub async fn test_connection(&self) -> Result<bool> {
        match &self.pool {
            DbPool::Postgres(pool) => {
                sqlx::query("SELECT 1").fetch_one(pool).await?;
            }
            DbPool::MySql(pool) => {
                sqlx::query("SELECT 1").fetch_one(pool).await?;
            }
            DbPool::Sqlite(pool) => {
                sqlx::query("SELECT 1").fetch_one(pool).await?;
            }
        }
        Ok(true)
    }

    /// 取得所有資料表名稱
    pub async fn get_tables(&self) -> Result<Vec<String>> {
        let query = match self.db_type {
            DatabaseType::PostgreSQL => {
                "SELECT table_schema || '.' || table_name \
                 FROM information_schema.tables \
                 WHERE table_schema NOT IN ('information_schema', 'pg_catalog') \
                 ORDER BY table_schema, table_name"
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                "SELECT CAST(table_name AS CHAR) FROM information_schema.tables WHERE table_schema = DATABASE()"
            }
            DatabaseType::SQLite => {
                "SELECT name FROM sqlite_master WHERE type='table'"
            }
        };

        let tables = match &self.pool {
            DbPool::Postgres(pool) => {
                let rows = sqlx::query(query).fetch_all(pool).await?;
                rows.iter()
                    .map(|row| row.try_get(0).unwrap_or_default())
                    .collect()
            }
            DbPool::MySql(pool) => {
                let rows = sqlx::query(query).fetch_all(pool).await?;
                rows.iter()
                    .map(|row| row.try_get(0).unwrap_or_default())
                    .collect()
            }
            DbPool::Sqlite(pool) => {
                let rows = sqlx::query(query).fetch_all(pool).await?;
                rows.iter()
                    .map(|row| row.try_get(0).unwrap_or_default())
                    .collect()
            }
        };

        Ok(tables)
    }

    /// 取得資料表的所有欄位資訊
    pub async fn get_columns(&self, table_name: &str) -> Result<Vec<ColumnInfo>> {
        let query = match self.db_type {
            DatabaseType::PostgreSQL => {
                // Split schema.table
                let parts: Vec<&str> = table_name.split('.').collect();
                let (schema, table) = if parts.len() == 2 {
                    (parts[0], parts[1])
                } else {
                    ("public", table_name)
                };

                format!(
                    "SELECT column_name, data_type, is_nullable \
                     FROM information_schema.columns \
                     WHERE table_name = '{}' AND table_schema = '{}'",
                    table, schema
                )
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                format!(
                    "SELECT CAST(column_name AS CHAR), CAST(data_type AS CHAR), CAST(is_nullable AS CHAR) \
                     FROM information_schema.columns \
                     WHERE table_name = '{}' AND table_schema = DATABASE()",
                    table_name
                )
            }
            DatabaseType::SQLite => {
                format!("PRAGMA table_info({})", self.escape_identifier(table_name))
            }
        };

        let columns = match &self.pool {
            DbPool::Postgres(pool) => {
                let rows = sqlx::query(&query).fetch_all(pool).await?;
                rows.iter()
                    .map(|row| ColumnInfo {
                        table_name: table_name.to_string(),
                        column_name: row.try_get(0).unwrap_or_default(),
                        data_type: row.try_get(1).unwrap_or_default(),
                        is_nullable: row
                            .try_get::<String, _>(2)
                            .map(|s| s.to_lowercase() == "yes")
                            .unwrap_or(false),
                    })
                    .collect()
            }
            DbPool::MySql(pool) => {
                let rows = sqlx::query(&query).fetch_all(pool).await?;
                rows.iter()
                    .map(|row| ColumnInfo {
                        table_name: table_name.to_string(),
                        column_name: row.try_get(0).unwrap_or_default(),
                        data_type: row.try_get(1).unwrap_or_default(),
                        is_nullable: row
                            .try_get::<String, _>(2)
                            .map(|s| s.to_lowercase() == "yes")
                            .unwrap_or(false),
                    })
                    .collect()
            }
            DbPool::Sqlite(pool) => {
                let rows = sqlx::query(&query).fetch_all(pool).await?;
                rows.iter()
                    .map(|row| ColumnInfo {
                        table_name: table_name.to_string(),
                        column_name: row.try_get(1).unwrap_or_default(),
                        data_type: row.try_get(2).unwrap_or_default(),
                        is_nullable: row.try_get::<i32, _>(3).unwrap_or(0) == 0,
                    })
                    .collect()
            }
        };

        Ok(columns)
    }

    /// 取得所有資料表的欄位資訊
    pub async fn get_all_columns(&self) -> Result<Vec<ColumnInfo>> {
        let tables = self.get_tables().await?;
        let mut all_columns = Vec::new();

        for table in tables {
            let columns = self.get_columns(&table).await?;
            all_columns.extend(columns);
        }

        Ok(all_columns)
    }

    /// 取得資料表的主鍵欄位名稱
    pub async fn get_primary_key(&self, table_name: &str) -> Result<String> {
        match self.db_type {
            DatabaseType::PostgreSQL => {
                let query = "
                    SELECT a.attname
                    FROM   pg_index i
                    JOIN   pg_attribute a ON a.attrelid = i.indrelid
                                         AND a.attnum = ANY(i.indkey)
                    WHERE  i.indrelid = $1::regclass
                    AND    i.indisprimary
                ";
                if let DbPool::Postgres(pool) = &self.pool {
                    // Postgres regclass handles 'schema.table' correctly
                    let row = sqlx::query(query)
                        .bind(table_name)
                        .fetch_optional(pool)
                        .await?;
                    if let Some(row) = row {
                        return Ok(row.try_get(0)?);
                    }
                }
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                let query = "
                    SELECT COLUMN_NAME
                    FROM information_schema.COLUMNS
                    WHERE TABLE_SCHEMA = DATABASE()
                    AND TABLE_NAME = ?
                    AND COLUMN_KEY = 'PRI'
                ";
                if let DbPool::MySql(pool) = &self.pool {
                    let row = sqlx::query(query)
                        .bind(table_name)
                        .fetch_optional(pool)
                        .await?;
                    if let Some(row) = row {
                        return Ok(row.try_get(0)?);
                    }
                }
            }
            DatabaseType::SQLite => {
                // SQLite PRAGMA table_info returns pk > 0 for primary keys
                let query = format!("PRAGMA table_info({})", self.escape_identifier(table_name));
                if let DbPool::Sqlite(pool) = &self.pool {
                    let rows = sqlx::query(&query).fetch_all(pool).await?;
                    for row in rows {
                        let pk: i32 = row.try_get("pk")?;
                        if pk > 0 {
                            return Ok(row.try_get("name")?);
                        }
                    }
                }
            }
        }
        Err(anyhow::anyhow!("找不到資料表 {} 的主鍵", table_name))
    }

    /// 讀取資料表的主鍵和指定欄位值
    pub async fn fetch_column_values(
        &self,
        table_name: &str,
        pk_col: &str,
        col_name: &str,
    ) -> Result<Vec<(String, String)>> {
        let query = format!("SELECT {}, {} FROM {}",
            self.escape_identifier(pk_col),
            self.escape_identifier(col_name),
            self.escape_identifier(table_name)
        );

        match &self.pool {
            DbPool::Postgres(pool) => {
                let rows = sqlx::query(&query).fetch_all(pool).await?;
                let mut results = Vec::new();
                for row in rows {
                    let id: String = row.try_get::<String, _>(0)
                        .or_else(|_| row.try_get::<i64, _>(0).map(|i| i.to_string()))
                        .or_else(|_| row.try_get::<i32, _>(0).map(|i| i.to_string()))?;
                    let val: String = row.try_get::<String, _>(1).unwrap_or_default();
                    results.push((id, val));
                }
                Ok(results)
            }
            DbPool::MySql(pool) => {
                 let rows = sqlx::query(&query).fetch_all(pool).await?;
                let mut results = Vec::new();
                for row in rows {
                    let id: String = row.try_get::<String, _>(0)
                        .or_else(|_| row.try_get::<i64, _>(0).map(|i| i.to_string()))
                        .or_else(|_| row.try_get::<i32, _>(0).map(|i| i.to_string()))?;
                    let val: String = row.try_get::<String, _>(1).unwrap_or_default();
                    results.push((id, val));
                }
                Ok(results)
            }
            DbPool::Sqlite(pool) => {
                 let rows = sqlx::query(&query).fetch_all(pool).await?;
                let mut results = Vec::new();
                for row in rows {
                    let id: String = row.try_get::<String, _>(0)
                        .or_else(|_| row.try_get::<i64, _>(0).map(|i| i.to_string()))
                        .or_else(|_| row.try_get::<i32, _>(0).map(|i| i.to_string()))?;
                    let val: String = row.try_get::<String, _>(1).unwrap_or_default();
                    results.push((id, val));
                }
                Ok(results)
            }
        }
    }

    /// 更新單一欄位值
    pub async fn update_column_value(
        &self,
        table_name: &str,
        pk_col: &str,
        pk_val: &str,
        col_name: &str,
        new_val: &str,
    ) -> Result<()> {
        match &self.pool {
            DbPool::Postgres(pool) => {
                // Postgres 需要明確轉型，或者我們先假設都是 String
                 let query = format!(
                    "UPDATE {} SET {} = $1 WHERE {}::text = $2",
                    self.escape_identifier(table_name),
                    self.escape_identifier(col_name),
                    self.escape_identifier(pk_col)
                );
                sqlx::query(&query)
                    .bind(new_val)
                    .bind(pk_val)
                    .execute(pool)
                    .await?;
            }
            DbPool::MySql(pool) => {
                 let query = format!(
                    "UPDATE {} SET {} = ? WHERE {} = ?",
                    self.escape_identifier(table_name),
                    self.escape_identifier(col_name),
                    self.escape_identifier(pk_col)
                );
                sqlx::query(&query)
                    .bind(new_val)
                    .bind(pk_val)
                    .execute(pool)
                    .await?;
            }
            DbPool::Sqlite(pool) => {
                 let query = format!(
                    "UPDATE {} SET {} = ? WHERE {} = ?",
                    self.escape_identifier(table_name),
                    self.escape_identifier(col_name),
                    self.escape_identifier(pk_col)
                );
                sqlx::query(&query)
                    .bind(new_val)
                    .bind(pk_val)
                    .execute(pool)
                    .await?;
            }
        }
        Ok(())
    }

    /// 批次更新多個欄位值 (使用 CASE WHEN 語法)
    pub async fn batch_update_column_values(
        &self,
        table_name: &str,
        pk_col: &str,
        col_name: &str,
        updates: &[(String, String)],  // (pk_val, new_val)
    ) -> Result<usize> {
        if updates.is_empty() {
            return Ok(0);
        }

        // 對於小批次直接逐筆更新
        if updates.len() <= 5 {
            for (pk, val) in updates {
                self.update_column_value(table_name, pk_col, pk, col_name, val).await?;
            }
            return Ok(updates.len());
        }

        match &self.pool {
            DbPool::Postgres(pool) => {
                // 建構 CASE WHEN 語句
                let mut case_parts = Vec::new();
                let mut pk_values = Vec::new();
                for (pk, val) in updates {
                    case_parts.push(format!("WHEN {}::text = '{}' THEN '{}'",
                        self.escape_identifier(pk_col),
                        pk.replace('\'', "''"),
                        val.replace('\'', "''")
                    ));
                    pk_values.push(format!("'{}'", pk.replace('\'', "''")));
                }
                let query = format!(
                    "UPDATE {} SET {} = CASE {} ELSE {} END WHERE {}::text IN ({})",
                    self.escape_identifier(table_name),
                    self.escape_identifier(col_name),
                    case_parts.join(" "),
                    self.escape_identifier(col_name),
                    self.escape_identifier(pk_col),
                    pk_values.join(", ")
                );
                let result = sqlx::query(&query).execute(pool).await?;
                Ok(result.rows_affected() as usize)
            }
            DbPool::MySql(pool) => {
                let mut case_parts = Vec::new();
                let mut pk_values = Vec::new();
                for (pk, val) in updates {
                    case_parts.push(format!("WHEN {} = '{}' THEN '{}'",
                        self.escape_identifier(pk_col),
                        pk.replace('\'', "''"),
                        val.replace('\'', "''")
                    ));
                    pk_values.push(format!("'{}'", pk.replace('\'', "''")));
                }
                let query = format!(
                    "UPDATE {} SET {} = CASE {} ELSE {} END WHERE {} IN ({})",
                    self.escape_identifier(table_name),
                    self.escape_identifier(col_name),
                    case_parts.join(" "),
                    self.escape_identifier(col_name),
                    self.escape_identifier(pk_col),
                    pk_values.join(", ")
                );
                let result = sqlx::query(&query).execute(pool).await?;
                Ok(result.rows_affected() as usize)
            }
            DbPool::Sqlite(pool) => {
                let mut case_parts = Vec::new();
                let mut pk_values = Vec::new();
                for (pk, val) in updates {
                    case_parts.push(format!("WHEN {} = '{}' THEN '{}'",
                        self.escape_identifier(pk_col),
                        pk.replace('\'', "''"),
                        val.replace('\'', "''")
                    ));
                    pk_values.push(format!("'{}'", pk.replace('\'', "''")));
                }
                let query = format!(
                    "UPDATE {} SET {} = CASE {} ELSE {} END WHERE {} IN ({})",
                    self.escape_identifier(table_name),
                    self.escape_identifier(col_name),
                    case_parts.join(" "),
                    self.escape_identifier(col_name),
                    self.escape_identifier(pk_col),
                    pk_values.join(", ")
                );
                let result = sqlx::query(&query).execute(pool).await?;
                Ok(result.rows_affected() as usize)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_string() {
        let config = DatabaseConfig {
            db_type: DatabaseType::PostgreSQL,
            host: Some("localhost".to_string()),
            port: Some(5432),
            username: Some("user".to_string()),
            password: Some("pass".to_string()),
            database: "testdb".to_string(),
        };

        let conn_str = config.connection_string();
        assert!(conn_str.contains("postgresql://"));
        assert!(conn_str.contains("user:pass"));
        assert!(conn_str.contains("localhost:5432"));
    }

    #[test]
    fn test_sqlite_connection_string() {
        let config = DatabaseConfig {
            db_type: DatabaseType::SQLite,
            host: None,
            port: None,
            username: None,
            password: None,
            database: "test.db".to_string(),
        };

        let conn_str = config.connection_string();
        assert_eq!(conn_str, "sqlite://test.db");
    }

    #[test]
    fn test_escape_logic() {
        assert_eq!(DatabaseType::PostgreSQL.escape("table"), "\"table\"");
        assert_eq!(DatabaseType::SQLite.escape("table"), "\"table\"");
        assert_eq!(DatabaseType::MySQL.escape("table"), "`table`");

        assert_eq!(DatabaseType::PostgreSQL.escape("table\"name"), "\"table\"\"name\"");
        assert_eq!(DatabaseType::MySQL.escape("table`name"), "`table``name`");
    }
}
