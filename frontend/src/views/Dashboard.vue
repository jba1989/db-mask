<template>
  <div>
    <a-card title="🏠 歡迎使用 DB-Mask">
      <a-row :gutter="16">
        <a-col :span="8">
          <a-card hoverable @click="$router.push('/scan-configure')">
            <template #cover>
              <div style="padding: 40px; text-align: center; background: #f0f2f5;">
                <ScanOutlined style="font-size: 48px; color: #1890ff;" />
              </div>
            </template>
            <a-card-meta
              title="掃描與配置"
              description="連接資料庫、掃描結構、偵測機敏欄位並設定遮罩規則"
            />
          </a-card>
        </a-col>
        <a-col :span="8">
          <a-card hoverable @click="$router.push('/execute')">
            <template #cover>
              <div style="padding: 40px; text-align: center; background: #f0f2f5;">
                <PlayCircleOutlined style="font-size: 48px; color: #52c41a;" />
              </div>
            </template>
            <a-card-meta
              title="執行遮罩"
              description="輸入來源/目標資料庫並執行資料遮罩"
            />
          </a-card>
        </a-col>
        <a-col :span="8">
          <a-card hoverable @click="$router.push('/docs')">
            <template #cover>
              <div style="padding: 40px; text-align: center; background: #f0f2f5;">
                <FileTextOutlined style="font-size: 48px; color: #faad14;" />
              </div>
            </template>
            <a-card-meta
              title="文件"
              description="查看使用說明和 API 文件"
            />
          </a-card>
        </a-col>
      </a-row>

      <a-divider />

      <a-space direction="vertical" style="width: 100%;">
        <a-alert
          message="系統狀態"
          description="API 服務運行正常，資料庫連線就緒"
          type="success"
          show-icon
        />
        <a-statistic-countdown
          title="下次自動備份"
          :value="Date.now() + 1000 * 60 * 60 * 24"
          format="D 天 H 時 m 分 s 秒"
        />
      </a-space>
    </a-card>
  </div>
</template>

<script setup lang="ts">
import { ScanOutlined, PlayCircleOutlined, FileTextOutlined } from '@ant-design/icons-vue';
</script>
