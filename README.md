# DB-Mask 資料庫遮罩系統

**DB-Mask** is a high-performance system for securing sensitive production data in non-production environments. It features intelligent detection, realistic anonymization (Taiwan names/IDs), and multi-database support (MySQL, PostgreSQL, SQLite). Streamline your CI/CD workflows with its robust CLI and modern web interface.

一個強大的資料庫遮罩工具，用於保護生產環境中的機敏資料，讓測試環境可以安全使用遮罩後的資料。

## ✨ 特色

- 🔒 **自動偵測機敏欄位** - 基於欄位名稱智能識別需要遮罩的資料
- 🎭 **真實感假資料** - 產生符合台灣本地化的假資料（姓名、電話、地址等）
- 🗄️ **多資料庫支援** - 支援 PostgreSQL、MySQL、MariaDB、SQLite
- 🚀 **CI/CD 整合** - 產生 Bash 腳本供自動化流程使用
- 🛡️ **安全模式** - 就地覆寫前需要確認，避免誤操作

## 📦 安裝

### 從原始碼編譯

```bash
cd backend
cargo build --release
```

編譯完成後，執行檔位於 `target/release/db-mask`

## 🚀 快速開始

### 1. 掃描資料庫

```bash
db-mask scan \
  --source "postgresql://user:pass@localhost:5432/mydb" \
  --output schema.json
```

### 2. 偵測機敏欄位

```bash
db-mask detect \
  --source "postgresql://user:pass@localhost:5432/mydb" \
  --output sensitive-fields.json
```

### 3. 建立遮罩設定

編輯 `config/masking-config.json`：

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
    }
  ]
}
```

### 4. 執行遮罩

#### 模式 1：複製到測試資料庫（推薦）

```bash
db-mask mask \
  --source "postgresql://user:pass@prod:5432/app" \
  --target "postgresql://user:pass@test:5432/app" \
  --config config/masking-config.json
```

#### 模式 2：就地覆寫（危險！）

```bash
db-mask mask \
  --source "postgresql://user:pass@localhost:5432/app" \
  --in-place \
  --config config/masking-config.json
```

#### 模式 3：匯出 SQL 檔案

```bash
db-mask dump \
  --source "postgresql://user:pass@localhost:5432/app" \
  --config config/masking-config.json \
  --output masked-data.sql
```

## 🎭 支援的遮罩類型

| 遮罩類型 | 說明 | 範例輸出 |
|----------|------|----------|
| `chinese_name` | 中文姓名 | 王小明、陳美玲 |
| `english_name` | 英文姓名 | John Smith |
| `tw_phone` | 台灣手機號碼 | 0912-345-678 |
| `tw_address` | 台灣地址 | 台北市信義區忠孝東路100號 |
| `email` | 電子郵件 | user123@gmail.com |
| `tw_id` | 台灣身分證字號 | A123456789 |
| `credit_card` | 信用卡號（含 Luhn 驗證） | 4111-1111-1111-1111 |
| `date` | 日期範圍 | 1985-06-15 |
| `hash` | SHA256 雜湊 | a1b2c3d4... |
| `null` | 清空為 NULL | - |

## 📋 CI/CD 整合

建立 `.gitlab-ci.yml` 或 Jenkins pipeline：

```yaml
mask_database:
  stage: prepare
  script:
    - ./scripts/mask-prod-to-test.sh
  only:
    - schedules
```

範例腳本 `scripts/mask-prod-to-test.sh`：

```bash
#!/bin/bash
set -e

./db-mask mask \
  --source "$PROD_DB_URL" \
  --target "$TEST_DB_URL" \
  --config config/masking-config.json \
  --verbose

echo "✓ 測試資料庫已更新遮罩資料"
```

## 🔧 進階設定

### 自訂日期範圍

```json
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
```

## 🛠️ 開發

### 執行測試與編譯

> [!IMPORTANT]
> 測試時需要進行編譯以確保程式碼正確性。

#### Backend

```bash
cd backend
# 編譯
cargo build
# 測試
cargo test
```

#### Frontend

```bash
cd frontend
# 安裝依賴
npm install

# 進行開發
npm run dev

