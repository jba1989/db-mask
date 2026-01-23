// 修改：匹配後端 MaskTypeInfo
export interface MaskType {
  type: string;        // 後端 rename 為 "type"
  description: string;
  example: string;
}

export interface MaskTypesResponse {
  mask_types: MaskType[];
}

export interface Column {
  name: string;
  data_type: string;
}

export interface Table {
  name: string;
  columns: Column[];
}

export interface ScanResult {
  tables: Table[];
}

// 修改：匹配後端 SensitiveField
export interface SensitiveField {
  table: string;      // 後端欄位名為 table
  column: string;     // 後端欄位名為 column
  suggested_mask_type: string;
  confidence: number;
}

export interface DetectResult {
  sensitive_fields: SensitiveField[];
}

export interface MaskRule {
  table_name: string;
  column_name: string;
  mask_type: string;
  enabled: boolean;
}

export interface MaskRequest {
  source: string;
  target?: string;
  in_place?: boolean;
  rules: MaskRule[];
}

export interface MaskResult {
  success: boolean;
  rows_processed?: number;  // 修正：匹配後端欄位名稱
  message?: string;
}

// 前端擴展：用於表格顯示的欄位資料
export interface ColumnWithMask {
  table: string;
  column: string;
  dataType: string;
  isSelected: boolean;        // checkbox 狀態
  maskType: string | null;    // 選擇的遮罩類型
  isAutoDetected: boolean;    // 是否由自動偵測建議
}

// 預設腳本
export interface ScriptPreset {
  id: string;
  system_name: string;
  scenario_name: string;
  source_connection: string;
  target_connection?: string;
  in_place: boolean;
  rules: MaskRule[];
  created_at: string;
  updated_at: string;
}

export interface PresetRequest {
  id?: string;
  system_name: string;
  scenario_name: string;
  source_connection: string;
  target_connection?: string;
  in_place: boolean;
  rules: MaskRule[];
}

export interface PresetListResponse {
  presets: ScriptPreset[];
}
