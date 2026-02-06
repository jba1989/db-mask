<template>
  <div>
    <div class="mb-6">
      <h1 class="text-2xl font-bold text-gray-800">{{ $t('scan.title') }}</h1>
    </div>

    <!-- 步驟說明 -->
    <a-alert
      :message="$t('scan.steps_alert.message')"
      :description="$t('scan.steps_alert.description')"
      type="info"
      show-icon
      class="mb-6"
    />

    <a-space direction="vertical" style="width: 100%; margin-bottom: 24px;" size="large">
      <!-- 預設配置選擇 - 精緻設計 -->
      <div class="preset-selector">
        <label class="preset-label">{{ $t('scan.preset_label') }}</label>
        <a-select
          v-model:value="selectedPresetId"
          class="preset-select"
          :placeholder="$t('scan.preset_placeholder')"
          @change="handleLoadPreset"
          allow-clear
        >
          <a-select-option value="">{{ $t('scan.preset_none') }}</a-select-option>
          <a-select-option v-for="preset in presets" :key="preset.id" :value="preset.id">
            {{ preset.system_name }} - {{ preset.scenario_name }}
          </a-select-option>
        </a-select>
      </div>

      <!-- 連線資訊表單 -->
      <a-card :title="$t('scan.connection.title')" class="mb-6 shadow-sm" style="max-width: 500px; margin: 0 auto; background-color: #f5f5f5;">
        <a-form layout="horizontal" :label-col="{ span: 8 }" :wrapper-col="{ span: 16 }" labelAlign="left">
          <!-- DB Type -->
          <a-form-item :label="$t('scan.connection.type_label')">
            <a-select v-model:value="dbType">
              <a-select-option value="postgresql">PostgreSQL</a-select-option>
              <a-select-option value="mysql">MySQL</a-select-option>
              <a-select-option value="sqlite">SQLite</a-select-option>
            </a-select>
          </a-form-item>

          <template v-if="dbType === 'sqlite'">
            <a-form-item :label="$t('scan.connection.file_label')" :help="$t('scan.connection.file_help')">
              <div class="flex items-center gap-2">
                <input
                  type="file"
                  ref="fileInput"
                  accept=".db,.sqlite,.sqlite3"
                  class="hidden"
                  @change="handleFileUpload"
                />
                <a-button @click="triggerFileUpload" :loading="uploadingSqlite">
                  <template #icon><UploadOutlined /></template>
                  {{ sqliteToken ? $t('scan.connection.reupload_btn') : $t('scan.connection.upload_btn') }}
                </a-button>
                <span v-if="sqliteFileName" class="text-gray-600">
                  <CheckCircleOutlined class="text-green-500" /> {{ sqliteFileName }} ({{ $t('scan.connection.uploaded') }})
                </span>
              </div>
            </a-form-item>
          </template>

          <template v-else>
            <!-- Host -->
            <a-form-item :label="$t('scan.connection.host_label')">
              <a-input v-model:value="dbHost" placeholder="localhost" />
            </a-form-item>

            <a-form-item :label="$t('scan.connection.port_label')">
              <a-input-number v-model:value="dbPort" class="w-full" />
            </a-form-item>

            <!-- DB User -->
            <a-form-item :label="$t('scan.connection.user_label')">
              <a-input v-model:value="dbUser" />
            </a-form-item>

            <!-- DB Password -->
            <a-form-item :label="$t('scan.connection.password_label')">
              <a-input-password v-model:value="dbPassword" />
            </a-form-item>

            <!-- Database Name -->
            <a-form-item :label="$t('scan.connection.db_name_label')">
              <a-input v-model:value="dbName" />
            </a-form-item>
          </template>

          <a-form-item :wrapper-col="{ span: 24 }" style="text-align: right; margin-bottom: 0;">
             <a-button type="primary" @click="handleScan" :loading="scanning" style="width: 150px;">
               <template #icon><ScanOutlined /></template>
               {{ $t('scan.connection.scan_btn') }}
             </a-button>
          </a-form-item>
        </a-form>
      </a-card>

      <!-- 步驟 2 & 3 & 4: 顯示掃描結果 + 偵測 + 手動調整 -->
      <div v-if="columns.length > 0">
        <a-divider />

        <!-- 篩選工具列 - 精緻極簡設計 -->
        <div class="filter-toolbar">
          <!-- 第一層: 主要操作區 -->
          <div class="toolbar-section toolbar-actions">
            <a-button type="primary" @click="handleDetect" :loading="detecting" class="toolbar-btn">
              <template #icon><BulbOutlined /></template>
              {{ $t('scan.toolbar.detect_btn') }}
            </a-button>

            <a-button @click="handleSelectAll" class="toolbar-btn">{{ $t('scan.toolbar.select_all') }}</a-button>
            <a-button @click="handleDeselectAll" class="toolbar-btn">{{ $t('scan.toolbar.deselect_all') }}</a-button>

            <a-dropdown>
              <template #overlay>
                <a-menu @click="handleBatchMaskType">
                  <a-menu-item v-for="type in maskTypes" :key="type.type">
                    {{ $t(`scan.mask_types.${type.type}`) }}
                  </a-menu-item>
                </a-menu>
              </template>
              <a-button class="toolbar-btn">
                {{ $t('scan.toolbar.batch_set') }} <DownOutlined />
              </a-button>
            </a-dropdown>
          </div>

          <!-- 第二層: 篩選控制區 -->
          <div class="toolbar-section toolbar-filters">
            <div class="filter-group">
              <label class="filter-label">{{ $t('scan.toolbar.search_label') }}</label>
              <a-input-search
                v-model:value="searchText"
                :placeholder="$t('scan.toolbar.search_placeholder')"
                class="toolbar-input"
              />
            </div>

            <div class="filter-group">
              <label class="filter-label">{{ $t('scan.toolbar.filter_table_label') }}</label>
              <a-select
                v-model:value="filterTable"
                mode="multiple"
                class="toolbar-select"
                :placeholder="$t('scan.toolbar.filter_table')"
                allow-clear
                :max-tag-count="1"
              >
                <a-select-option v-for="table in uniqueTables" :key="table" :value="table">
                  {{ table }}
                </a-select-option>
              </a-select>
            </div>

            <div class="filter-group" v-if="dbType === 'postgresql'">
              <label class="filter-label">{{ $t('scan.toolbar.filter_schema_label') }}</label>
              <a-select
                v-model:value="filterSchema"
                class="toolbar-select-small"
                :placeholder="$t('scan.toolbar.filter_schema')"
                allow-clear
              >
                <a-select-option value="">{{ $t('scan.toolbar.status_all') }}</a-select-option>
                <a-select-option v-for="sc in uniqueSchemas" :key="sc" :value="sc">{{ sc }}</a-select-option>
              </a-select>
            </div>

            <div class="filter-group">
              <label class="filter-label">{{ $t('scan.toolbar.filter_type_label') }}</label>
              <a-select
                v-model:value="filterDataType"
                class="toolbar-select-small"
                :placeholder="$t('scan.toolbar.filter_type')"
                allow-clear
              >
                <a-select-option value="">{{ $t('scan.toolbar.status_all') }}</a-select-option>
                <a-select-option v-for="dt in uniqueDataTypes" :key="dt" :value="dt">{{ dt }}</a-select-option>
              </a-select>
            </div>

            <div class="filter-group">
              <label class="filter-label">{{ $t('scan.toolbar.filter_status_label') }}</label>
              <a-select
                v-model:value="filterSelection"
                class="toolbar-select-small"
                :placeholder="$t('scan.toolbar.filter_status')"
              >
                <a-select-option value="all">{{ $t('scan.toolbar.status_all') }}</a-select-option>
                <a-select-option value="selected">{{ $t('scan.toolbar.status_selected') }}</a-select-option>
                <a-select-option value="unselected">{{ $t('scan.toolbar.status_unselected') }}</a-select-option>
              </a-select>
            </div>
          </div>

          <!-- 第三層: 配置管理區 -->
          <div class="toolbar-section toolbar-config">
            <a-button @click="handleImportConfig" class="toolbar-btn">
              <template #icon><UploadOutlined /></template>
              {{ $t('scan.toolbar.import_btn') }}
            </a-button>
            <a-button @click="handleExportConfig" class="toolbar-btn">
              <template #icon><DownloadOutlined /></template>
              {{ $t('scan.toolbar.export_btn') }}
            </a-button>
            <input
              ref="fileInput"
              type="file"
              accept=".json"
              style="display: none;"
              @change="handleFileImport"
            />
          </div>
        </div>

        <!-- 表格 -->
        <a-table
          :row-selection="{ selectedRowKeys, onChange: onSelectChange }"
          :columns="tableColumns"
          :data-source="filteredColumns"
          :pagination="{ pageSize: 20 }"
          :row-key="(record: any) => `${record.table}.${record.column}`"
          bordered
        >
          <template #bodyCell="{ column, record }">
            <template v-if="column.key === 'maskType'">
              <a-select
                v-model:value="record.maskType"
                style="width: 100%"
                :placeholder="$t('scan.table.select_mask_placeholder')"
                @change="onMaskTypeChange(record)"
                :disabled="!record.isSelected"
              >
                <a-select-option :value="null">{{ $t('scan.table.no_mask') }}</a-select-option>
                <a-select-option v-for="type in maskTypes" :key="type.type" :value="type.type">
                  {{ $t(`scan.mask_types.${type.type}`) }}
                </a-select-option>
              </a-select>
            </template>
            <template v-else-if="column.key === 'status'">
               <a-tag v-if="record.isAutoDetected" color="blue">{{ $t('scan.table.status_detected') }}</a-tag>
               <a-tag v-else-if="record.maskType" color="green">{{ $t('scan.table.status_manual') }}</a-tag>
               <a-tag v-else color="default">{{ $t('scan.table.status_unset') }}</a-tag>
            </template>
          </template>
        </a-table>


        <!-- 底部動作區 - 精緻設計 -->
        <div class="bottom-actions">
          <!-- 左側: 配置管理操作 -->
          <div class="actions-left">
            <a-button @click="handleSaveConfig" class="action-btn">
              <template #icon><SaveOutlined /></template>
              {{ $t('scan.actions.save_private_btn') }}
            </a-button>
            <a-button @click="handleLoadSavedConfig" class="action-btn">
              <template #icon><UploadOutlined /></template>
              {{ $t('scan.actions.load_private_btn') }}
            </a-button>
            <a-button @click="showSavePresetModal" class="action-btn">
              <template #icon><SaveOutlined /></template>
              {{ $t('scan.actions.save_shared_btn') }}
            </a-button>
          </div>

          <!-- 右側: 主要執行操作 -->
          <div class="actions-right">
            <a-button
              type="primary"
              @click="handleProceedToExecute"
              :disabled="selectedRowKeys.length === 0"
              class="action-btn-primary"
            >
              {{ $t('scan.actions.execute_btn') }} <PlayCircleOutlined />
            </a-button>
          </div>
        </div>
      </div>
    </a-space>

    <a-modal
      v-model:open="savePresetModalVisible"
      :title="$t('scan.modals.save_shared_title')"
      @ok="handleSavePresetConfirm"
      :okText="$t('scan.modals.save')"
      :cancelText="$t('scan.modals.cancel')"
    >
      <a-form layout="vertical">
        <a-form-item :label="$t('scan.modals.system_name')" required>
          <a-input v-model:value="savePresetForm.systemName" :placeholder="$t('scan.modals.system_name_placeholder')" />
        </a-form-item>
        <a-form-item :label="$t('scan.modals.scenario_name')" required>
          <a-input v-model:value="savePresetForm.scenarioName" :placeholder="$t('scan.modals.scenario_name_placeholder')" />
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
  CheckCircleOutlined,
} from '@ant-design/icons-vue';
import { useI18n } from 'vue-i18n';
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
const sqliteToken = ref<string>('');
const { t } = useI18n();
const sqliteFileName = ref('');
const uploadingSqlite = ref(false);

