pub mod generators;

use serde::Deserialize;

use generators::*;

#[derive(Debug, Clone)]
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

/// 遮罩規則類型
// 手動實作 Serialize 以確保輸出的是簡單字串，如 "date"
impl serde::Serialize for MaskType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let s = match self {
            MaskType::ChineseName => "chinese_name",
            MaskType::EnglishName => "english_name",
            MaskType::TwPhone => "tw_phone",
            MaskType::TwAddress => "tw_address",
            MaskType::Email => "email",
            MaskType::TwId => "tw_id",
            MaskType::CreditCard => "credit_card",
            MaskType::Date { .. } => "date",
            MaskType::Null => "null",
            MaskType::Hash => "hash",
        };
        serializer.serialize_str(s)
    }
}

// 手動實作 Deserialize 以支援從簡單字串（如 "date"）載入預設值
impl<'de> serde::Deserialize<'de> for MaskType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct MaskTypeVisitor;

        impl<'de> serde::de::Visitor<'de> for MaskTypeVisitor {
            type Value = MaskType;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a masking type string or object")
            }

            // 處理字串形式，如 "chinese_name", "date"
            fn visit_str<E>(self, value: &str) -> Result<MaskType, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "chinese_name" => Ok(MaskType::ChineseName),
                    "english_name" => Ok(MaskType::EnglishName),
                    "tw_phone" => Ok(MaskType::TwPhone),
                    "tw_address" => Ok(MaskType::TwAddress),
                    "email" => Ok(MaskType::Email),
                    "tw_id" => Ok(MaskType::TwId),
                    "credit_card" => Ok(MaskType::CreditCard),
                    "date" => Ok(MaskType::Date {
                        start_year: 1950,
                        end_year: 2005,
                    }),
                    "null" => Ok(MaskType::Null),
                    "hash" => Ok(MaskType::Hash),
                    _ => Err(serde::de::Error::unknown_variant(value, VARIANTS)),
                }
            }

            // 處理物件形式
            fn visit_map<A>(self, map: A) -> Result<MaskType, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                #[derive(serde::Deserialize)]
                #[serde(rename_all = "snake_case")]
                enum RawMaskType {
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

                let raw = RawMaskType::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
                match raw {
                    RawMaskType::ChineseName => Ok(MaskType::ChineseName),
                    RawMaskType::EnglishName => Ok(MaskType::EnglishName),
                    RawMaskType::TwPhone => Ok(MaskType::TwPhone),
                    RawMaskType::TwAddress => Ok(MaskType::TwAddress),
                    RawMaskType::Email => Ok(MaskType::Email),
                    RawMaskType::TwId => Ok(MaskType::TwId),
                    RawMaskType::CreditCard => Ok(MaskType::CreditCard),
                    RawMaskType::Date { start_year, end_year } => {
                        Ok(MaskType::Date { start_year, end_year })
                    }
                    RawMaskType::Null => Ok(MaskType::Null),
                    RawMaskType::Hash => Ok(MaskType::Hash),
                }
            }
        }

        const VARIANTS: &[&str] = &[
            "chinese_name", "english_name", "tw_phone", "tw_address",
            "email", "tw_id", "credit_card", "date", "null", "hash"
        ];
        deserializer.deserialize_any(MaskTypeVisitor)
    }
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
