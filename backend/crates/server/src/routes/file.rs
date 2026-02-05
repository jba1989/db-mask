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

            // Stream write with Magic Number Check
            let mut stream = field;
            let mut checked_magic_number = false;
            let mut first_chunk = true;

            while let Some(chunk) = stream.chunk().await.ok().flatten() {
                // Step 1: Check Magic Number on the first chunk
                if first_chunk {
                    if chunk.len() < 16 {
                        // file too small to check magic number, keep writing but flag not fully checked if needed?
                        // For simplicity, let's assume valid sqlite file > 16 bytes.
                    } else {
                        // SQLite magic header: "SQLite format 3\0"
                        let magic = b"SQLite format 3\0";
                        if &chunk[0..16] != magic {
                             tracing::warn!("Invalid Magic Number uploaded");
                             let _ = fs::remove_file(&file_path).await;
                             return (StatusCode::BAD_REQUEST, "Invalid SQLite file format").into_response();
                        }
                        checked_magic_number = true;
                    }
                    first_chunk = false;
                }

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

            if !checked_magic_number {
                 // File was too small or empty
                 tracing::warn!("Uploaded file too small");
                 let _ = fs::remove_file(&file_path).await;
                 return (StatusCode::BAD_REQUEST, "Invalid SQLite file (too small)").into_response();
            }

            // Step 2: Integrity Check using rusqlite
            // We need to run "PRAGMA quick_check"
            // Blocking operation, spawn blocking
            let check_path = file_path.clone();
            let integrity_result = tokio::task::spawn_blocking(move || {
                match rusqlite::Connection::open(&check_path) {
                    Ok(conn) => {
                        let mut stmt = conn.prepare("PRAGMA quick_check").ok()?;
                        let result: String = stmt.query_row([], |row| row.get(0)).ok()?;
                        Some(result)
                    },
                    Err(_) => None,
                }
            }).await.unwrap_or(None);

            if integrity_result.as_deref() != Some("ok") {
                tracing::warn!("SQLite integrity check failed: {:?}", integrity_result);
                let _ = fs::remove_file(&file_path).await;
                 return (StatusCode::BAD_REQUEST, "SQLite file corrupted").into_response();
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
