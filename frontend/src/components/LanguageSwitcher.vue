<template>
  <a-dropdown>
    <a class="ant-dropdown-link" @click.prevent>
      <GlobalOutlined style="font-size: 20px; color: #1890ff; cursor: pointer; margin-right: 16px;" />
    </a>
    <template #overlay>
      <a-menu @click="handleMenuClick">
        <a-menu-item key="zh-TW">繁體中文</a-menu-item>
        <a-menu-item key="en-US">English</a-menu-item>
        <a-menu-item key="ja-JP">日本語</a-menu-item>
      </a-menu>
    </template>
  </a-dropdown>
</template>

<script setup lang="ts">
import { GlobalOutlined } from '@ant-design/icons-vue';
import { useI18n } from 'vue-i18n';
import type { MenuProps } from 'ant-design-vue';

const { locale } = useI18n();

const handleMenuClick: MenuProps['onClick'] = e => {
  locale.value = e.key as string;
};
</script>