const triggerFileUpload = () => {
  fileInput.value?.click();
};

const handleFileUpload = (event: Event) => {
  const target = event.target as HTMLInputElement;
  const file = target.files?.[0];
  if (file) {
    handleSqliteUpload(file);
  }
  // Clear input
  target.value = '';
};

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
// 表格列定義
const tableColumns = computed(() => [
  { title: t('scan.table.table'), dataIndex: 'table', key: 'table', width: 200 },
  { title: t('scan.table.column'), dataIndex: 'column', key: 'column', width: 200 },
  { title: t('scan.table.data_type'), dataIndex: 'dataType', key: 'dataType', width: 150 },
  { title: t('scan.table.mask_type'), key: 'maskType', width: 300 },
  { title: t('scan.table.status'), key: 'status', width: 100 },
]);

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
    message.error(t('scan.messages.file_size_error'));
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
         message.error(t('scan.messages.invalid_sqlite'));
         return false;
     }

  } catch (e) {
      console.error("Failed to check magic number", e);
      message.error(t('scan.messages.file_read_fail'));
      return false;
  }

  uploadingSqlite.value = true;
  try {
    const response = await api.uploadSqlite(file);
    sqliteToken.value = response.token;
    dbFilePath.value = response.path;
    sqliteFileName.value = file.name;
    message.success(t('scan.messages.upload_success'));
  } catch (error) {
    message.error(t('scan.messages.upload_fail'));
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
    message.error(t('scan.messages.load_mask_types_fail'));
  }
};


