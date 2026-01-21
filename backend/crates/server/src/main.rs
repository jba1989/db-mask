mod error;
mod models;
mod routes;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;
use tracing_subscriber;

#[tokio::main]
async fn main() {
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
        // CORS 設定
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    tracing::info!("🚀 DB-Mask API 服務啟動於 http://0.0.0.0:3000");

    axum::serve(listener, app).await.unwrap();
}
