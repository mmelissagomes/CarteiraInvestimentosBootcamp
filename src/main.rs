mod auth;
mod db;
mod error;
mod models;
mod routes;

use auth::get_cookie_key;
use axum::{
    routing::{get, post},
    Extension, Router,
};
use db::{setup_database, AppState};
use routes::{
    asset_routes::{list_assets, register_purchase},
    auth_routes::{login_page, login_post, logout},
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let pool = setup_database().await?;
    let state = AppState { db: pool };
    let cookie_key = get_cookie_key();

    let app = Router::new()
        .route("/", get(login_page))
        .route("/login", get(login_page).post(login_post))
        .route("/logout", get(logout))
        .route("/assets", get(list_assets))
        .route("/purchases", post(register_purchase))
        .with_state(state)
        .layer(Extension(cookie_key));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    tracing::info!("Servidor rodando em http://localhost:3000");
    axum::serve(listener, app).await?;

    Ok(())
}