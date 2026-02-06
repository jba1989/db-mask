
<template>
  <div class="docs-page">
    <div class="docs-hero">
      <div class="hero-content">
        <h1 class="hero-title">{{ $t('docs.hero.title') }}</h1>
        <p class="hero-subtitle">{{ $t('docs.hero.subtitle') }}</p>
      </div>
    </div>

    <div class="docs-container">
      <!-- Carousel Section -->
      <section class="docs-section">
        <h2 class="section-title">
          <span class="icon">📖</span> {{ $t('docs.sections.guide') }}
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
          <span class="icon">✨</span> {{ $t('docs.sections.features') }}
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
          <span class="icon">🚀</span> {{ $t('docs.sections.quick_start') }}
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
          <span class="icon">🎭</span> {{ $t('docs.sections.mask_types') }}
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
          <h4>{{ $t('docs.warning.title') }}</h4>
          <p>{{ $t('docs.warning.text') }}</p>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { LeftCircleOutlined, RightCircleOutlined } from '@ant-design/icons-vue';

const { t } = useI18n();

const guideSteps = computed(() => [
  {
    title: t('docs.guide_steps[0].title'),
    description: t('docs.guide_steps[0].description'),
    image: '/guide-1.png'
  },
  {
    title: t('docs.guide_steps[1].title'),
    description: t('docs.guide_steps[1].description'),
    image: '/guide-2.png'
  },
  {
    title: t('docs.guide_steps[2].title'),
    description: t('docs.guide_steps[2].description'),
    image: '/guide-3.png'
  },
  {
    title: t('docs.guide_steps[3].title'),
    description: t('docs.guide_steps[3].description'),
    image: '/guide-4.png'
  },
  {
    title: t('docs.guide_steps[4].title'),
    description: t('docs.guide_steps[4].description'),
    image: '/guide-5.png'
  },
  {
    title: t('docs.guide_steps[5].title'),
    description: t('docs.guide_steps[5].description'),
    image: '/guide-6.png'
  },
]);

const features = computed(() => [
  { icon: '🔒', title: t('docs.features_list[0].title'), description: t('docs.features_list[0].description') },
  { icon: '🎭', title: t('docs.features_list[1].title'), description: t('docs.features_list[1].description') },
  { icon: '🗄️', title: t('docs.features_list[2].title'), description: t('docs.features_list[2].description') },
  { icon: '🛡️', title: t('docs.features_list[3].title'), description: t('docs.features_list[3].description') },
]);

const quickStartSteps = computed(() => [
  { title: t('docs.quick_start_steps[0].title'), description: t('docs.quick_start_steps[0].description') },
  { title: t('docs.quick_start_steps[1].title'), description: t('docs.quick_start_steps[1].description') },
  { title: t('docs.quick_start_steps[2].title'), description: t('docs.quick_start_steps[2].description') },
  { title: t('docs.quick_start_steps[3].title'), description: t('docs.quick_start_steps[3].description') },
]);

const columns = computed(() => [
  { title: t('docs.mask_table.type'), dataIndex: 'desc', key: 'desc', width: '25%' },
  { title: t('docs.mask_table.desc'), dataIndex: 'type', key: 'type', width: '25%'},
  { title: t('docs.mask_table.example'), dataIndex: 'example', key: 'example', width: '50%' },
]);

const maskTypes = computed(() => [
  { type: 'chinese_name', desc: t('docs.mask_types.chinese_name'), example: '王小明、陳美玲' },
  { type: 'english_name', desc: t('docs.mask_types.english_name'), example: 'John Smith' },
  { type: 'tw_phone', desc: t('docs.mask_types.tw_phone'), example: '0912-345-678' },
  { type: 'tw_address', desc: t('docs.mask_types.tw_address'), example: '台北市信義區忠孝東路100號' },
  { type: 'email', desc: t('docs.mask_types.email'), example: 'user123@gmail.com' },
  { type: 'tw_id', desc: t('docs.mask_types.tw_id'), example: 'A123456789' },
  { type: 'credit_card', desc: t('docs.mask_types.credit_card'), example: '4111-1111-1111-1111' },
  { type: 'date', desc: t('docs.mask_types.date'), example: '1985-06-15' },
  { type: 'hash', desc: t('docs.mask_types.hash'), example: 'a1b2c3d4...' },
  { type: 'null', desc: t('docs.mask_types.null'), example: '-' },
]);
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
