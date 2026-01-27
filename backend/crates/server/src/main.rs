mod error;
mod models;
mod routes;

use axum::{
    routing::{get, post, put, delete},
    Router,
};
use tower_http::cors::CorsLayer;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // 載入 .env 檔案（如果存在）
    dotenvy::dotenv().ok();

    // 初始化日誌
    tracing_subscriber::fmt::init();

    // 建立路由
    let app = Router::new()
        // 健康檢查
        .route("/health", get(routes::health::health_check))
        // API 路由
        .route("/api/scan", post(routes::scan::scan))
        .route("/api/detect", post(routes::detect::detect))
        .route("/api/mask", post(routes::mask::mask))
        .route("/api/mask-types", get(routes::mask_types::get_mask_types))
        // 預設腳本 API
        .route("/api/presets", get(routes::preset::list_presets))
        .route("/api/presets", post(routes::preset::create_preset))
        .route("/api/presets/:id", get(routes::preset::get_preset))
        .route("/api/presets/:id", put(routes::preset::update_preset))
        .route("/api/presets/:id", delete(routes::preset::delete_preset))
        // CORS 設定
        .layer(CorsLayer::permissive());


    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    tracing::info!("🚀 DB-Mask API 服務啟動於 http://0.0.0.0:3000");

    axum::serve(listener, app).await.unwrap();
}
