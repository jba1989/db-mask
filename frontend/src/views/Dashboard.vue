<template>
  <div class="landing-container">
    <div class="hero-section">
      <h1 class="title">{{ $t('dashboard.hero.title') }}</h1>
      <p class="subtitle">{{ $t('dashboard.hero.subtitle') }}</p>
      <div class="features-grid">
        <a-card class="feature-card" :bordered="false">
          <template #cover>
            <div class="icon-wrapper">
              <ScanOutlined />
            </div>
          </template>
          <a-card-meta :title="$t('dashboard.features.scan.title')" :description="$t('dashboard.features.scan.desc')" />
        </a-card>
        <a-card class="feature-card" :bordered="false">
          <template #cover>
            <div class="icon-wrapper">
              <SafetyCertificateOutlined />
            </div>
          </template>
          <a-card-meta :title="$t('dashboard.features.rules.title')" :description="$t('dashboard.features.rules.desc')" />
        </a-card>
        <a-card class="feature-card" :bordered="false">
          <template #cover>
            <div class="icon-wrapper">
              <DatabaseOutlined />
            </div>
          </template>
          <a-card-meta :title="$t('dashboard.features.db_support.title')" :description="$t('dashboard.features.db_support.desc')" />
        </a-card>
      </div>
      <div class="cta-section">
        <a-space size="middle">
          <a-button type="primary" size="large" @click="$router.push('/scan-configure')">
            {{ $t('dashboard.cta.start') }}
          </a-button>
          <a-button size="large" @click="$router.push('/docs')">
            📖 {{ $t('dashboard.cta.docs') }}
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
