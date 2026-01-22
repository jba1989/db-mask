<template>
  <div>
    <a-card title="🔍 掃描與配置資料庫">
      <!-- 步驟 1: 連線與掃描 -->
      <a-space direction="vertical" style="width: 100%; margin-bottom: 24px;" size="large">
        <a-alert
          message="操作流程"
          description="1️⃣ 輸入連線字串 → 2️⃣ 掃描資料庫 → 3️⃣ (可選) 自動偵測機敏欄位 → 4️⃣ 手動調整 → 5️⃣ 執行遮罩"
          type="info"
          show-icon
        />

        <a-input-group compact>
          <a-input
            v-model:value="connectionString"
            placeholder="postgresql://user:pass@localhost:5432/dbname"
            style="width: calc(100% - 200px);"
            @pressEnter="handleScan"
          />
          <a-button type="primary" @click="handleScan" :loading="scanning">
            <template #icon><ScanOutlined /></template>
            掃描資料庫
          </a-button>
          <a-dropdown>
            <a-button>
              範例 <DownOutlined />
            </a-button>
            <template #overlay>
              <a-menu @click="handleExampleClick">
                <a-menu-item key="postgresql">PostgreSQL</a-menu-item>
                <a-menu-item key="mysql">MySQL</a-menu-item>
              </a-menu>
            </template>
          </a-dropdown>
        </a-input-group>
      </a-space>

      <!-- 步驟 2 & 3 & 4: 顯示掃描結果 + 偵測 + 手動調整 -->
      <div v-if="columns.length > 0">
        <a-divider />

        <!-- 工具列 -->
        <a-space style="margin-bottom: 16px;" wrap>
          <a-button type="primary" @click="handleDetect" :loading="detecting">
            <template #icon><BulbOutlined /></template>
            自動偵測機敏欄位
          </a-button>
          <a-button @click="handleSelectAll">全選</a-button>
          <a-button @click="handleDeselectAll">全不選</a-button>
          <a-dropdown v-if="selectedRowKeys.length > 0">
            <a-button>
              批次設定遮罩類型 ({{ selectedRowKeys.length }} 項) <DownOutlined />
            </a-button>
            <template #overlay>
              <a-menu @click="handleBatchMaskType">
                <a-menu-item v-for="type in maskTypes" :key="type.type">
                  {{ type.type }}
                </a-menu-item>
              </a-menu>
            </template>
          </a-dropdown>
          <a-input-search
            v-model:value="searchText"
            placeholder="搜尋欄位名稱"
            style="width: 200px;"
          />
          <a-select
            v-model:value="filterDataType"
            placeholder="篩選資料類型"
            style="width: 150px;"
            allowClear
          >
            <a-select-option value="">全部</a-select-option>
            <a-select-option v-for="dt in uniqueDataTypes" :key="dt" :value="dt">
              {{ dt }}
            </a-select-option>
          </a-select>
          <a-button @click="handleExportConfig">
            <template #icon><DownloadOutlined /></template>
            匯出配置
          </a-button>
        </a-space>

        <!-- 表格 -->
        <a-table
          :row-selection="{ selectedRowKeys, onChange: onSelectChange }"
          :columns="tableColumns"
          :data-source="filteredColumns"
          :pagination="{ pageSize: 20 }"
          :row-key="(record) => `${record.table}.${record.column}`"
          bordered
        >
          <template #bodyCell="{ column, record }">
            <template v-if="column.key === 'maskType'">
              <a-select
                v-model:value="record.maskType"
                placeholder="選擇遮罩類型"
                style="width: 100%;"
                :disabled="!record.isSelected"
                @change="onMaskTypeChange(record)"
              >
                <a-select-option value="">不遮罩</a-select-option>
                <a-select-option v-for="type in maskTypes" :key="type.type" :value="type.type">
                  {{ type.type }} - {{ type.description }}
                </a-select-option>
              </a-select>
            </template>
            <template v-if="column.key === 'status'">
              <a-tag v-if="record.isAutoDetected" color="green">已偵測</a-tag>
              <a-tag v-else-if="record.maskType && !record.isAutoDetected" color="blue">手動設定</a-tag>
              <a-tag v-else color="default">未設定</a-tag>
            </template>
          </template>
        </a-table>

        <!-- 底部操作 -->
        <a-divider />
        <a-space>
          <a-button
            type="primary"
            size="large"
            @click="handleProceedToExecute"
            :disabled="selectedRowKeys.length === 0"
          >
            <template #icon><PlayCircleOutlined /></template>
            前往執行遮罩 ({{ selectedRowKeys.length }} 條規則)
          </a-button>
          <a-button @click="handleSaveConfig">
            <template #icon><SaveOutlined /></template>
            儲存配置
          </a-button>
        </a-space>
      </div>
    </a-card>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { useRouter } from 'vue-router';
import { message } from 'ant-design-vue';
import {
  ScanOutlined,
  BulbOutlined,
  DownOutlined,
  PlayCircleOutlined,
  SaveOutlined,
  DownloadOutlined,
} from '@ant-design/icons-vue';
import { api } from '@/api';
import type { ColumnWithMask, MaskType, MaskRule } from '@/types';

const router = useRouter();

// 狀態
const connectionString = ref('');
const scanning = ref(false);
const detecting = ref(false);
const columns = ref<ColumnWithMask[]>([]);
const maskTypes = ref<MaskType[]>([]);
const selectedRowKeys = ref<string[]>([]);
const searchText = ref('');
const filterDataType = ref('');

// 表格列定義
const tableColumns = [
  { title: '資料表', dataIndex: 'table', key: 'table', width: 200 },
  { title: '欄位名稱', dataIndex: 'column', key: 'column', width: 200 },
  { title: '資料類型', dataIndex: 'dataType', key: 'dataType', width: 150 },
  { title: '遮罩類型', key: 'maskType', width: 300 },
  { title: '狀態', key: 'status', width: 100 },
];

