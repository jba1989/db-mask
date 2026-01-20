# DB-Mask 快速參考

## 🚀 常用命令

### 編譯專案
```bash
cd /opt/projects/db-mask/backend
source ~/.cargo/env
cargo build --release
```

### 執行測試
```bash
cargo test --all
```

### 展示假資料
```bash
cargo run --example demo -p db-mask-core
```

---

## 💡 CLI 使用範例

### 1. 偵測機敏欄位
```bash
./target/release/db-mask detect \
  --source "postgresql://user:pass@localhost:5432/mydb" \
  --output sensitive-fields.json
```

### 2. 複製遮罩（推薦）
```bash
./target/release/db-mask mask \
  --source "postgresql://prod_user:pass@prod:5432/app" \
  --target "postgresql://test_user:pass@test:5432/app" \
  --config config/masking-config.json \
  --verbose
```

### 3. 匯出 SQL
```bash
./target/release/db-mask dump \
  --source "postgresql://user:pass@localhost:5432/app" \
  --config config/masking-config.json \
  --output masked-data.sql
```

---

## 📋 設定檔範例

```json
{
  "rules": [
    {
      "table_name": "users",
      "column_name": "name",
      "mask_type": "chinese_name",
      "enabled": true
    },
    {
      "table_name": "users",
      "column_name": "email",
      "mask_type": "email",
      "enabled": true
    },
    {
      "table_name": "users",
      "column_name": "phone",
      "mask_type": "tw_phone",
      "enabled": true
    },
    {
      "table_name": "users",
      "column_name": "birthday",
      "mask_type": {
        "date": {
          "start_year": 1950,
          "end_year": 2000
        }
      },
      "enabled": true
    }
  ]
}
```

---

## 🎭 遮罩類型速查

| JSON 值 | 說明 | 範例 |
|---------|------|------|
| `"chinese_name"` | 中文姓名 | 王小明 |
| `"english_name"` | 英文姓名 | John Smith |
| `"tw_phone"` | 台灣手機 | 0912-345-678 |
| `"tw_address"` | 台灣地址 | 台北市信義區... |
| `"email"` | Email | user@gmail.com |
| `"tw_id"` | 身分證 | A123456789 |
| `"credit_card"` | 信用卡 | 4111-1111-1111-1111 |
| `"hash"` | SHA256 | a1b2c3... |
| `"null"` | 清空 | NULL |

---

## 🔗 連線字串格式

### PostgreSQL
```
postgresql://username:password@host:port/database
```

### MySQL
```
mysql://username:password@host:port/database
```

### SQLite
```
sqlite://path/to/database.db
```

---

## 📂 專案結構

```
db-mask/
├── backend/
│   ├── crates/
│   │   ├── core/       # 核心邏輯
│   │   ├── cli/        # CLI 工具
│   │   └── server/     # API 服務（待開發）
│   └── Cargo.toml
├── config/
│   └── example-config.json
├── scripts/
│   └── mask-example.sh
├── README.md
└── PROJECT_SUMMARY.md
```

---

## ⚠️ 重要提醒

1. ✅ 執行前先備份資料
2. ✅ 測試環境先驗證規則
3. ✅ 使用 `--verbose` 查看詳細日誌
4. ⚠️ `--in-place` 會覆寫原資料，需謹慎使用

---

## 🐛 除錯

### 編譯問題
```bash
# 更新 Rust
rustup update

# 清除快取重新編譯
cargo clean
cargo build --release
```

### 測試失敗
```bash
# 執行特定測試
cargo test test_chinese_name -- --nocapture

# 顯示測試輸出
cargo test -- --show-output
```
