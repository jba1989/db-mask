use axum::{
    extract::Path,
    http::{StatusCode, HeaderMap, header},
    response::IntoResponse,
    Json,
    body::Body,
};
use axum::extract::Multipart;
use serde_json::json;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt; // needed for write_all
use uuid::Uuid;
use tokio_util::io::ReaderStream; // For streaming file

// Upload SQLite file
// Returns { "token": "uuid", "path": "/tmp/uuid.db" }
pub async fn upload_sqlite(mut multipart: Multipart) -> impl IntoResponse {
    let mut file_data = None;

    // Iterate over multipart fields
    while let Some(field) = multipart.next_field().await.unwrap_or(None) {
        let name = field.name().unwrap_or("").to_string();

        if name == "file" {
            // Read the file content
            // Note: axum DefaultBodyLimit should be configured in main to allow > 2MB
            // We assume 250MB limit is enforced by router layer or config

            // To be safe with large files, we should stream it to disk, not load into memory
            let file_uuid = Uuid::new_v4();
            let file_name = format!("{}.db", file_uuid);
            let temp_dir = std::env::temp_dir();
            let file_path = temp_dir.join(&file_name);

            let mut file = match File::create(&file_path).await {
                Ok(f) => f,
                Err(e) => {
                    tracing::error!("Failed to create temp file: {}", e);
                    return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to creating temp file").into_response();
                }
            };

            // Stream write
            let mut stream = field;
            while let Some(chunk) = stream.chunk().await.ok().flatten() {
                if let Err(e) = file.write_all(&chunk).await {
                    tracing::error!("Failed to write to temp file: {}", e);
                     // Try to cleanup
                    let _ = fs::remove_file(&file_path).await;
                    return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to write temp file").into_response();
                }
            }

             // Ensure everything is written
            if let Err(e) = file.flush().await {
                 tracing::error!("Failed to flush temp file: {}", e);
                 let _ = fs::remove_file(&file_path).await;
                 return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to save file").into_response();
            }

            file_data = Some((file_uuid.to_string(), file_path.to_string_lossy().to_string()));
            break; // assume only one file
        }
    }

    if let Some((token, path)) = file_data {
        Json(json!({
            "token": token,
            "path": path
        })).into_response()
    } else {
        (StatusCode::BAD_REQUEST, "No file uploaded").into_response()
    }
}

// Download SQLite file
pub async fn download_sqlite(Path(token): Path<String>) -> impl IntoResponse {
    // Basic validation of token format to prevent path traversal injection
    if Uuid::parse_str(&token).is_err() {
        return (StatusCode::BAD_REQUEST, "Invalid token format").into_response();
    }

    let file_name = format!("{}.db", token);
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join(&file_name);

    if !file_path.exists() {
         return (StatusCode::NOT_FOUND, "File not found").into_response();
    }

    match File::open(&file_path).await {
        Ok(file) => {
             let stream = ReaderStream::new(file);
             let body = Body::from_stream(stream);

             let mut headers = HeaderMap::new();
             headers.insert(
                 header::CONTENT_TYPE,
                 "application/x-sqlite3".parse().unwrap() // Standard mime type for sqlite? often application/vnd.sqlite3 or application/octet-stream
             );
             headers.insert(
                 header::CONTENT_DISPOSITION,
                 format!("attachment; filename=\"masked_{}.db\"", token).parse().unwrap()
             );

             (headers, body).into_response()
        },
        Err(e) => {
            tracing::error!("Failed to open file for download: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to open file").into_response()
        }
    }
}

// Delete SQLite file
pub async fn delete_sqlite(Path(token): Path<String>) -> impl IntoResponse {
    // Basic validation
    if Uuid::parse_str(&token).is_err() {
        return (StatusCode::BAD_REQUEST, "Invalid token format").into_response();
    }

    let file_name = format!("{}.db", token);
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join(&file_name);

    if !file_path.exists() {
        return (StatusCode::NOT_FOUND, "File not found").into_response();
    }

    match fs::remove_file(&file_path).await {
        Ok(_) => (StatusCode::OK, "Deleted").into_response(),
        Err(e) => {
            tracing::error!("Failed to delete file: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to delete file").into_response()
        }
    }
}