// 掃描資料庫
const handleScan = async () => {
  if (!connectionString.value) {
    message.warning(t('scan.messages.scan_fail'));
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
    message.success(t('scan.messages.scan_success', { count: allColumns.length }));

    // 檢查是否有待套用的規則
    const pendingRules = localStorage.getItem('pendingMaskingRules');
    if (pendingRules) {
      try {
        const rules = JSON.parse(pendingRules);
        applyRulesToColumns(rules);
        localStorage.removeItem('pendingMaskingRules');
        message.info(t('scan.messages.apply_pending'));
      } catch (error) {
        console.error('套用待處理規則失敗:', error);
      }
    } else if (selectedPresetId.value) {
      // 如果有選定的預設腳本，自動套用其規則
      try {
        const preset = presets.value.find(p => p.id === selectedPresetId.value);
        if (preset) {
          applyRulesToColumns(preset.rules);
          message.info(t('scan.messages.apply_shared'));
        }
      } catch (error) {
        console.error('套用共用腳本規則失敗:', error);
      }
    }
  } catch (error) {
    message.error(t('scan.messages.scan_fail'));
  } finally {
    scanning.value = false;
  }
};

// 自動偵測機敏欄位
const handleDetect = async () => {
  if (!connectionString.value) {
    message.warning(t('scan.messages.detect_warning'));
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

    message.success(t('scan.messages.detect_success', { count: result.sensitive_fields.length }));
  } catch (error) {
    message.error(t('scan.messages.detect_fail'));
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
  message.success(t('scan.messages.batch_success', { count: selectedRowKeys.value.length }));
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
      message.error(t('scan.messages.config_format_error'));
      return;
    }

    // 如果還沒掃描，先載入規則到 localStorage
    if (columns.value.length === 0) {
      localStorage.setItem('pendingMaskingRules', JSON.stringify(config.rules));
      message.success(t('scan.messages.load_config_success', { count: config.rules.length }));
      return;
    }

    // 已掃描，直接套用規則
    applyRulesToColumns(config.rules);
    message.success(t('scan.messages.apply_config_success', { count: config.rules.length }));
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
    message.warning(t('scan.messages.apply_partial_warning', { applied: appliedCount, total: rules.length }));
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
  message.success(t('scan.messages.export_success'));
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
  message.success(t('scan.messages.save_private_success'));
};