# 編譯檢查
npm run build
```

### 查看詳細輸出

```bash
db-mask mask --verbose --source "..." --target "..." --config config.json
```

## ⚠️ 注意事項

1. **備份** - 執行遮罩前務必備份原始資料
2. **權限** - 確保資料庫使用者有足夠的讀寫權限
3. **效能** - 大型資料庫遮罩可能耗時，建議在離峰時段執行
4. **測試** - 先在小範圍測試遮罩規則是否正確

## 🚀 效能調校

DB-Mask 提供了批次更新與平行處理機制來加速遮罩作業，可透過環境變數或 `.env` 檔案進行設定。

### 設定方式

在 `backend` 目錄下建立 `.env` 檔案：

```ini
# 批次更新大小（預設 500）
# 較大的值可減少資料庫往返次數，但單次 SQL 語句會變長
MASK_BATCH_SIZE=500

# 平行處理 worker 數（預設 0，最大 4）
# 0 = 關閉平行處理
# 當啟用規則數 > 5 且此值 > 0 時，會開啟平行處理
MASK_PARALLEL_WORKERS=2
```

### 效能機制說明

1. **批次更新 (Batch Update)**
   - 將逐筆 UPDATE 改為使用 `CASE WHEN` 語法的一次性 UPDATE。
   - 大幅減少資料庫網路往返 (Round-trip) 次數。
   - 預設每批處理 500 筆資料。

2. **多表平行處理 (Parallel Processing)**
   - 當需要處理的資料表數量大於 5 個時，可啟用平行處理。
   - 使用 `MASK_PARALLEL_WORKERS` 控制並發數量。
   - 建議設定值：`2` 或 `4`（視資料庫連線數與 CPU 核心數而定）。

---

## 📚 架構

```
db-mask/
├── backend/
│   ├── crates/
│   │   ├── core/          # 核心邏輯（遮罩引擎、偵測器）
│   │   ├── cli/           # CLI 工具
│   │   └── server/        # API 服務（待實作）
│   └── Cargo.toml
├── frontend/              # Vue3 前端（待實作）
├── config/                # 設定檔範例
└── scripts/               # Bash 腳本範例
```

## 📄 授權

MIT License

## 🤝 貢獻

歡迎提交 Issue 和 Pull Request！

---

## 🌐 API 服務

### 啟動 API 服務

```bash
cd backend
cargo build --release -p db-mask-server
./target/release/db-mask-server
```

服務會在 `http://0.0.0.0:3000` 啟動。

### API 端點

#### 1. `GET /health` - 健康檢查

```bash
curl http://localhost:3000/health
```

**回應**:
```json
{"status": "healthy", "version": "0.1.0"}
```

#### 2. `GET /api/mask-types` - 取得遮罩類型

```bash
curl http://localhost:3000/api/mask-types
```

**回應**: 回傳 10 種遮罩類型列表

#### 3. `POST /api/scan` - 掃描資料庫

```bash
curl -X POST http://localhost:3000/api/scan \
  -H "Content-Type: application/json" \
  -d '{"connection_string": "postgresql://user:pass@localhost:5432/dbname"}'
```

**回應**: 回傳資料庫中所有資料表和欄位資訊

#### 4. `POST /api/detect` - 偵測機敏欄位

```bash
curl -X POST http://localhost:3000/api/detect \
  -H "Content-Type: application/json" \
  -d '{"connection_string": "postgresql://user:pass@localhost:5432/dbname"}'
```

**回應**: 回傳建議遮罩的敏感欄位列表

#### 5. `POST /api/mask` - 執行遮罩

```bash
curl -X POST http://localhost:3000/api/mask \
  -H "Content-Type: application/json" \
  -d '{
    "source": "postgresql://user:pass@prod:5432/db",
    "target": "postgresql://user:pass@test:5432/db",
    "rules": [
      {
        "table_name": "users",
        "column_name": "name",
        "mask_type": "chinese_name",
        "enabled": true
      }
    ]
  }'
```

**回應**: 回傳執行結果和處理的資料列數

---

**專案狀態**: 🎉 Phase 2 完成（核心引擎 + CLI + API 服務）

**下一步計畫**:
- [x] API 服務 (Rust + axum)
- [x] Vue3 前端介面
- [ ] Docker 容器化
- [ ] MySQL/SQLite 完整支援測試

