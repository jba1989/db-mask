<template>
  <div>
    <a-card title="🔍 掃描與配置資料庫">
      <!-- 步驟 1: 連線與掃描 -->
      <a-space direction="vertical" style="width: 100%; margin-bottom: 24px;" size="large">
        <a-alert
          message="操作流程"
          description="1️⃣ 輸入連線資訊 → 2️⃣ 掃描資料庫 → 3️⃣ (可選) 自動偵測機敏欄位 → 4️⃣ 手動調整 → 5️⃣ 執行遮罩"
          type="info"
          show-icon
        />

        <!-- 預設腳本選擇 -->
        <a-select
          v-model:value="selectedPresetId"
          placeholder="💾 選擇預設腳本..."
          style="width: 100%; margin-bottom: 12px;"
          allowClear
          @change="handleLoadPreset"
        >
          <a-select-option value="">不使用預設</a-select-option>
          <a-select-option v-for="preset in presets" :key="preset.id" :value="preset.id">
            {{ preset.system_name }} - {{ preset.scenario_name }}
          </a-select-option>
        </a-select>

        <!-- 連線資訊表單 -->
        <a-card size="small" title="資料庫連線資訊" :bordered="false" style="background-color: #f5f5f5; max-width: 500px; margin: 0 auto;">
          <a-form layout="horizontal" :label-col="{ span: 8 }" :wrapper-col="{ span: 16 }" labelAlign="left">
            <a-form-item label="Database Type" required>
              <a-select v-model:value="dbType" placeholder="Select Type">
                <a-select-option value="postgresql">PostgreSQL</a-select-option>
                <a-select-option value="mysql">MySQL</a-select-option>
                <a-select-option value="sqlite">SQLite</a-select-option>
              </a-select>
            </a-form-item>

            <template v-if="dbType === 'sqlite'">
               <a-form-item label="Database File" required help="請上傳 SQLite 資料庫檔案 (最大 250MB)">
                 <div style="display: flex; gap: 8px;">
                   <a-upload
                     :before-upload="handleSqliteUpload"
                     :show-upload-list="false"
                     accept=".db,.sqlite,.sqlite3"
                   >
                     <a-button :loading="uploadingSqlite">
                       <template #icon><UploadOutlined /></template>
                       {{ dbFilePath ? '重新上傳' : '上傳檔案' }}
                     </a-button>
                   </a-upload>
                   <span v-if="dbFilePath" style="line-height: 32px; color: #52c41a;">
                     <CheckCircleOutlined /> 已上傳: {{ sqliteFileName }}
                   </span>
                 </div>
               </a-form-item>
            </template>

            <template v-else>
              <a-form-item label="Host" required>
                <a-input v-model:value="dbHost" placeholder="localhost" />
              </a-form-item>

              <a-form-item label="Port" required>
                <a-input-number v-model:value="dbPort" style="width: 100%;" :min="1" :max="65535" />
              </a-form-item>

              <a-form-item label="DB User" required>
                <a-input v-model:value="dbUser" placeholder="User" />
              </a-form-item>

              <a-form-item label="DB Password">
                <a-input-password v-model:value="dbPassword" placeholder="Password" />
              </a-form-item>

              <a-form-item label="Database Name" required>
                <a-input v-model:value="dbName" placeholder="Database Name" @pressEnter="handleScan" />
              </a-form-item>
            </template>

            <a-form-item :wrapper-col="{ span: 24 }" style="text-align: right; margin-bottom: 0;">
               <a-button type="primary" @click="handleScan" :loading="scanning" style="width: 150px;">
                 <template #icon><ScanOutlined /></template>
                 掃描資料庫
               </a-button>
            </a-form-item>
          </a-form>
        </a-card>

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
            v-model:value="filterTable"
            mode="multiple"
            placeholder="篩選資料表"
            style="min-width: 200px; max-width: 400px;"
            :max-tag-count="2"
            allowClear
          >
            <a-select-option v-for="table in uniqueTables" :key="table" :value="table">
              {{ table }}
            </a-select-option>
          </a-select>
          <a-select
            v-if="dbType === 'postgresql'"
            v-model:value="filterSchema"
            placeholder="篩選 Schema"
            style="width: 150px;"
            allowClear
          >
            <a-select-option value="">全部 Schema</a-select-option>
            <a-select-option v-for="schema in uniqueSchemas" :key="schema" :value="schema">
              {{ schema }}
            </a-select-option>
          </a-select>
          <a-select
            v-model:value="filterDataType"
            placeholder="篩選資料類型"
            style="width: 150px;"
            allowClear
          >
            <a-select-option value="">全部類型</a-select-option>
            <a-select-option v-for="dt in uniqueDataTypes" :key="dt" :value="dt">
              {{ dt }}
            </a-select-option>
          </a-select>
          <a-select
            v-model:value="filterSelection"
            placeholder="篩選勾選狀態"
            style="width: 150px;"
          >
            <a-select-option value="all">全部狀態</a-select-option>
            <a-select-option value="selected">已勾選</a-select-option>
            <a-select-option value="unselected">未勾選</a-select-option>
          </a-select>
          <a-button @click="handleImportConfig">
            <template #icon><UploadOutlined /></template>
            匯入配置
          </a-button>
          <a-button @click="handleExportConfig">
            <template #icon><DownloadOutlined /></template>
            匯出配置
          </a-button>
          <input
            ref="fileInput"
            type="file"
            accept=".json"
            style="display: none;"
            @change="handleFileImport"
          />
        </a-space>

        <!-- 表格 -->
        <a-table
          :row-selection="{ selectedRowKeys, onChange: onSelectChange }"
          :columns="tableColumns"
          :data-source="filteredColumns"
          :pagination="{ pageSize: 20 }"
          :row-key="(record: ColumnWithMask) => `${record.table}.${record.column}`"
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
            儲存為私人腳本
          </a-button>
          <a-button @click="handleLoadSavedConfig">
            <template #icon><UploadOutlined /></template>
            載入私人腳本
          </a-button>
          <a-button @click="showSavePresetModal" type="dashed">
            <template #icon><SaveOutlined /></template>
            儲存為共用腳本
          </a-button>
        </a-space>
      </div>
    </a-card>

    <!-- 儲存共用腳本 Modal -->
    <a-modal
      v-model:open="savePresetModalVisible"
      title="儲存為共用腳本"
      @ok="handleSavePresetConfirm"
      okText="儲存"
      cancelText="取消"
    >
      <a-form layout="vertical">
        <a-form-item label="系統名稱" required>
          <a-input v-model:value="savePresetForm.systemName" placeholder="例如：系統A" />
        </a-form-item>
        <a-form-item label="情境名稱" required>
          <a-input v-model:value="savePresetForm.scenarioName" placeholder="例如：情境1" />
        </a-form-item>
      </a-form>
    </a-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onBeforeUnmount, reactive } from 'vue';
