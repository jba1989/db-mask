<template>
  <div class="docs-page">
    <div class="docs-hero">
      <div class="hero-content">
        <h1 class="hero-title">使用說明文件</h1>
        <p class="hero-subtitle">快速上手指南與詳細功能介紹</p>
      </div>
    </div>

    <div class="docs-container">
      <!-- Carousel Section -->
      <section class="docs-section">
        <h2 class="section-title">
          <span class="icon">📖</span> 操作流程圖解
        </h2>
        <div class="carousel-wrapper">
          <a-carousel arrows dots-class="slick-dots slick-thumb">
            <template #prevArrow>
              <div class="custom-slick-arrow arrow-prev">
                <left-circle-outlined />
              </div>
            </template>
            <template #nextArrow>
              <div class="custom-slick-arrow arrow-next">
                <right-circle-outlined />
              </div>
            </template>

            <div v-for="(step, index) in guideSteps" :key="index">
              <div class="carousel-slide">
                <div class="slide-content">
                  <h3 class="slide-title">{{ step.title }}</h3>
                  <div class="image-container">
                    <img :src="step.image" :alt="step.title" />
                  </div>
                  <p class="slide-description">{{ step.description }}</p>
                </div>
              </div>
            </div>
          </a-carousel>
        </div>
      </section>

      <!-- Features Section (Bento Grid) -->
      <section class="docs-section">
        <h2 class="section-title">
          <span class="icon">✨</span> 系統特色
        </h2>
        <div class="features-grid">
          <div v-for="(item, index) in features" :key="index" class="feature-card">
            <div class="feature-icon">{{ item.icon }}</div>
            <h3 class="feature-title">{{ item.title }}</h3>
            <p class="feature-desc">{{ item.description }}</p>
          </div>
        </div>
      </section>

      <!-- Quick Start Section -->
      <section class="docs-section">
        <h2 class="section-title">
          <span class="icon">🚀</span> 快速開始
        </h2>
        <div class="steps-container">
          <div class="step-item" v-for="(step, index) in quickStartSteps" :key="index">
            <div class="step-number">{{ index + 1 }}</div>
            <div class="step-content">
              <h3 class="step-title">{{ step.title }}</h3>
              <p class="step-desc">{{ step.description }}</p>
            </div>
          </div>
        </div>
      </section>

      <!-- Mask Types Section -->
      <section class="docs-section">
        <h2 class="section-title">
          <span class="icon">🎭</span> 支援的遮罩類型
        </h2>
        <div class="table-container">
          <a-table
            :columns="columns"
            :data-source="maskTypes"
            :pagination="false"
            :bordered="false"
            class="custom-table"
            rowKey="type"
          />
        </div>
      </section>

      <div class="warning-alert">
        <div class="alert-icon">⚠️</div>
        <div class="alert-content">
          <h4>注意事項</h4>
          <p>執行遮罩前請務必備份原始資料！覆寫後資料將無法復原。</p>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { LeftCircleOutlined, RightCircleOutlined } from '@ant-design/icons-vue';

const guideSteps = [
  {
    title: 'Step 1: 輸入連線資訊',
    description: '輸入資料庫連線字串 (Host, Port, User, Password, Database Name)，並點擊「掃描資料庫」。',
    image: '/guide-1.png'
  },
  {
    title: 'Step 2: 掃描結果',
    description: '系統會列出所有資料表與欄位，讓您檢視資料結構。',
    image: '/guide-2.png'
  },
  {
    title: 'Step 3: 自動偵測',
    description: '點擊「自動偵測機敏欄位」，系統將自動標記建議遮罩的欄位 (如姓名、電話、地址)。',
    image: '/guide-3.png'
  },
  {
    title: 'Step 4: 準備執行',
    description: '確認配置無誤後，您可以將設定儲存為腳本，或點擊「前往執行遮罩」進入執行頁面。',
    image: '/guide-4.png'
  },
  {
    title: 'Step 5: 確認與執行',
    description: '系統會再次顯示目標資料庫 Host 與即將套用的遮罩規則，請務必再次確認以免誤改正式環境。',
    image: '/guide-5.png'
  },
  {
    title: 'Step 6: 執行結果',
    description: '執行完成後，系統會顯示每個資料表的處理狀態與筆數。',
    image: '/guide-6.png'
  },
];

