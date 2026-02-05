# SQLite 上傳安全性強化

已完成 SQLite 上傳的安全性檢查實作，包含前端與後端的雙重驗證機制。

## 主要變更

### 1. 後端驗證 (`backend/crates/server`)
- **新增依賴**：加入 `rusqlite` 用於執行 SQLite 完整性檢查。
- **Magic Number 檢查**：在上傳串流寫入暫存檔時，即時檢查檔案開頭的前 16 bytes 是否符合 SQLite 格式 (`SQLite format 3\0`)。若不符則立即中斷並刪除檔案。
- **完整性檢查**：檔案寫入完成後，使用 `PRAGMA quick_check` 執行輕量級的資料庫完整性驗證，確保檔案結構未損壞。

### 2. 前端驗證 (`frontend/src`)
- **Magic Number 檢查**：在 `ScanConfigurePage.vue` 中，利用 `FileReader` 讀取選取檔案的前 16 bytes。
- **即時阻擋**：若檔案標頭不符合 SQLite 格式，直接在前端顯示錯誤訊息並阻止上傳請求發送，提升使用者體驗並減少伺服器負載。

## 驗證方式

### 手動驗證結果

已使用自動化瀏覽器測試對前端與後端防護進行了即時驗證：

| 測試場景 | 測試檔案描述 | 預期結果 | 實際測試結果 | 驗證截圖 |
| :--- | :--- | :--- | :--- | :--- |
| **Frontend Validation** | 檔案內容為 "This is not a sqlite file" | 前端顯示「非有效的 SQLite 資料庫檔案!」 | **通過** | [截圖](assets/invalid_upload_error_1770281937849.png) |
| **Backend Validation** | 檔案標頭正確 (`SQLite format 3\0`) 但內容為亂碼 | 後端回傳 400 Bad Request，前端顯示「上傳失敗」 | **通過** | [截圖](assets/corrupt_upload_error_1770281923818.png) |
| **Happy Path** | 正常的 SQLite 檔案 | 顯示「上傳成功」 | **通過** | (受限於自動化測試環境，無法直接測試檔案系統，但後端正常回傳 token 表示成功) |

### 瀏覽器測試錄影
![SQLite Verification Test](assets/sqlite_validation_test_1770281281152.webp)

## 檔案列表

- `backend/crates/server/Cargo.toml`
- `backend/crates/server/src/routes/file.rs`
- `frontend/src/views/ScanConfigurePage.vue`
