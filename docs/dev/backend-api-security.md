# Backend API 安全性審查與修正報告

本文件記錄了針對後端 API 進行的安全性審查結果與修正措施，主要涵蓋 SQL Injection 防護與 Stored XSS 防護。

## 1. SQL Injection 防護

### 問題描述
原先的 `db_mask_core` 在構建 SQL 查詢時，直接使用 `format!` 將資料表名稱與欄位名稱拼接到 SQL 字串中。若惡意使用者能控制這些名稱，可能導致 SQL Injection 攻擊。

### 修正措施
我們在 `DatabaseConnector` 中引入了 `escape_identifier` 機制，針對不同的資料庫類型（PostgreSQL, MySQL, SQLite）進行識別符的正確跳脫。

**核心實作 (`backend/crates/core/src/db/mod.rs`):**

```rust
impl DatabaseType {
    /// 處理 SQL Identifier 跳脫 (防止 SQL Injection)
    pub fn escape(&self, name: &str) -> String {
        match self {
            DatabaseType::PostgreSQL | DatabaseType::SQLite => {
                // 使用雙引號包覆，並將內部的雙引號轉義為兩個雙引號
                format!("\"{}\"", name.replace('"', "\"\""))
            }
            DatabaseType::MySQL | DatabaseType::MariaDB => {
                // 使用反引號包覆，並將內部的反引號轉義為兩個反引號
                format!("`{}`", name.replace('`', "``"))
            }
        }
    }
}
```

所有動態構建 SQL 的地方皆已更新為使用此跳脫函數，例如：

```rust
let query = format!("SELECT {}, {} FROM {}",
    self.escape_identifier(pk_col),
    self.escape_identifier(col_name),
    self.escape_identifier(table_name)
);
```

### 驗證
已新增單元測試 `test_escape_logic` 於 `backend/crates/core/src/db/mod.rs`，驗證各資料庫類型的跳脫邏輯是否正確。

## 2. Stored XSS 防護

### 問題描述
在 `PresetRequest` (預設腳本請求) 中，`system_name` 與 `scenario_name` 欄位未進行嚴格驗證。由於這些名稱可能會在前端顯示，若攻擊者寫入 `<script>`標籤，可能導致 Stored Cross-Site Scripting (XSS) 攻擊。

### 修正措施
在 `backend/crates/server/src/routes/preset.rs` 中新增了 `validate_preset_request` 函數，實施嚴格的白名單驗證。

**驗證規則:**
僅允許以下字元：
- 英數字 (`a-z`, `A-Z`, `0-9`)
- 中文 (`\u{4E00}` - `\u{9FFF}`)
- 空格 (` `)
- 底線 (`_`)
- 連字號 (`-`)
- 點 (`.`)

**實作代碼:**

```rust
fn validate_preset_request(payload: &PresetRequest) -> ApiResult<()> {
    fn is_safe_str(s: &str) -> bool {
        s.chars().all(|c| {
            c.is_alphanumeric()
            || c == ' '
            || c == '_'
            || c == '-'
            || c == '.'
            || (c >= '\u{4E00}' && c <= '\u{9FFF}')
        })
    }

    if !is_safe_str(&payload.system_name) {
        return Err(ApiError::InvalidRequest("系統名稱包含非法字元".to_string()));
    }
    // ...
}
```

此驗證已整合至 `create_preset` 與 `update_preset` API 處理流程中。

### 驗證
已新增單元測試 `test_validate_preset_request_valid` (測試合法輸入) 與 `test_validate_preset_request_invalid` (測試 XSS Payload 與 SQL Injection Payload) 於 `backend/crates/server/src/routes/preset.rs`，確保護欄機制有效運作。
