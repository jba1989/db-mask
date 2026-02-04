<template>
  <div class="landing-container">
    <div class="hero-section">
      <h1 class="title">DB-Mask 資料庫遮罩系統</h1>
      <p class="subtitle">保護敏感資料，確保開發測試安全</p>
      <div class="features-grid">
        <a-card class="feature-card" :bordered="false">
          <template #cover>
            <div class="icon-wrapper">
              <ScanOutlined />
            </div>
          </template>
          <a-card-meta title="自動掃描" description="智能識別資料庫中的敏感個資欄位" />
        </a-card>
        <a-card class="feature-card" :bordered="false">
          <template #cover>
            <div class="icon-wrapper">
              <SafetyCertificateOutlined />
            </div>
          </template>
          <a-card-meta title="多種遮罩規則" description="提供姓名、電話、地址等符合台灣本地化的遮罩規則" />
        </a-card>
        <a-card class="feature-card" :bordered="false">
          <template #cover>
            <div class="icon-wrapper">
              <DatabaseOutlined />
            </div>
          </template>
          <a-card-meta title="多資料庫支援" description="支援 PostgreSQL, MySQL, SQLite 等主流資料庫" />
        </a-card>
      </div>
      <div class="cta-section">
        <a-space size="middle">
          <a-button type="primary" size="large" @click="$router.push('/scan-configure')">
            立即開始使用
          </a-button>
          <a-button size="large" @click="$router.push('/docs')">
            📖 查看使用說明
          </a-button>
        </a-space>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ScanOutlined, SafetyCertificateOutlined, DatabaseOutlined } from '@ant-design/icons-vue';
</script>

<style scoped>
.landing-container {
  padding: 40px;
  background: white;
  min-height: 80vh;
  display: flex;
  justify-content: center;
  align-items: center;
}

.hero-section {
  text-align: center;
  max-width: 1200px;
}

.title {
  font-size: 3rem;
  font-weight: bold;
  color: #1890ff;
  margin-bottom: 1rem;
}

.subtitle {
  font-size: 1.5rem;
  color: #666;
  margin-bottom: 3rem;
}

.features-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 2rem;
  margin-bottom: 4rem;
}

.feature-card {
  text-align: center;
  transition: transform 0.3s;
}

.feature-card:hover {
  transform: translateY(-10px);
}

.icon-wrapper {
  font-size: 4rem;
  color: #1890ff;
  margin-bottom: 16px;
  padding: 20px;
}

.cta-section {
  margin-top: 2rem;
}
</style>
