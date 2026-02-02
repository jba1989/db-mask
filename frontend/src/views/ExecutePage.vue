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
        <a-row :gutter="24">
          <!-- 來源資料庫 -->
          <a-col :xs="24" :lg="12" style="margin-bottom: 24px;">
            <a-card size="small" title="來源資料庫" :bordered="false" style="background-color: #f5f5f5; height: 100%;">
              <a-form layout="horizontal" :label-col="{ span: 8 }" :wrapper-col="{ span: 16 }" labelAlign="left">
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
            </a-card>
          </a-col>

          <!-- 目標資料庫 -->
          <a-col :xs="24" :lg="12" style="margin-bottom: 24px;">
            <a-card size="small" title="目標資料庫" :bordered="false" style="background-color: #f5f5f5; height: 100%;">
              <template #extra>
                <a-switch v-model:checked="useTargetDb" checked-children="指定" un-checked-children="就地" />
              </template>

              <div v-if="useTargetDb">
                <a-form layout="horizontal" :label-col="{ span: 8 }" :wrapper-col="{ span: 16 }" labelAlign="left">
                  <a-form-item label="Database Type" required>
                    <a-select v-model:value="targetConfig.dbType" placeholder="Select Type">
                      <a-select-option value="postgresql">PostgreSQL</a-select-option>
                      <a-select-option value="mysql">MySQL</a-select-option>
                      <a-select-option value="sqlite">SQLite</a-select-option>
                    </a-select>
                  </a-form-item>

                  <template v-if="targetConfig.dbType === 'sqlite'">
                     <a-form-item label="Database File" required>
                       <a-input v-model:value="targetConfig.dbFilePath" placeholder="/path/to/target.db">
                         <template #prefix><FolderOpenOutlined /></template>
                       </a-input>
                     </a-form-item>
                  </template>

                  <template v-else>
                    <a-form-item label="Host" required>
                      <a-input v-model:value="targetConfig.dbHost" placeholder="localhost" />
                    </a-form-item>

                    <a-form-item label="Port" required>
                      <a-input-number v-model:value="targetConfig.dbPort" style="width: 100%;" :min="1" :max="65535" />
                    </a-form-item>

                    <a-form-item label="DB User" required>
                      <a-input v-model:value="targetConfig.dbUser" placeholder="User" />
                    </a-form-item>

                    <a-form-item label="DB Password">
                      <a-input-password v-model:value="targetConfig.dbPassword" placeholder="Password" />
                    </a-form-item>

                    <a-form-item label="Database Name" required>
                      <a-input v-model:value="targetConfig.dbName" placeholder="Database Name" />
                    </a-form-item>
                  </template>
                </a-form>
              </div>
              <div v-else style="padding: 24px 0;">
                <a-alert
                  message="就地覆寫 (In-Place)"
                  description="警告：將直接修改來源資料庫的內容。此操作不可逆，請確保已備份資料。"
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
            message="確認執行"
            :description="`將對 ${sourceConnection} 執行遮罩操作，${targetConnection ? '結果寫入目標資料庫' : '就地覆寫'}`"
            type="warning"
            show-icon
          />

          <a-space>
            <a-button @click="currentStep = 1">上一步</a-button>
            <a-button
              type="primary"
              danger
              @click="handleExecute"
              :loading="executing"
            >
              <template #icon><PlayCircleOutlined /></template>
              執行遮罩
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
          :sub-title="executeResult?.message || `已處理 ${executeResult?.rows_processed || 0} 列資料`"
        >
          <template #extra>
            <a-space>
              <a-button type="primary" @click="handleReset">
                返回首頁
              </a-button>
              <a-button @click="currentStep = 0">重新執行</a-button>
            </a-space>
          </template>
        </a-result>

        <a-divider />

        <a-descriptions title="執行詳情" bordered :column="2">
          <a-descriptions-item label="來源資料庫">{{ sourceConnection }}</a-descriptions-item>
          <a-descriptions-item label="目標資料庫">{{ targetConnection || '就地覆寫' }}</a-descriptions-item>
          <a-descriptions-item label="處理規則數">{{ rules.filter(r => r.enabled).length }}</a-descriptions-item>
          <a-descriptions-item label="處理資料列">{{ executeResult?.rows_processed || 0 }}</a-descriptions-item>
        </a-descriptions>
      </div>
    </a-card>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, reactive, computed, watch } from 'vue';
import { useRouter } from 'vue-router';
import { message } from 'ant-design-vue';
import { PlayCircleOutlined, FolderOpenOutlined } from '@ant-design/icons-vue';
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

const useTargetDb = ref(false);

const sourceConfig = reactive({
  dbType: 'postgresql',
  dbHost: 'localhost',
  dbPort: 5432,
  dbUser: '',
  dbPassword: '',
  dbName: '',
  dbFilePath: '',
});

const targetConfig = reactive({
  dbType: 'postgresql',
  dbHost: 'localhost',
  dbPort: 5432,
  dbUser: '',
  dbPassword: '',
  dbName: '',
  dbFilePath: '',
});

const ruleColumns = [
  { title: '資料表', dataIndex: 'table_name', key: 'table_name' },
  { title: '欄位', dataIndex: 'column_name', key: 'column_name' },
  { title: '遮罩類型', dataIndex: 'mask_type', key: 'mask_type' },
  { title: '啟用', key: 'enabled', width: 80 },
];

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

const targetConnection = computed(() => {
  if (!useTargetDb.value) return '';
  if (targetConfig.dbType === 'sqlite') {
    if (!targetConfig.dbFilePath) return '';
    return `sqlite://${targetConfig.dbFilePath}`;
  }
  if (!targetConfig.dbHost || !targetConfig.dbPort || !targetConfig.dbUser || !targetConfig.dbName || !targetConfig.dbType) {
    return '';
  }
  const user = encodeURIComponent(targetConfig.dbUser);
  const pass = encodeURIComponent(targetConfig.dbPassword);
  return `${targetConfig.dbType}://${user}:${pass}@${targetConfig.dbHost}:${targetConfig.dbPort}/${targetConfig.dbName}`;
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

watch(() => targetConfig.dbType, (newType) => {
  if (newType === 'postgresql') {
    if (targetConfig.dbPort === 3306) targetConfig.dbPort = 5432;
    else if (!targetConfig.dbPort) targetConfig.dbPort = 5432;
  } else if (newType === 'mysql') {
    if (targetConfig.dbPort === 5432) targetConfig.dbPort = 3306;
    else if (!targetConfig.dbPort) targetConfig.dbPort = 3306;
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
  }

  if (rules.value.length === 0) {
    message.warning('未找到遮罩規則，請先前往掃描與配置頁面');
  }
});

// 執行遮罩
const handleExecute = async () => {
  if (!sourceConnection.value) {
    message.error('請輸入來源資料庫連線資訊');
    return;
  }

  if (useTargetDb.value && !targetConnection.value) {
     message.error('請輸入目標資料庫連線資訊');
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
      target: targetConnection.value || undefined,
      in_place: !targetConnection.value,  // 沒有目標資料庫時，設定為就地覆寫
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
    };
    currentStep.value = 3;
  } finally {
    clearInterval(progressInterval);
    executing.value = false;
  }
};

// 重置
const handleReset = () => {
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
