use serde::{Deserialize, Serialize};
use crate::masker::MaskType;

/// 欄位偵測結果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionResult {
    pub table_name: String,
    pub column_name: String,
    pub data_type: String,
    pub suggested_mask: Option<MaskType>,
    pub confidence: f32, // 0.0 - 1.0
}

/// 欄位偵測器
pub struct FieldDetector {
    patterns: Vec<Pattern>,
}

#[derive(Debug)]
struct Pattern {
    keywords: Vec<&'static str>,
    mask_type: MaskType,
    confidence: f32,
}

impl FieldDetector {
    pub fn new() -> Self {
        Self {
            patterns: vec![
                // 姓名
                Pattern {
                    keywords: vec!["name", "customer_name", "user_name", "姓名", "客戶名稱", "使用者名稱"],
                    mask_type: MaskType::ChineseName,
                    confidence: 0.9,
                },
                // 手機
                Pattern {
                    keywords: vec!["phone", "mobile", "tel", "電話", "手機", "cellphone"],
                    mask_type: MaskType::TwPhone,
                    confidence: 0.95,
                },
                // Email
                Pattern {
                    keywords: vec!["email", "mail", "電子郵件", "e_mail"],
                    mask_type: MaskType::Email,
                    confidence: 0.95,
                },
                // 地址
                Pattern {
                    keywords: vec!["address", "addr", "地址", "location"],
                    mask_type: MaskType::TwAddress,
                    confidence: 0.9,
                },
                // 身分證
                Pattern {
                    keywords: vec!["id_card", "ssn", "身分證", "識別證", "national_id"],
                    mask_type: MaskType::TwId,
                    confidence: 0.95,
                },
                // 信用卡
                Pattern {
                    keywords: vec!["credit_card", "card_number", "信用卡", "卡號"],
                    mask_type: MaskType::CreditCard,
                    confidence: 0.95,
                },
                // 生日
                Pattern {
                    keywords: vec!["birthday", "birth_date", "生日", "出生日期", "dob"],
                    mask_type: MaskType::Date { start_year: 1950, end_year: 2005 },
                    confidence: 0.85,
                },
            ],
        }
    }

    /// 偵測欄位是否為機敏資料
    pub fn detect(&self, table_name: &str, column_name: &str, data_type: &str) -> DetectionResult {
        let column_lower = column_name.to_lowercase();

        // 尋找匹配的規則
        for pattern in &self.patterns {
            for keyword in &pattern.keywords {
                if column_lower.contains(&keyword.to_lowercase()) {
                    return DetectionResult {
                        table_name: table_name.to_string(),
                        column_name: column_name.to_string(),
                        data_type: data_type.to_string(),
                        suggested_mask: Some(pattern.mask_type.clone()),
                        confidence: pattern.confidence,
                    };
                }
            }
        }

        // 未偵測到機敏資料
        DetectionResult {
            table_name: table_name.to_string(),
            column_name: column_name.to_string(),
            data_type: data_type.to_string(),
            suggested_mask: None,
            confidence: 0.0,
        }
    }

    /// 批次偵測多個欄位
    pub fn detect_batch(&self, columns: Vec<(String, String, String)>) -> Vec<DetectionResult> {
        columns
            .into_iter()
            .map(|(table, column, data_type)| self.detect(&table, &column, &data_type))
            .collect()
    }
}

impl Default for FieldDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_phone() {
        let detector = FieldDetector::new();
        let result = detector.detect("users", "phone", "varchar");

        assert!(result.suggested_mask.is_some());
        assert!(result.confidence > 0.8);
        println!("偵測結果: {:?}", result);
    }

    #[test]
    fn test_detect_email() {
        let detector = FieldDetector::new();
        let result = detector.detect("customers", "email", "varchar");

        assert!(result.suggested_mask.is_some());
        assert!(result.confidence > 0.8);
    }

    #[test]
    fn test_detect_normal_field() {
        let detector = FieldDetector::new();
        let result = detector.detect("products", "price", "decimal");

        assert!(result.suggested_mask.is_none());
        assert_eq!(result.confidence, 0.0);
    }

    #[test]
    fn test_batch_detect() {
        let detector = FieldDetector::new();
        let columns = vec![
            ("users".to_string(), "name".to_string(), "varchar".to_string()),
            ("users".to_string(), "email".to_string(), "varchar".to_string()),
            ("users".to_string(), "age".to_string(), "int".to_string()),
        ];

        let results = detector.detect_batch(columns);
        assert_eq!(results.len(), 3);

        // name 和 email 應該被偵測到
        assert!(results[0].suggested_mask.is_some());
        assert!(results[1].suggested_mask.is_some());
        assert!(results[2].suggested_mask.is_none());
    }
}