// 載入暫存配置
const handleLoadSavedConfig = () => {
  const savedRules = localStorage.getItem('maskingRules');
  if (!savedRules) {
    message.info(t('scan.messages.no_private_script'));
    return;
  }

  try {
    const rules = JSON.parse(savedRules);
    if (!Array.isArray(rules)) {
      message.error(t('scan.messages.private_script_error'));
      return;
    }

    applyRulesToColumns(rules);
    message.success(t('scan.messages.load_private_success', { count: rules.length }));
  } catch (error) {
    message.error(t('scan.messages.load_private_fail'));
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
    message.warning(t('scan.messages.select_warning'));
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

    message.success(t('scan.messages.load_shared_success', { system: preset.system_name, scenario: preset.scenario_name }));

    // 如果已經掃描過，立即套用規則
    if (columns.value.length > 0) {
      applyRulesToColumns(preset.rules);
      message.info(t('scan.messages.apply_shared'));
    } else {
      // 尚未掃描，將規則暫存到 localStorage，掃描後自動套用
      localStorage.setItem('pendingMaskingRules', JSON.stringify(preset.rules));
      message.info(t('scan.messages.shared_loaded_pending'));
    }
  } catch (error) {
    message.error(t('scan.messages.load_shared_fail'));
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
    message.warning(t('scan.messages.save_shared_warning'));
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
    message.warning(t('scan.messages.select_warning'));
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
    message.success(t('scan.messages.save_shared_success'));
    loadPresets(); // 重新載入列表
  } catch (error) {
    message.error(t('scan.messages.save_shared_fail'));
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

<style scoped>
/* 精緻極簡主義 - 篩選工具列樣式 */
.filter-toolbar {
  display: flex;
  flex-direction: column;
  gap: 24px;
  margin-bottom: 24px;
  padding: 20px;
  background: #fafafa;
  border-radius: 8px;
  border: 1px solid rgba(0, 0, 0, 0.06);
}

/* 工具列區塊 */
.toolbar-section {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 12px;
}

/* 主要操作區 - 視覺權重最高 */
.toolbar-actions {
  padding-bottom: 24px;
  border-bottom: 1px solid rgba(0, 0, 0, 0.06);
}

/* 篩選控制區 */
.toolbar-filters {
  padding-bottom: 24px;
  border-bottom: 1px solid rgba(0, 0, 0, 0.06);
}

/* 配置管理區 */
.toolbar-config {
  /* 最後一個區塊,不需要底部邊框 */
}

/* 篩選組 - 包含 label 和控制項 */
.filter-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 160px;
}

/* Label 樣式 - 優雅且清晰 */
.filter-label {
  font-size: 12px;
  font-weight: 500;
  color: rgba(0, 0, 0, 0.65);
  line-height: 1.5;
  margin: 0;
  padding: 0;
}

/* 統一所有控制項高度為 40px */
.toolbar-btn,
.toolbar-input,
.toolbar-select,
.toolbar-select-small {
  height: 40px !important;
}

/* 按鈕樣式 */
.toolbar-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: auto;
  padding: 0 16px;
}

