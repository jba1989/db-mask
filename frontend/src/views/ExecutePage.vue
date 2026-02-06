<template>
  <div>
    <a-card title="▶️ 執行資料遮罩">
      <a-steps :current="currentStep" style="margin-bottom: 24px;">
        <a-step title="設定資料庫" />
        <a-step title="確認規則" />
        <a-step title="執行遮罩" />
        <a-step title="完成" />
      </a-steps>

      <!-- 步驟 1: 設定資料庫 -->
      <div v-if="currentStep === 0">
        <a-row :gutter="24" justify="center">
          <!-- 來源資料庫 -->
          <a-col :xs="24" :lg="16" style="margin-bottom: 24px;">
            <a-card size="small" title="來源資料庫 (將被直接覆寫)" :bordered="false" style="background-color: #fff1f0; height: 100%; border: 1px solid #ffa39e;">
              <a-form layout="horizontal" :label-col="{ span: 6 }" :wrapper-col="{ span: 18 }" labelAlign="left">
                <a-form-item label="Database Type" required>
                  <a-select v-model:value="sourceConfig.dbType" placeholder="Select Type">
                    <a-select-option value="postgresql">PostgreSQL</a-select-option>
                    <a-select-option value="mysql">MySQL</a-select-option>
                    <a-select-option value="sqlite">SQLite</a-select-option>
                  </a-select>
                </a-form-item>

                <template v-if="sourceConfig.dbType === 'sqlite'">
                   <a-form-item label="Database File" required>
                     <a-input v-model:value="sourceConfig.dbFilePath" placeholder="/path/to/database.db">
                       <template #prefix><FolderOpenOutlined /></template>
                     </a-input>
                   </a-form-item>
                </template>

                <template v-else>
                  <a-form-item label="Host" required>
                    <a-input v-model:value="sourceConfig.dbHost" placeholder="localhost" />
                  </a-form-item>

                  <a-form-item label="Port" required>
                    <a-input-number v-model:value="sourceConfig.dbPort" style="width: 100%;" :min="1" :max="65535" />
                  </a-form-item>

                  <a-form-item label="DB User" required>
                    <a-input v-model:value="sourceConfig.dbUser" placeholder="User" />
                  </a-form-item>

                  <a-form-item label="DB Password">
                    <a-input-password v-model:value="sourceConfig.dbPassword" placeholder="Password" />
                  </a-form-item>

                  <a-form-item label="Database Name" required>
                    <a-input v-model:value="sourceConfig.dbName" placeholder="Database Name" />
                  </a-form-item>
                </template>
              </a-form>
              <div style="margin-top: 20px;">
                <a-alert
                  message="注意：此操作為就地覆寫"
                  description="系統將直接修改上述來源資料庫的內容。此操作不可逆，請務必在執行前備份您的資料庫。"
                  type="warning"
                  show-icon
                />
              </div>
            </a-card>
          </a-col>
        </a-row>

        <a-row justify="end">
          <a-col>
            <a-button type="primary" size="large" @click="currentStep = 1" :disabled="!sourceConnection">
              下一步
            </a-button>
          </a-col>
        </a-row>
      </div>

      <!-- 步驟 2: 確認規則 -->
      <div v-if="currentStep === 1">
        <a-space direction="vertical" style="width: 100%;" size="large">
          <a-card size="small" title="來源資料庫" style="margin-bottom: 16px; background-color: #fafafa">
             <a-descriptions size="small" :column="2">
                <a-descriptions-item label="Host">{{ sourceConfig.dbHost }}</a-descriptions-item>
                <a-descriptions-item label="Database">{{ sourceConfig.dbName }}</a-descriptions-item>
             </a-descriptions>
          </a-card>

          <a-alert
            :message="`已載入 ${rules.length} 條遮罩規則`"
            type="info"
            show-icon
          />

          <a-table
            :columns="ruleColumns"
            :data-source="rules"
            :pagination="false"
            bordered
            size="small"
          >
            <template #bodyCell="{ column, record }">
              <template v-if="column.key === 'enabled'">
                <a-switch v-model:checked="record.enabled" />
              </template>
            </template>
          </a-table>

          <a-space>
            <a-button @click="currentStep = 0">上一步</a-button>
            <a-button type="primary" @click="currentStep = 2" :disabled="rules.length === 0">
              確認並繼續
            </a-button>
          </a-space>
        </a-space>
      </div>

      <!-- 步驟 3: 執行遮罩 -->
      <div v-if="currentStep === 2">
        <a-space direction="vertical" style="width: 100%;" size="large">
          <a-alert
            message="最後確認"
            description="請核對以下資訊。按下「執行遮罩」後，系統將直接覆寫來源資料庫的指定欄位。此操作不可逆！"
            type="warning"
            show-icon
          />

          <a-card title="📦 資料庫資訊 (就地覆寫)" size="small" :bordered="false" style="background: #fff1f0; border: 1px solid #ffccc7">
             <a-descriptions bordered size="small" :column="1">
                <a-descriptions-item label="Host">{{ sourceConfig.dbHost }}</a-descriptions-item>
                <a-descriptions-item label="Port">{{ sourceConfig.dbPort }}</a-descriptions-item>
                <a-descriptions-item label="Database">{{ sourceConfig.dbName }}</a-descriptions-item>
             </a-descriptions>
          </a-card>

          <a-card title="🛡️ 預計覆寫欄位" size="small">
            <a-table
              :columns="ruleColumns"
              :data-source="rules.filter(r => r.enabled)"
              :pagination="false"
              bordered
              size="small"
              :scroll="{ y: 300 }"
            >
              <template #title>
                共 {{ rules.filter(r => r.enabled).length }} 個欄位將被遮罩
              </template>
            </a-table>
          </a-card>

          <a-space>
            <a-button @click="currentStep = 1">上一步</a-button>
            <a-button
              type="primary"
              danger
              size="large"
              @click="handleExecute"
              :loading="executing"
            >
              <template #icon><PlayCircleOutlined /></template>
              確認執行遮罩
            </a-button>
          </a-space>

          <div v-if="executing">
            <a-progress :percent="progress" status="active" />
            <p style="text-align: center; margin-top: 16px;">執行中，請稍候...</p>
          </div>
        </a-space>
      </div>

      <!-- 步驟 4: 完成 -->
      <div v-if="currentStep === 3">
        <a-result
          :status="executeResult?.success ? 'success' : 'error'"
          :title="executeResult?.success ? '遮罩執行成功' : '遮罩執行失敗'"
          :sub-title="executeResult?.message || `已處理 ${executeResult?.total_rows_processed || 0} 列資料`"
        >
          <template #extra>
            <a-space>
              <a-button type="primary" @click="handleReset">
                返回首頁
              </a-button>
              <a-button @click="currentStep = 0" v-if="!isSqlite">重新執行</a-button>

              <a-button
                v-if="isSqlite && executeResult?.success"
                type="primary"
                style="background-color: #52c41a; border-color: #52c41a;"
                @click="handleDownloadSqlite"
              >
                <template #icon><DownloadOutlined /></template>
                下載已遮罩檔案
              </a-button>
            </a-space>
          </template>
        </a-result>

        <a-divider />

        <a-descriptions title="執行詳情" bordered :column="2">
          <a-descriptions-item label="資料庫">{{ sourceConfig.dbHost }} / {{ sourceConfig.dbName }}</a-descriptions-item>
          <a-descriptions-item label="執行模式">複寫 (Overwrite)</a-descriptions-item>
          <a-descriptions-item label="處理規則數">{{ rules.filter(r => r.enabled).length }}</a-descriptions-item>
          <a-descriptions-item label="處理資料列">{{ executeResult?.total_rows_processed || 0 }}</a-descriptions-item>
        </a-descriptions>
      </div>
    </a-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, reactive, computed, watch } from 'vue';