import { useRouter, onBeforeRouteLeave } from 'vue-router';
import { message } from 'ant-design-vue';
import {
  ScanOutlined,
  BulbOutlined,
  DownOutlined,
  PlayCircleOutlined,
  SaveOutlined,
  DownloadOutlined,
  UploadOutlined,
  FolderOpenOutlined,
  CheckCircleOutlined,
} from '@ant-design/icons-vue';
import { api } from '@/api';
import type { ColumnWithMask, MaskType, MaskRule, ScriptPreset } from '@/types';

const router = useRouter();

// 狀態
const dbType = ref('postgresql');
const dbHost = ref('localhost');
const dbPort = ref<number>(5432);
const dbUser = ref('');
const dbPassword = ref('');
const dbName = ref('');
const dbFilePath = ref('');
const sqliteToken = ref('');
const sqliteFileName = ref('');
const uploadingSqlite = ref(false);

// const connectionString = ref(''); // computed from fields
const scanning = ref(false);
const detecting = ref(false);
const columns = ref<ColumnWithMask[]>([]);
const maskTypes = ref<MaskType[]>([]);
const selectedRowKeys = ref<string[]>([]);
const searchText = ref('');
const filterDataType = ref('');
const filterSchema = ref('');
const filterTable = ref<string[]>([]); // 多選資料表
const filterSelection = ref('all'); // 篩選勾選狀態: all, selected, unselected
const presets = ref<ScriptPreset[]>([]);
const selectedPresetId = ref<string>('');
const fileInput = ref<HTMLInputElement | null>(null);