const features = [
  { icon: '🔒', title: '自動偵測機敏欄位', description: '基於欄位名稱智能識別需要遮罩的資料，省去人工逐一檢查的時間。' },
  { icon: '🎭', title: '真實感假資料', description: '產生符合台灣本地化的假資料（姓名、電話、地址等），保持資料可用性。' },
  { icon: '🗄️', title: '多資料庫支援', description: '完整支援 PostgreSQL、MySQL、MariaDB、SQLite 等主流資料庫系統。' },
  { icon: '🛡️', title: '安全模式', description: '提供多重確認機制與安全模式，就地覆寫前需要確認，避免誤操作。' },
];

const quickStartSteps = [
  { title: '掃描資料庫', description: '前往「掃描與配置」頁面，輸入來源資料庫的連線字串，點擊「掃描資料庫」。' },
  { title: '偵測機敏欄位', description: '掃描完成後，點擊「自動偵測機敏欄位」。系統會根據欄位名稱自動建議合適的遮罩類型。' },
  { title: '調整配置', description: '檢視自動偵測的結果，您可以手動勾選或取消欄位，並更改遮罩類型。也可以將當前配置儲存為「腳本」供日後重複使用。' },
  { title: '執行遮罩', description: '確認無誤後，點擊「前往執行遮罩」，系統將直接複寫來源資料庫進行遮罩作業。' },
];

const columns = [
  { title: '遮罩類型', dataIndex: 'desc', key: 'desc', width: '25%' },
  { title: '說明', dataIndex: 'type', key: 'type', width: '25%'}, // Swapped for better visual hierarchy? No, let's keep type as technical name maybe? Let's use desc as primary.
  { title: '範例輸出', dataIndex: 'example', key: 'example', width: '50%' },
];

const maskTypes = [
  { type: 'chinese_name', desc: '中文姓名', example: '王小明、陳美玲' },
  { type: 'english_name', desc: '英文姓名', example: 'John Smith' },
  { type: 'tw_phone', desc: '台灣手機號碼', example: '0912-345-678' },
  { type: 'tw_address', desc: '台灣地址', example: '台北市信義區忠孝東路100號' },
  { type: 'email', desc: '電子郵件', example: 'user123@gmail.com' },
  { type: 'tw_id', desc: '台灣身分證字號', example: 'A123456789' },
  { type: 'credit_card', desc: '信用卡號', example: '4111-1111-1111-1111' },
  { type: 'date', desc: '日期範圍', example: '1985-06-15' },
  { type: 'hash', desc: 'SHA256 雜湊', example: 'a1b2c3d4...' },
  { type: 'null', desc: '清空為 NULL', example: '-' },
];
</script>

<style scoped>
/* Page Layout */
.docs-page {
  background-color: var(--brand-light);
  min-height: 100vh;
}

.docs-hero {
  background-color: #fff;
  color: var(--brand-dark);
  padding: 60px 24px;
  text-align: center;
  margin-bottom: 40px;
  border-bottom: 1px solid var(--brand-light-gray);
}

.hero-title {
  color: var(--brand-blue);
  font-size: 3rem;
  font-weight: 700;
  margin-bottom: 16px;
  letter-spacing: -0.5px;
}

.hero-subtitle {
  color: var(--brand-mid-gray);
  font-size: 1.25rem;
  font-family: var(--font-body);
}

.docs-container {
  max-width: 1000px;
  margin: 0 auto;
  padding: 0 24px 60px;
}

.docs-section {
  margin-bottom: 60px;
}

.section-title {
  font-size: 2rem;
  margin-bottom: 32px;
  color: var(--brand-dark);
  font-weight: 600;
  display: flex;
  align-items: center;
  gap: 12px;
}

.section-title .icon {
  font-size: 1.8rem;
}