import { useRouter } from 'vue-router';
import { message } from 'ant-design-vue';
import { PlayCircleOutlined, FolderOpenOutlined, DownloadOutlined } from '@ant-design/icons-vue';
import { api } from '@/api';
import type { MaskRule, MaskResult } from '@/types';

const router = useRouter();

const currentStep = ref(0);
// const sourceConnection = ref('');
// const targetConnection = ref('');
const rules = ref<MaskRule[]>([]);
const executing = ref(false);
const progress = ref(0);
const executeResult = ref<MaskResult | null>(null);

// SQLite 狀態
const isSqlite = ref(false);
const sqliteToken = ref('');
const sqliteFileName = ref('');



const ruleColumns = [
  { title: '資料表', dataIndex: 'table_name', key: 'table_name' },
  { title: '欄位', dataIndex: 'column_name', key: 'column_name' },
  { title: '遮罩類型', dataIndex: 'mask_type', key: 'mask_type' },
  { title: '啟用', key: 'enabled', width: 80 },
];

const sourceConfig = reactive({
  dbType: 'postgresql',
  dbHost: 'localhost',
  dbPort: 5432,
  dbUser: '',
  dbPassword: '',
  dbName: '',
  dbFilePath: '',
});

const sourceConnection = computed(() => {
  if (sourceConfig.dbType === 'sqlite') {
    if (!sourceConfig.dbFilePath) return '';
    return `sqlite://${sourceConfig.dbFilePath}`;
  }
  if (!sourceConfig.dbHost || !sourceConfig.dbPort || !sourceConfig.dbUser || !sourceConfig.dbName || !sourceConfig.dbType) {
    return '';
  }
  const user = encodeURIComponent(sourceConfig.dbUser);
  const pass = encodeURIComponent(sourceConfig.dbPassword);
  return `${sourceConfig.dbType}://${user}:${pass}@${sourceConfig.dbHost}:${sourceConfig.dbPort}/${sourceConfig.dbName}`;
});