// 計算屬性：唯一資料類型
const uniqueDataTypes = computed(() => {
  const types = columns.value.map((c) => c.dataType);
  return Array.from(new Set(types));
});

// 計算屬性：過濾後的欄位
const filteredColumns = computed(() => {
  return columns.value.filter((col) => {
    const matchSearch = searchText.value === '' || col.column.toLowerCase().includes(searchText.value.toLowerCase());
    const matchDataType = filterDataType.value === '' || col.dataType === filterDataType.value;
    return matchSearch && matchDataType;
  });
});

// 監聽 isSelected 變化，自動更新 selectedRowKeys
watch(
  () => columns.value.map((c) => c.isSelected),
  () => {
    selectedRowKeys.value = columns.value
      .filter((c) => c.isSelected)
      .map((c) => `${c.table}.${c.column}`);
  },
  { deep: true }
);

// 載入遮罩類型
const loadMaskTypes = async () => {
  try {
    maskTypes.value = await api.getMaskTypes();
  } catch (error) {
    message.error('載入遮罩類型失敗');
  }
};

// 範例連線字串
const handleExampleClick = ({ key }: { key: string }) => {
  if (key === 'postgresql') {
    connectionString.value = 'postgresql://user:password@localhost:5432/dbname';
  } else if (key === 'mysql') {
    connectionString.value = 'mysql://user:password@localhost:3306/dbname';
  }
};

// 掃描資料庫
const handleScan = async () => {
  if (!connectionString.value) {
    message.warning('請輸入連線字串');
    return;
  }

  scanning.value = true;
  try {
    const result = await api.scanDatabase(connectionString.value);
    const allColumns: ColumnWithMask[] = [];

    result.tables.forEach((table) => {
      table.columns.forEach((column) => {
        allColumns.push({
          table: table.name,
          column: column.name,
          dataType: column.data_type,
          isSelected: false,
          maskType: null,
          isAutoDetected: false,
        });
      });
    });

    columns.value = allColumns;
    message.success(`掃描完成，共 ${allColumns.length} 個欄位`);
  } catch (error) {
    message.error('掃描失敗，請檢查連線字串');
  } finally {
    scanning.value = false;
  }
};

// 自動偵測機敏欄位
const handleDetect = async () => {
  if (!connectionString.value) {
    message.warning('請先掃描資料庫');
    return;
  }

  detecting.value = true;
  try {
    const result = await api.detectSensitive(connectionString.value);

    result.sensitive_fields.forEach((field) => {
      const col = columns.value.find(
        (c) => c.table === field.table && c.column === field.column
      );
      if (col) {
        col.isSelected = true;
        col.maskType = field.suggested_mask_type;
        col.isAutoDetected = true;
      }
    });

    message.success(`偵測完成，建議遮罩 ${result.sensitive_fields.length} 個欄位`);
  } catch (error) {
    message.error('偵測失敗');
  } finally {
    detecting.value = false;
  }
};

// 全選/全不選
const handleSelectAll = () => {
  filteredColumns.value.forEach((col) => {
    col.isSelected = true;
  });
};

const handleDeselectAll = () => {
  filteredColumns.value.forEach((col) => {
    col.isSelected = false;
  });
};

// 批次設定遮罩類型
const handleBatchMaskType = ({ key }: { key: string }) => {
  selectedRowKeys.value.forEach((rowKey) => {
    const [table, column] = rowKey.split('.');
    const col = columns.value.find((c) => c.table === table && c.column === column);
    if (col) {
      col.maskType = key;
      col.isAutoDetected = false;
    }
  });
  message.success(`已批次設定 ${selectedRowKeys.value.length} 個欄位`);
};

// 表格選擇變化
const onSelectChange = (keys: string[]) => {
  selectedRowKeys.value = keys;
  // 更新 isSelected
  columns.value.forEach((col) => {
    const rowKey = `${col.table}.${col.column}`;
    col.isSelected = keys.includes(rowKey);
  });
};

// 遮罩類型變化
const onMaskTypeChange = (record: ColumnWithMask) => {
  record.isAutoDetected = false;
};

// 匯出配置
const handleExportConfig = () => {
  const rules = columns.value
    .filter((c) => c.isSelected && c.maskType)
    .map((c) => ({
      table_name: c.table,
      column_name: c.column,
      mask_type: c.maskType,
      enabled: true,
    }));

  const config = { rules };
  const blob = new Blob([JSON.stringify(config, null, 2)], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'masking-config.json';
  a.click();
  URL.revokeObjectURL(url);
  message.success('配置已匯出');
};

// 儲存配置
const handleSaveConfig = () => {
  const rules = columns.value
    .filter((c) => c.isSelected && c.maskType)
    .map((c) => ({
      table_name: c.table,
      column_name: c.column,
      mask_type: c.maskType,
      enabled: true,
    }));

  localStorage.setItem('maskingRules', JSON.stringify(rules));
  message.success('配置已儲存到本地');
};

// 前往執行頁面
const handleProceedToExecute = () => {
  const rules: MaskRule[] = columns.value
    .filter((c) => c.isSelected && c.maskType)
    .map((c) => ({
      table_name: c.table,
      column_name: c.column,
      mask_type: c.maskType!,
      enabled: true,
    }));

  if (rules.length === 0) {
    message.warning('請至少選擇一個欄位並設定遮罩類型');
    return;
  }

  // 將規則存到本地，供執行頁面使用
  localStorage.setItem('maskingRules', JSON.stringify(rules));
  localStorage.setItem('sourceConnection', connectionString.value);

  router.push('/execute');
};

// 初始化
loadMaskTypes();
</script>
