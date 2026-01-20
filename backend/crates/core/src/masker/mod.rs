pub mod generators;

use serde::{Deserialize, Serialize};
use generators::*;

/// 遮罩規則類型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskType {
    ChineseName,
    EnglishName,
    TwPhone,
    TwAddress,
    Email,
    TwId,
    CreditCard,
    Date { start_year: i32, end_year: i32 },
    Null,
    Hash,
}

/// 遮罩器
pub struct Masker;

impl Masker {
    /// 根據遮罩類型產生假資料
    pub fn mask_value(value: &str, mask_type: &MaskType) -> String {
        match mask_type {
            MaskType::ChineseName => ChineseNameGenerator::generate(),
            MaskType::EnglishName => EnglishNameGenerator::generate(),
            MaskType::TwPhone => TwPhoneGenerator::generate(),
            MaskType::TwAddress => TwAddressGenerator::generate(),
            MaskType::Email => EmailGenerator::generate(),
            MaskType::TwId => TwIdGenerator::generate(),
            MaskType::CreditCard => CreditCardGenerator::generate(),
            MaskType::Date { start_year, end_year } => {
                DateGenerator::generate(*start_year, *end_year)
            }
            MaskType::Null => String::new(),
            MaskType::Hash => {
                use std::collections::hash_map::DefaultHasher;
                use std::hash::{Hash, Hasher};
                let mut hasher = DefaultHasher::new();
                value.hash(&mut hasher);
                format!("{:x}", hasher.finish())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_masker() {
        let original = "王小明";
        let masked = Masker::mask_value(original, &MaskType::ChineseName);
        assert_ne!(original, masked);
        println!("原始: {} -> 遮罩: {}", original, masked);
    }

    #[test]
    fn test_hash() {
        let value = "sensitive_data";
        let hashed = Masker::mask_value(value, &MaskType::Hash);
        assert_ne!(value, hashed);
        println!("原始: {} -> Hash: {}", value, hashed);
    }
}