// 儲存預設相關狀態
const savePresetModalVisible = ref(false);
const savePresetForm = reactive({
  systemName: '',
  scenarioName: '',
});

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

// 計算屬性：唯一 Schema (僅 PostgreSQL 有效)
const uniqueSchemas = computed(() => {
  const schemas = new Set<string>();
  columns.value.forEach((c) => {
    if (c.table.includes('.')) {
      schemas.add(c.table.split('.')[0] || 'public');
    } else {
      schemas.add('public');
    }
  });
  return Array.from(schemas).sort();
});

// 計算屬性：唯一資料表
const uniqueTables = computed(() => {
  const tables = columns.value.map((c) => c.table);
  return Array.from(new Set(tables));
});

// 計算屬性：過濾後的欄位
const filteredColumns = computed(() => {
  return columns.value.filter((col) => {
    const matchSearch = searchText.value === '' || col.column.toLowerCase().includes(searchText.value.toLowerCase());
    const matchDataType = filterDataType.value === '' || col.dataType === filterDataType.value;
    const matchTable = filterTable.value.length === 0 || filterTable.value.includes(col.table);

    // Schema Filter
    let matchSchema = true;
    if (filterSchema.value) {
       if (col.table.includes('.')) {
         matchSchema = col.table.startsWith(filterSchema.value + '.');
       } else {
         matchSchema = filterSchema.value === 'public';
       }
    }

    // Selection Filter
    let matchSelection = true;
    if (filterSelection.value === 'selected') {
      matchSelection = col.isSelected;
    } else if (filterSelection.value === 'unselected') {
      matchSelection = !col.isSelected;
    }

    return matchSearch && matchDataType && matchTable && matchSchema && matchSelection;
  });
});

// Computed connection string
const connectionString = computed(() => {
  if (dbType.value === 'sqlite') {
    if (!dbFilePath.value) return '';
    return `sqlite://${dbFilePath.value}`;
  }

  if (!dbHost.value || !dbPort.value || !dbUser.value || !dbName.value || !dbType.value) {
    return '';
  }
  // Basic encoding for user/pass to handle special chars if needed, though simple replacement might suffice for most cases.
  // Using encodeURIComponent for safety.
  const user = encodeURIComponent(dbUser.value);
  const pass = encodeURIComponent(dbPassword.value);

  return `${dbType.value}://${user}:${pass}@${dbHost.value}:${dbPort.value}/${dbName.value}`;
});

// Watch Database Type to auto-fill port
watch(dbType, (newType) => {
  if (newType === 'postgresql') {
    if (dbPort.value === 3306) dbPort.value = 5432; // Only switch if it looks like default
    else if (!dbPort.value) dbPort.value = 5432;
  } else if (newType === 'mysql') {
    if (dbPort.value === 5432) dbPort.value = 3306;
    else if (!dbPort.value) dbPort.value = 3306;
  }
});