/* 輸入框樣式 */
.toolbar-input {
  width: 220px;
}

.toolbar-input :deep(.ant-input) {
  height: 40px;
}

.toolbar-input :deep(.ant-input-search-button) {
  height: 40px;
}

/* 下拉選單樣式 */
.toolbar-select {
  min-width: 200px;
  max-width: 400px;
}

.toolbar-select-small {
  width: 160px;
}

.toolbar-select :deep(.ant-select-selector),
.toolbar-select-small :deep(.ant-select-selector) {
  height: 40px !important;
  display: flex;
  align-items: center;
}

/* 響應式設計 - 小螢幕適配 */
@media (max-width: 1200px) {
  .filter-group {
    min-width: 140px;
  }

  .toolbar-input {
    width: 180px;
  }

  .toolbar-select {
    min-width: 160px;
  }

  .toolbar-select-small {
    width: 140px;
  }
}

@media (max-width: 768px) {
  .filter-toolbar {
    padding: 16px;
  }

  .toolbar-section {
    gap: 8px;
  }

  .filter-group {
    width: 100%;
    min-width: auto;
  }

  .toolbar-input,
  .toolbar-select,
  .toolbar-select-small {
    width: 100%;
    max-width: none;
  }

  .bottom-actions {
    flex-direction: column;
    gap: 12px;
  }

  .actions-left,
  .actions-right {
    width: 100%;
  }

  .actions-left {
    justify-content: flex-start;
  }
}

/* 底部動作區域樣式 */
.bottom-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-top: 24px;
  padding: 20px;
  background: #fafafa;
  border-radius: 8px;
  border: 1px solid rgba(0, 0, 0, 0.06);
  gap: 16px;
}

.actions-left {
  display: flex;
  gap: 12px;
  flex-wrap: wrap;
}

.actions-right {
  display: flex;
  gap: 12px;
}

/* 統一按鈕高度 */
.action-btn {
  height: 40px !important;
  padding: 0 20px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

/* 主要執行按鈕 - 更大更突出 */
.action-btn-primary {
  height: 48px !important;
  padding: 0 32px;
  font-size: 16px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 2px 8px rgba(22, 119, 255, 0.2);
  transition: all 0.3s ease;
}

.action-btn-primary:hover:not(:disabled) {
  box-shadow: 0 4px 12px rgba(22, 119, 255, 0.3);
  transform: translateY(-1px);
}

.action-btn-primary:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

/* 預設配置選單樣式 */
.preset-selector {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 20px;
  background: #fafafa;
  border-radius: 8px;
  border: 1px solid rgba(0, 0, 0, 0.06);
  margin-bottom: 8px;
}

.preset-label {
  font-size: 13px;
  font-weight: 500;
  color: rgba(0, 0, 0, 0.65);
  line-height: 1.5;
  margin: 0;
  padding: 0;
}

.preset-select {
  width: 100%;
}

.preset-select :deep(.ant-select-selector) {
  height: 40px !important;
  display: flex;
  align-items: center;
}
</style>
