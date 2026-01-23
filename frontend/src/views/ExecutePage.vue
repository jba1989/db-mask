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
        <a-space direction="vertical" style="width: 100%;" size="large">
          <a-form :label-col="{ span: 4 }" :wrapper-col="{ span: 16 }">
            <a-form-item label="來源資料庫" required>
              <a-input
                v-model:value="sourceConnection"
                placeholder="postgresql://user:pass@prod:5432/db"
              />
            </a-form-item>
            <a-form-item label="目標資料庫">
              <a-input
                v-model:value="targetConnection"
                placeholder="postgresql://user:pass@test:5432/db (留空則就地覆寫)"
              />
              <template #extra>
                <a-alert
                  message="警告：就地覆寫會直接修改來源資料庫，建議使用目標資料庫"
                  type="warning"
                  show-icon
                  v-if="!targetConnection"
                  style="margin-top: 8px;"
                />
              </template>
            </a-form-item>
          </a-form>

          <a-button type="primary" @click="currentStep = 1" :disabled="!sourceConnection">
            下一步
          </a-button>
        </a-space>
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
import { ref, onMounted, onBeforeUnmount } from 'vue';
import { useRouter } from 'vue-router';
import { message } from 'ant-design-vue';
import { PlayCircleOutlined } from '@ant-design/icons-vue';
import { api } from '@/api';
import type { MaskRule, MaskResult } from '@/types';

const router = useRouter();

const currentStep = ref(0);
const sourceConnection = ref('');
const targetConnection = ref('');
const rules = ref<MaskRule[]>([]);
const executing = ref(false);
const progress = ref(0);
const executeResult = ref<MaskResult | null>(null);

const ruleColumns = [
  { title: '資料表', dataIndex: 'table_name', key: 'table_name' },
  { title: '欄位', dataIndex: 'column_name', key: 'column_name' },
  { title: '遮罩類型', dataIndex: 'mask_type', key: 'mask_type' },
  { title: '啟用', key: 'enabled', width: 80 },
];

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
    sourceConnection.value = savedSource;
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
    message.error('請輸入來源資料庫連線字串');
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