// Watch Database Type to auto-fill port
watch(() => sourceConfig.dbType, (newType) => {
  if (newType === 'postgresql') {
    if (sourceConfig.dbPort === 3306) sourceConfig.dbPort = 5432;
    else if (!sourceConfig.dbPort) sourceConfig.dbPort = 5432;
  } else if (newType === 'mysql') {
    if (sourceConfig.dbPort === 5432) sourceConfig.dbPort = 3306;
    else if (!sourceConfig.dbPort) sourceConfig.dbPort = 3306;
  }
});



const parseConnectionString = (connStr: string, config: typeof sourceConfig) => {
  try {
    if (connStr.startsWith('sqlite://')) {
      config.dbType = 'sqlite';
      config.dbFilePath = connStr.replace('sqlite://', '');
      return;
    }

    const url = new URL(connStr);

    // Protocol -> Type
    if (url.protocol.startsWith('postgres')) {
      config.dbType = 'postgresql';
    } else if (url.protocol.startsWith('mysql')) {
      config.dbType = 'mysql';
    }

    config.dbHost = url.hostname;
    config.dbPort = parseInt(url.port) || (config.dbType === 'postgresql' ? 5432 : 3306);
    config.dbUser = decodeURIComponent(url.username);
    config.dbPassword = decodeURIComponent(url.password);
    config.dbName = url.pathname.replace(/^\//, '');

  } catch (e) {
    console.warn('Failed to parse connection string:', e);
  }
};


// 從 sessionStorage 載入規則（讀取後立即清除連線字串）
onMounted(() => {
  // 優先從 sessionStorage 讀取（更安全）
  let savedRules = sessionStorage.getItem('maskingRules');
  let savedSource = sessionStorage.getItem('sourceConnection');

  // 向下相容：如果 sessionStorage 沒有，從 localStorage 讀取
  if (!savedRules) {
    savedRules = localStorage.getItem('maskingRules');
  }

  if (savedRules) {
    rules.value = JSON.parse(savedRules);
  }

  if (savedSource) {
    parseConnectionString(savedSource, sourceConfig);
    // 立即清除連線字串（安全考量）
    sessionStorage.removeItem('sourceConnection');

    // 如果有連線資訊，自動跳過第一步
    if (sourceConfig.dbHost) {
      currentStep.value = 1;
    }
  }

  if (rules.value.length === 0) {
    message.warning('未找到遮罩規則，請先前往掃描與配置頁面');
  }

  // 檢查是否為 SQLite 暫存 session
  const token = sessionStorage.getItem('sqliteToken');
  const fileName = sessionStorage.getItem('sqliteFileName');
  if (token) {
    isSqlite.value = true;
    sqliteToken.value = token;
    sqliteFileName.value = fileName || 'masked.db';
  }
});

// 執行遮罩
const handleExecute = async () => {
  if (!sourceConnection.value) {
    message.error('請輸入來源資料庫連線資訊');
    return;
  }

  executing.value = true;
  progress.value = 0;

  // 模擬進度
  const progressInterval = setInterval(() => {
    if (progress.value < 90) {
      progress.value += 10;
    }
  }, 500);

  try {
    const enabledRules = rules.value.filter((r) => r.enabled);

    const result = await api.executeMask({
      source: sourceConnection.value,
      target: undefined,
      in_place: true,
      rules: enabledRules,
    });

    progress.value = 100;
    executeResult.value = result;
    currentStep.value = 3;

    if (result.success) {
      message.success('遮罩執行成功');
    } else {
      message.error(result.message || '遮罩執行失敗');
    }
  } catch (error: any) {
    message.error(error.response?.data?.message || '執行失敗，請檢查連線和規則');
    executeResult.value = {
      success: false,
      message: error.response?.data?.message || '執行失敗',
      total_rows_processed: 0,
      execution_time_ms: 0,
      masked_tables_count: 0
    };
    currentStep.value = 3;
  } finally {
    clearInterval(progressInterval);
    executing.value = false;
  }
};

// 下載 SQLite 檔案
const handleDownloadSqlite = () => {
   if (!sqliteToken.value) return;

   const url = api.getDownloadUrl(sqliteToken.value);
   // 建立隱藏的 link 觸發下載
   const link = document.createElement('a');
   link.href = url;
   // filename 會由 Content-Disposition header 決定，但這裡也可以預設一下
   link.download = `masked_${sqliteFileName.value}`;
   document.body.appendChild(link);
   link.click();
   document.body.removeChild(link);

   message.success('下載已開始');
};

// 重置 (包含清理暫存檔)
const handleReset = async () => {
  // 如果是 SQLite，嘗試清理伺服器上的暫存檔
  if (isSqlite.value && sqliteToken.value) {
    try {
       await api.deleteSqlite(sqliteToken.value);
       console.log('暫存檔已清理');
    } catch (e) {
       console.warn('清理暫存檔失敗 (可能已下載後刪除或未建立)');
    }
  }

  // 清除所有暫存資料
  sessionStorage.removeItem('maskingRules');
  sessionStorage.removeItem('sourceConnection');
  router.push('/');
};

// 頁面卸載時清除敏感資料
onBeforeUnmount(() => {
  sessionStorage.removeItem('sourceConnection');
});
</script>
