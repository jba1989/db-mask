<template>
  <a-layout style="min-height: 100vh">
    <a-layout-sider v-model:collapsed="collapsed" collapsible>
      <div class="logo" style="height: 32px; margin: 16px; background: rgba(255, 255, 255, 0.2); border-radius: 4px;"></div>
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
          <span>儀表板</span>
        </a-menu-item>
        <a-menu-item key="/scan-configure">
          <template #icon>
            <ScanOutlined />
          </template>
          <span>掃描與配置</span>
        </a-menu-item>
        <a-menu-item key="/execute">
          <template #icon>
            <PlayCircleOutlined />
          </template>
          <span>執行遮罩</span>
        </a-menu-item>
        <a-menu-item key="/docs">
          <template #icon>
            <ReadOutlined />
          </template>
          <span>使用說明</span>
        </a-menu-item>
      </a-menu>
    </a-layout-sider>
    <a-layout>
      <a-layout-header style="background: #fff; padding: 0 24px; display: flex; align-items: center;">
        <h1 style="margin: 0; font-size: 20px; color: #1890ff;">🔒 DB-Mask 資料庫遮罩系統</h1>
      </a-layout-header>
      <a-layout-content style="margin: 24px 16px; padding: 24px; background: #fff;">
        <router-view />
      </a-layout-content>
      <a-layout-footer style="text-align: center;">
        DB-Mask ©2026 Created with Vue3 + Ant Design
      </a-layout-footer>
    </a-layout>
  </a-layout>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useRouter, useRoute } from 'vue-router';
import { DashboardOutlined, ScanOutlined, PlayCircleOutlined, ReadOutlined } from '@ant-design/icons-vue';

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
