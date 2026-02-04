import client from './client';
import type {
  MaskType,
  MaskTypesResponse,
  ScanResult,
  DetectResult,
  MaskRequest,
  MaskResult,
  ScriptPreset,
  PresetRequest,
  PresetListResponse,
  UploadSqliteResponse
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

  // 預設腳本 API
  async getPresets(): Promise<ScriptPreset[]> {
    const response = await client.get<PresetListResponse>('/presets');
    return response.data.presets;
  },

  async getPreset(id: string): Promise<ScriptPreset> {
    const response = await client.get<ScriptPreset>(`/presets/${id}`);
    return response.data;
  },

  async createPreset(preset: PresetRequest): Promise<ScriptPreset> {
    const response = await client.post<ScriptPreset>('/presets', preset);
    return response.data;
  },

  async updatePreset(id: string, preset: PresetRequest): Promise<ScriptPreset> {
    const response = await client.put<ScriptPreset>(`/presets/${id}`, preset);
    return response.data;
  },

  async deletePreset(id: string): Promise<void> {
    await client.delete(`/presets/${id}`);
  },

  // SQLite 檔案處理
  async uploadSqlite(file: File): Promise<UploadSqliteResponse> {
    const formData = new FormData();
    formData.append('file', file);
    // 注意：axios/client 會自動設定 Content-Type: multipart/form-data
    const response = await client.post<UploadSqliteResponse>('/upload/sqlite', formData, {
      headers: {
        'Content-Type': 'multipart/form-data',
      },
      timeout: 300000, // 5分鐘 timeout，因為上傳可能需要時間
    });
    return response.data;
  },

  async deleteSqlite(token: string): Promise<void> {
    await client.delete(`/file/${token}`);
  },

  getDownloadUrl(token: string): string {
    return `${client.defaults.baseURL}/download/${token}`;
  }
};
