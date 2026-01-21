use axum::Json;
use db_mask_core::{db::DatabaseConnector, detector::FieldDetector};

use crate::error::{ApiError, ApiResult};
use crate::models::{DetectRequest, DetectResponse, SensitiveField};
use crate::routes::scan::parse_connection_string;

pub async fn detect(Json(payload): Json<DetectRequest>) -> ApiResult<Json<DetectResponse>> {
    let config = parse_connection_string(&payload.connection_string)?;

    let connector = DatabaseConnector::connect(&config)
        .await
        .map_err(|e| ApiError::DatabaseConnection(e.to_string()))?;

    let all_columns = connector
        .get_all_columns()
        .await
        .map_err(|e| ApiError::DatabaseOperation(e.to_string()))?;

    let detector = FieldDetector::new();

    let mut sensitive_fields = Vec::new();

    for col_info in all_columns {
        let result = detector.detect(&col_info.table_name, &col_info.column_name, &col_info.data_type);

        if result.suggested_mask.is_some() {
            sensitive_fields.push(SensitiveField {
                table: result.table_name,
                column: result.column_name,
                suggested_mask_type: format!("{:?}", result.suggested_mask.unwrap()),
                confidence: result.confidence,
            });
        }
    }

    Ok(Json(DetectResponse { sensitive_fields }))
}