/* Carousel */
.carousel-wrapper {
  background: #fff;
  border-radius: 16px;
  box-shadow: 0 10px 30px rgba(0,0,0,0.05);
  overflow: hidden;
  padding: 20px;
}

.carousel-slide {
  padding: 20px;
}

.slide-content {
  text-align: center;
}

.slide-title {
  font-size: 1.5rem;
  font-weight: 600;
  margin-bottom: 24px;
  color: var(--brand-dark);
}

.image-container {
  margin-bottom: 24px;
  border-radius: 8px;
  overflow: hidden;
  box-shadow: 0 4px 20px rgba(0,0,0,0.08);
  border: 1px solid var(--brand-light-gray);
}

.image-container img {
  width: 100%;
  height: auto;
  display: block;
}

.slide-description {
  font-size: 1.1rem;
  color: #666;
  max-width: 80%;
  margin: 0 auto;
}

.custom-slick-arrow {
  width: 40px;
  height: 40px;
  font-size: 40px;
  color: var(--brand-blue);
  background-color: rgba(255, 255, 255, 0.9);
  border-radius: 50%;
  opacity: 0.7;
  transition: all 0.3s;
  z-index: 10;
  display: flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 2px 8px rgba(0,0,0,0.1);
}

.arrow-prev { left: 20px; }
.arrow-next { right: 20px; }

.custom-slick-arrow:hover {
  opacity: 1;
  color: var(--brand-orange);
  transform: scale(1.1);
}

.custom-slick-arrow::before,
.custom-slick-arrow::after {
  content: none !important;
  display: none !important;
}

/* Features Grid */
.features-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 24px;
}

.feature-card {
  background: #fff;
  padding: 32px;
  border-radius: 12px;
  border: 1px solid var(--brand-light-gray);
  transition: transform 0.3s ease, box-shadow 0.3s ease;
}

.feature-card:hover {
  transform: translateY(-5px);
  box-shadow: 0 10px 25px rgba(0,0,0,0.05);
  border-color: var(--brand-blue);
}

.feature-icon {
  font-size: 2.5rem;
  margin-bottom: 16px;
}

.feature-title {
  font-size: 1.25rem;
  font-weight: 600;
  margin-bottom: 12px;
  color: var(--brand-dark);
}

.feature-desc {
  color: #555;
  font-size: 1rem;
  line-height: 1.6;
}

/* Quick Start Steps */
.steps-container {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.step-item {
  display: flex;
  align-items: flex-start;
  gap: 20px;
  background: #fff;
  padding: 24px;
  border-radius: 12px;
  border-left: 4px solid var(--brand-green);
  box-shadow: 0 4px 12px rgba(0,0,0,0.03);
}

.step-number {
  background-color: var(--brand-dark);
  color: #fff;
  width: 32px;
  height: 32px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 700;
  flex-shrink: 0;
}

.step-content {
  flex-grow: 1;
}

.step-title {
  font-size: 1.15rem;
  font-weight: 600;
  margin-bottom: 8px;
  color: var(--brand-dark);
}

.step-desc {
  color: #555;
  margin: 0;
}

/* Table */
.table-container {
  background: #fff;
  border-radius: 12px;
  overflow: hidden;
  box-shadow: 0 4px 12px rgba(0,0,0,0.03);
}

:deep(.custom-table .ant-table-thead > tr > th) {
  background: var(--brand-dark);
  color: var(--brand-light);
  font-family: var(--font-heading);
  font-weight: 600;
}

:deep(.custom-table .ant-table-tbody > tr > td) {
  font-family: var(--font-body);
}

/* Warning Alert */
.warning-alert {
  background-color: #fff4e5;
  border: 1px solid #ffeacc;
  padding: 24px;
  border-radius: 12px;
  display: flex;
  gap: 16px;
  align-items: flex-start;
  color: #663c00;
}

.alert-icon {
  font-size: 24px;
}

.warning-alert h4 {
  margin: 0 0 8px;
  font-size: 1.1rem;
  color: #d97757;
}

.warning-alert p {
  margin: 0;
  font-size: 1rem;
}
</style>
