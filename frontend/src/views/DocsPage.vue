<template>
  <div class="docs-container">
    <a-typography>
      <a-typography-title>📚 使用說明文件</a-typography-title>

      <a-card style="margin-bottom: 24px">
        <template #title>
          <span style="font-size: 18px">📖 操作流程圖解</span>
        </template>
        <a-carousel arrows dots-class="slick-dots slick-thumb">
          <template #prevArrow>
            <div class="custom-slick-arrow" style="left: 10px; z-index: 1">
              <left-circle-outlined />
            </div>
          </template>
          <template #nextArrow>
            <div class="custom-slick-arrow" style="right: 10px">
              <right-circle-outlined />
            </div>
          </template>

          <div v-for="(step, index) in guideSteps" :key="index">
            <div style="text-align: center; padding: 10px;">
              <h3 style="margin-bottom: 15px;">{{ step.title }}</h3>
              <img :src="step.image" :alt="step.title" style="max-width: 100%; max-height: 500px; border: 1px solid #eee; border-radius: 8px; box-shadow: 0 4px 12px rgba(0,0,0,0.1);" />
              <p style="margin-top: 15px; color: #666; font-size: 16px;">{{ step.description }}</p>
            </div>
          </div>
        </a-carousel>
      </a-card>

      <a-card title="✨ 系統特色" style="margin-bottom: 24px">
        <a-list :grid="{ gutter: 16, column: 2 }" :data-source="features">
          <template #renderItem="{ item }">
            <a-list-item>
              <a-card :body-style="{ padding: '16px' }">
                <template #title>
                  <span style="font-size: 16px">{{ item.icon }} {{ item.title }}</span>
                </template>
                {{ item.description }}
              </a-card>
            </a-list-item>
          </template>
        </a-list>
      </a-card>

      <a-card title="🚀 快速開始" style="margin-bottom: 24px">
        <a-steps direction="vertical" :current="-1">
          <a-step title="Step 1: 掃描資料庫" description="前往「掃描與配置」頁面，輸入來源資料庫的連線字串（例如 PostgreSQL），點擊「掃描資料庫」。" />
          <a-step title="Step 2: 偵測機敏欄位" description="掃描完成後，點擊「自動偵測機敏欄位」。系統會根據欄位名稱自動建議合適的遮罩類型。" />
          <a-step title="Step 3: 調整配置" description="檢視自動偵測的結果，您可以手動勾選或取消欄位，並更改遮罩類型。也可以將當前配置儲存為「腳本」供日後重複使用。" />
          <a-step title="Step 4: 執行遮罩" description="確認無誤後，點擊「前往執行遮罩」，選擇目標資料庫（或就地覆寫），開始執行遮罩作業。" />
        </a-steps>
      </a-card>

      <a-card title="🎭 支援的遮罩類型" style="margin-bottom: 24px">
        <a-table
          :columns="columns"
          :data-source="maskTypes"
          :pagination="false"
          bordered
          size="middle"
        />
      </a-card>

      <a-alert
        message="注意事項"
        description="執行遮罩前請務必備份原始資料！特別是使用「就地覆寫」模式時，資料將無法復原。"
        type="warning"
        show-icon
      />
    </a-typography>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { LeftCircleOutlined, RightCircleOutlined } from '@ant-design/icons-vue';

const guideSteps = [
  {
    title: 'Step 1: 輸入連線資訊',
    description: '輸入資料庫連線字串 (Connection String)，並點擊「掃描資料庫」。',
    image: '/guide-1.png'
  },
  {
    title: 'Step 2: 掃描結果',
    description: '系統會列出所有資料表與欄位。',
    image: '/guide-2.png'
  },
  {
    title: 'Step 3: 自動偵測',
    description: '點擊「自動偵測機敏欄位」，系統將自動標記建議遮罩的欄位 (如姓名)。',
    image: '/guide-3.png'
  },
  {
    title: 'Step 4: 準備執行',
    description: '確認配置無誤後，點擊「前往執行遮罩」進入執行頁面。',
    image: '/guide-4.png'
  },
];

const features = [
  { icon: '🔒', title: '自動偵測機敏欄位', description: '基於欄位名稱智能識別需要遮罩的資料' },
  { icon: '🎭', title: '真實感假資料', description: '產生符合台灣本地化的假資料（姓名、電話、地址等）' },
  { icon: '🗄️', title: '多資料庫支援', description: '支援 PostgreSQL、MySQL、MariaDB、SQLite' },
  { icon: '🛡️', title: '安全模式', description: '就地覆寫前需要確認，避免誤操作' },
];

const columns = [
  { title: '遮罩類型', dataIndex: 'type', key: 'type', width: 150 },
  { title: '說明', dataIndex: 'desc', key: 'desc' },
  { title: '範例輸出', dataIndex: 'example', key: 'example' },
];

const maskTypes = [
  { type: 'chinese_name', desc: '中文姓名', example: '王小明、陳美玲' },
  { type: 'english_name', desc: '英文姓名', example: 'John Smith' },
  { type: 'tw_phone', desc: '台灣手機號碼', example: '0912-345-678' },
  { type: 'tw_address', desc: '台灣地址', example: '台北市信義區忠孝東路100號' },
  { type: 'email', desc: '電子郵件', example: 'user123@gmail.com' },
  { type: 'tw_id', desc: '台灣身分證字號', example: 'A123456789' },
  { type: 'credit_card', desc: '信用卡號（含 Luhn 驗證）', example: '4111-1111-1111-1111' },
  { type: 'date', desc: '日期範圍', example: '1985-06-15' },
  { type: 'hash', desc: 'SHA256 雜湊', example: 'a1b2c3d4...' },
  { type: 'null', desc: '清空為 NULL', example: '-' },
];
</script>

<style scoped>
.docs-container {
  max-width: 900px;
  margin: 0 auto;
}

.custom-slick-arrow {
  width: 25px;
  height: 25px;
  font-size: 25px;
  color: #1890ff;
  background-color: rgba(255, 255, 255, 0.8);
  border-radius: 50%;
  opacity: 0.5;
  transition: all 0.3s;
}
.custom-slick-arrow:before {
  display: none;
}
.custom-slick-arrow:hover {
  opacity: 1;
  color: #1890ff;
  transform: scale(1.1);
}
</style>
