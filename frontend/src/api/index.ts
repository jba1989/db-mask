import client from './client';
import type {
  MaskType,
  MaskTypesResponse,
  ScanResult,
  DetectResult,
  MaskRequest,
  MaskResult
} from '@/types';

export const api = {
  // 健康檢查
  async healthCheck() {
    const response = await client.get('/health');
    return response.data;
  },

  // 取得遮罩類型列表
  async getMaskTypes(): Promise<MaskType[]> {
    const response = await client.get<MaskTypesResponse>('/mask-types');
    return response.data.mask_types;
  },

  // 掃描資料庫
  async scanDatabase(connectionString: string): Promise<ScanResult> {
    const response = await client.post<ScanResult>('/scan', {
      connection_string: connectionString,
    });
    return response.data;
  },

  // 偵測機敏欄位
  async detectSensitive(connectionString: string): Promise<DetectResult> {
    const response = await client.post<DetectResult>('/detect', {
      connection_string: connectionString,
    });
    return response.data;
  },

  // 執行遮罩
  async executeMask(request: MaskRequest): Promise<MaskResult> {
    const response = await client.post<MaskResult>('/mask', request);
    return response.data;
  },
};