const parseConnectionString = (connStr: string) => {
  try {
    // Handle SQLite separately
    if (connStr.startsWith('sqlite://')) {
      dbType.value = 'sqlite';
      dbFilePath.value = connStr.replace('sqlite://', '');
      return;
    }

    const url = new URL(connStr);

    // Protocol -> Type
    if (url.protocol.startsWith('postgres')) {
      dbType.value = 'postgresql';
    } else if (url.protocol.startsWith('mysql')) {
      dbType.value = 'mysql';
    }

    dbHost.value = url.hostname;
    dbPort.value = parseInt(url.port) || (dbType.value === 'postgresql' ? 5432 : 3306);
    dbUser.value = decodeURIComponent(url.username);
    dbPassword.value = decodeURIComponent(url.password);
    dbName.value = url.pathname.replace(/^\//, '');

  } catch (e) {
    console.warn('Failed to parse connection string:', e);
    // Fallback or leave as is if parse fails
  }
};


// SQLite 上傳處理
const handleSqliteUpload = async (file: File) => {
  // 檢查檔案大小 (250MB)
  const isLt250M = file.size / 1024 / 1024 < 250;
  if (!isLt250M) {
    message.error('檔案大小不能超過 250MB!');
    return false;
  }

  // 檢查 Magic Number
  try {
     const buffer = await file.slice(0, 16).arrayBuffer();
     const bytes = new Uint8Array(buffer);
     // SQLite format 3\0
     // Hex: 53 51 4C 69 74 65 20 66 6F 72 6D 61 74 20 33 00
     const magic = [0x53, 0x51, 0x4C, 0x69, 0x74, 0x65, 0x20, 0x66, 0x6F, 0x72, 0x6D, 0x61, 0x74, 0x20, 0x33, 0x00];
     let isValid = true;
     if (bytes.length < 16) {
        isValid = false;
     } else {
        for (let i = 0; i < 16; i++) {
            if (bytes[i] !== magic[i]) {
                isValid = false;
                break;
            }
        }
     }

     if (!isValid) {
         message.error('非有效的 SQLite 資料庫檔案!');
         return false;
     }

  } catch (e) {
      console.error("Failed to check magic number", e);
      message.error('檔案讀取失敗');
      return false;
  }

  uploadingSqlite.value = true;
  try {
    const response = await api.uploadSqlite(file);
    sqliteToken.value = response.token;
    dbFilePath.value = response.path;
    sqliteFileName.value = file.name;
    message.success('上傳成功');
  } catch (error) {
    message.error('上傳失敗');
    console.error(error);
  } finally {
    uploadingSqlite.value = false;
  }
  return false; // 阻止自動上傳 (我們手動處理了)
};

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


// 掃描資料庫
const handleScan = async () => {
  if (!connectionString.value) {
    message.warning('請填寫完整的連線資訊');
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

    // 檢查是否有待套用的規則
    const pendingRules = localStorage.getItem('pendingMaskingRules');
    if (pendingRules) {
      try {
        const rules = JSON.parse(pendingRules);
        applyRulesToColumns(rules);
        localStorage.removeItem('pendingMaskingRules');
        message.info('已自動套用之前載入的配置');
      } catch (error) {
        console.error('套用待處理規則失敗:', error);
      }
    } else if (selectedPresetId.value) {
      // 如果有選定的預設腳本，自動套用其規則
      try {
        const preset = presets.value.find(p => p.id === selectedPresetId.value);
        if (preset) {
          applyRulesToColumns(preset.rules);
          message.info('已自動套用共用腳本的遮罩規則');
        }
      } catch (error) {
        console.error('套用共用腳本規則失敗:', error);
      }
    }
  } catch (error) {
    message.error('掃描失敗，請檢查連線資訊');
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

// 匯入配置
const handleImportConfig = () => {
  fileInput.value?.click();
};

// 處理檔案匯入
const handleFileImport = async (event: Event) => {
  const target = event.target as HTMLInputElement;
  const file = target.files?.[0];
  if (!file) return;

  try {
    const text = await file.text();
    const config = JSON.parse(text);

    if (!config.rules || !Array.isArray(config.rules)) {
      message.error('配置檔格式錯誤：缺少 rules 陣列');
      return;
    }

    // 如果還沒掃描，先載入規則到 localStorage
    if (columns.value.length === 0) {
      localStorage.setItem('pendingMaskingRules', JSON.stringify(config.rules));
      message.success(`已載入配置（${config.rules.length} 條規則），請先掃描資料庫`);
      return;
    }

    // 已掃描，直接套用規則
    applyRulesToColumns(config.rules);
    message.success(`已套用 ${config.rules.length} 條規則`);
  } catch (error) {
    message.error('讀取配置檔失敗：' + (error as Error).message);
  } finally {
    // 清空 input，允許重複選擇相同檔案
    target.value = '';
  }
};

// 套用規則到欄位
const applyRulesToColumns = (rules: any[]) => {
  let appliedCount = 0;

  rules.forEach((rule) => {
    const col = columns.value.find(
      (c) => c.table === rule.table_name && c.column === rule.column_name
    );
    if (col) {
      col.isSelected = rule.enabled !== false;
      col.maskType = rule.mask_type;
      col.isAutoDetected = false;
      appliedCount++;
    }
  });

  if (appliedCount < rules.length) {
    message.warning(`已套用 ${appliedCount}/${rules.length} 條規則（部分欄位不存在）`);
  }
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
  message.success('私人腳本已儲存');
};

// 載入暫存配置
const handleLoadSavedConfig = () => {
  const savedRules = localStorage.getItem('maskingRules');
  if (!savedRules) {
    message.info('沒有找到私人腳本');
    return;
  }

  try {
    const rules = JSON.parse(savedRules);
    if (!Array.isArray(rules)) {
      message.error('私人腳本格式錯誤');
      return;
    }

    applyRulesToColumns(rules);
    message.success(`已載入 ${rules.length} 條私人腳本規則`);
  } catch (error) {
    message.error('載入私人腳本失敗');
  }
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

  // 將規則存到本地（使用 sessionStorage，關閉頁籤即清除），供執行頁面使用
  sessionStorage.setItem('maskingRules', JSON.stringify(rules));
  sessionStorage.setItem('maskingRules', JSON.stringify(rules));
  sessionStorage.setItem('sourceConnection', connectionString.value);
  if (sqliteToken.value) {
    sessionStorage.setItem('sqliteToken', sqliteToken.value);
    sessionStorage.setItem('sqliteFileName', sqliteFileName.value);
  } else {
    sessionStorage.removeItem('sqliteToken');
    sessionStorage.removeItem('sqliteFileName');
  }

  router.push('/execute');
};

// 載入預設腳本列表
const loadPresets = async () => {
  try {
    presets.value = await api.getPresets();
  } catch (error) {
    console.error('載入共用腳本失敗:', error);
  }
};

// 載入選中的預設
const handleLoadPreset = async (presetId: string | undefined) => {
  if (!presetId) return;

  try {
    const preset = await api.getPreset(presetId);

    // Parse connection string to fill fields
    if (preset.source_connection) {
       parseConnectionString(preset.source_connection);
    }

    message.success(`已載入共用腳本: ${preset.system_name} - ${preset.scenario_name}`);

    // 如果已經掃描過，立即套用規則
    if (columns.value.length > 0) {
      applyRulesToColumns(preset.rules);
      message.info('已套用共用腳本的遮罩規則');
    } else {
      // 尚未掃描，將規則暫存到 localStorage，掃描後自動套用
      localStorage.setItem('pendingMaskingRules', JSON.stringify(preset.rules));
      message.info('共用腳本已載入，掃描後將自動套用規則');
    }
  } catch (error) {
    message.error('載入共用腳本失敗');
  }
};


// 顯示儲存預設對話框
const showSavePresetModal = () => {
  savePresetModalVisible.value = true;
  savePresetForm.systemName = '';
  savePresetForm.scenarioName = '';
};

// 確認儲存預設
const handleSavePresetConfirm = () => {
  if (!savePresetForm.systemName || !savePresetForm.scenarioName) {
    message.warning('請輸入系統名稱與情境名稱');
    return;
  }

  handleSaveAsPreset(savePresetForm.systemName, savePresetForm.scenarioName);
  savePresetModalVisible.value = false;
};

// 儲存為預設腳本
const handleSaveAsPreset = async (systemName: string, scenarioName: string) => {
  const rules = columns.value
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

  try {
    await api.createPreset({
      system_name: systemName,
      scenario_name: scenarioName,
      source_connection: connectionString.value,
      in_place: false,
      rules,
    });
    message.success('共用腳本已儲存');
    loadPresets(); // 重新載入列表
  } catch (error) {
    message.error('儲存共用腳本失敗');
  }
};

// 初始化
loadMaskTypes();
loadPresets();

// 清除敏感資料（頁面卸載時）
onBeforeUnmount(() => {
  // 不清除 pendingMaskingRules 和 maskingRules（這些不含密碼）
});

// 路由離開時清除連線字串
onBeforeRouteLeave(() => {
  // sourceConnection 已改用 sessionStorage，會自動清除
  return true;
});
</script>

