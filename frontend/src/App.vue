<template>
  <a-layout style="min-height: 100vh">
    <a-layout-sider v-model:collapsed="collapsed" collapsible>
      <div class="logo-container" style="height: 64px; padding: 10px; display: flex; justify-content: center; align-items: center;">
        <img src="/logo.png" alt="DB-Mask Logo" style="max-height: 100%; max-width: 100%; object-fit: contain;" />
      </div>
      <a-menu
        v-model:selectedKeys="selectedKeys"
        theme="dark"
        mode="inline"
        @click="handleMenuClick"
      >
        <a-menu-item key="/">
          <template #icon>
            <DashboardOutlined />
          </template>
          <span>{{ $t('app.dashboard') }}</span>
        </a-menu-item>
        <a-menu-item key="/scan-configure">
          <template #icon>
            <ScanOutlined />
          </template>
          <span>{{ $t('app.scan_configure') }}</span>
        </a-menu-item>

        <a-menu-item key="/docs">
          <template #icon>
            <ReadOutlined />
          </template>
          <span>{{ $t('app.docs') }}</span>
        </a-menu-item>
      </a-menu>
    </a-layout-sider>
    <a-layout>
      <a-layout-header style="background: #fff; padding: 0 24px; display: flex; align-items: center; justify-content: space-between;">
        <h1 style="margin: 0; font-size: 20px; color: #1890ff;">🔒 {{ $t('app.title') }}</h1>
        <LanguageSwitcher />
      </a-layout-header>
      <a-layout-content style="margin: 24px 16px; padding: 24px; background: #fff;">
        <router-view />
      </a-layout-content>
      <a-layout-footer style="text-align: center;">
        {{ $t('app.footer') }}
      </a-layout-footer>
    </a-layout>
  </a-layout>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useRouter, useRoute } from 'vue-router';
import { DashboardOutlined, ScanOutlined, ReadOutlined } from '@ant-design/icons-vue';
import LanguageSwitcher from './components/LanguageSwitcher.vue';

const router = useRouter();
const route = useRoute();

const collapsed = ref(false);
const selectedKeys = ref([route.path]);

const handleMenuClick = ({ key }: { key: string }) => {
  router.push(key);
  selectedKeys.value = [key];
};
</script>

<style scoped>
.logo {
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
}
</style>
