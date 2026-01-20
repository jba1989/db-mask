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
                "SELECT table_name FROM information_schema.tables WHERE table_schema = 'public'"
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                "SELECT table_name FROM information_schema.tables WHERE table_schema = DATABASE()"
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
                format!(
                    "SELECT column_name, data_type, is_nullable \
                     FROM information_schema.columns \
                     WHERE table_name = '{}' AND table_schema = 'public'",
                    table_name
                )
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                format!(
                    "SELECT column_name, data_type, is_nullable \
                     FROM information_schema.columns \
                     WHERE table_name = '{}' AND table_schema = DATABASE()",
                    table_name
                )
            }
            DatabaseType::SQLite => {
                format!("PRAGMA table_info({})", table_name)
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
}
