#!/bin/bash
# DB-Mask 範例腳本
# 用途：將生產資料庫遮罩後複製到測試環境

set -e

# 設定
DB_MASK_BIN="${DB_MASK_BIN:-./backend/target/release/db-mask}"
CONFIG_FILE="${CONFIG_FILE:-./config/masking-config.json}"
SOURCE_DB="${SOURCE_DB:-postgresql://user:pass@prod-db:5432/app}"
TARGET_DB="${TARGET_DB:-postgresql://user:pass@test-db:5432/app}"

# 檢查必要檔案
if [ ! -f "$DB_MASK_BIN" ]; then
    echo "錯誤：找不到 db-mask 執行檔: $DB_MASK_BIN"
    echo "請先執行：cd backend && cargo build --release"
    exit 1
fi

if [ ! -f "$CONFIG_FILE" ]; then
    echo "錯誤：找不到設定檔: $CONFIG_FILE"
    exit 1
fi

echo "=========================================="
echo "  DB-Mask 資料遮罩作業"
echo "=========================================="
echo "來源資料庫: $SOURCE_DB"
echo "目標資料庫: $TARGET_DB"
echo "設定檔: $CONFIG_FILE"
echo "=========================================="

# 執行遮罩
echo ""
echo "開始執行遮罩..."
$DB_MASK_BIN mask \
  --source "$SOURCE_DB" \
  --target "$TARGET_DB" \
  --config "$CONFIG_FILE" \
  --verbose

echo ""
echo "✓ 資料遮罩完成！"
