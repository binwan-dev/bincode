mod agent;
mod config;
mod handler;
mod memory;
mod model;
mod router;

use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = router::create_router().layer(cors);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Backend running on http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}
