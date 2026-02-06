export interface MaskType {
  type: string;
  description: string;
}

export interface MaskTypesResponse {
  mask_types: MaskType[];
}

export interface Column {
  name: string;
  data_type: string;
  is_nullable: string;
}

export interface Table {
  name: string;
  columns: Column[];
}

export interface ScanResult {
  tables: Table[];
}

export interface SensitiveField {
  table: string;
  column: string;
  confidence: number;
  reason: string;
  suggested_mask_type: string;
}

export interface DetectResult {
  sensitive_fields: SensitiveField[];
}

export interface MaskRule {
  table_name: string;
  column_name: string;
  mask_type: string;
  // params?: Record<string, any>; // 可選參數
  enabled?: boolean;
}

export interface MaskRequest {
  source: String;
  target?: String;
  in_place?: boolean;
  rules: MaskRule[];
}

export interface MaskResult {
  success?: boolean;
  message?: string;
  total_rows_processed: number;
  execution_time_ms: number;
  masked_tables_count: number;
}

export interface ColumnWithMask {
  table: string;
  column: string;
  dataType: string;
  isSelected: boolean;
  maskType: string | null;
  isAutoDetected: boolean;
}

export interface ScriptPreset {
  id: string;
  system_name: string;
  scenario_name: string;
  source_connection: string;
  in_place: boolean;
  rules: MaskRule[];
  created_at: string;
  updated_at: string;
}

export interface PresetRequest {
  system_name: string;
  scenario_name: string;
  source_connection: string;
  in_place: boolean;
  rules: MaskRule[];
}

export interface PresetListResponse {
  presets: ScriptPreset[];
}

export interface UploadSqliteResponse {
  token: string;
  path: string;
}
