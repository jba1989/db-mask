use axum::Json;

use crate::models::{MaskTypeInfo, MaskTypesResponse};

pub async fn get_mask_types() -> Json<MaskTypesResponse> {
    let mask_types = vec![
        MaskTypeInfo {
            type_name: "chinese_name".to_string(),
            description: "中文姓名".to_string(),
            example: "王小明".to_string(),
        },
        MaskTypeInfo {
            type_name: "english_name".to_string(),
            description: "英文姓名".to_string(),
            example: "John Smith".to_string(),
        },
        MaskTypeInfo {
            type_name: "tw_phone".to_string(),
            description: "台灣手機號碼".to_string(),
            example: "0912-345-678".to_string(),
        },
        MaskTypeInfo {
            type_name: "tw_address".to_string(),
            description: "台灣地址".to_string(),
            example: "台北市信義區忠孝東路100號".to_string(),
        },
        MaskTypeInfo {
            type_name: "email".to_string(),
            description: "電子郵件".to_string(),
            example: "user123@gmail.com".to_string(),
        },
        MaskTypeInfo {
            type_name: "tw_id".to_string(),
            description: "台灣身分證字號".to_string(),
            example: "A123456789".to_string(),
        },
        MaskTypeInfo {
            type_name: "credit_card".to_string(),
            description: "信用卡號".to_string(),
            example: "4111-1111-1111-1111".to_string(),
        },
        MaskTypeInfo {
            type_name: "date".to_string(),
            description: "日期範圍".to_string(),
            example: "1985-06-15".to_string(),
        },
        MaskTypeInfo {
            type_name: "hash".to_string(),
            description: "SHA256 雜湊".to_string(),
            example: "a1b2c3d4...".to_string(),
        },
        MaskTypeInfo {
            type_name: "null".to_string(),
            description: "清空為 NULL".to_string(),
            example: "-".to_string(),
        },
    ];

    Json(MaskTypesResponse { mask_types })
}
