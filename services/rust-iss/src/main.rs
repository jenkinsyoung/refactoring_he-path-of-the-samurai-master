use axum::{routing::get, Router};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

mod config;
mod domain;
mod repo;
mod clients;
mod services;
mod handlers;
mod middleware;
mod background;

use config::AppConfig;
use clients::IssClient;
use handlers::*;
use repo::{IssRepo, OsdrRepo};
use services::{IssService, OsdrService, CacheService};
use background::BackgroundScheduler;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .json()
        .finish();
    let _ = tracing::subscriber::set_global_default(subscriber);

    let cfg = Arc::new(AppConfig::from_env()?);

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await?;

    // init DB structurally (можете использовать sqlx::migrate! если нужно)

    let iss_repo = IssRepo::new(pool.clone());
    let osdr_repo = OsdrRepo::new(pool.clone());
    let cache = CacheService::new(pool.clone());

    let iss_client = IssClient::new(cfg.where_iss_url.clone());
    let iss_service = IssService::new(iss_repo.clone(), iss_client);
    let osdr_service = OsdrService::new(osdr_repo.clone(), cfg.nasa_url.clone(), cfg.nasa_key.clone());

    let iss_state = IssState {
        iss_service: iss_service.clone(),
    };
    let osdr_state = OsdrState {
        osdr_service: osdr_service.clone(),
    };
    let space_state = SpaceState {
        cache: cache.clone(),
        iss: iss_service.clone(),
        osdr: osdr_service.clone(),
    };

    // background
    let scheduler = BackgroundScheduler::new(iss_service.clone(), osdr_service.clone(), cfg.clone());
    scheduler.start().await;

    let app = Router::new()
        .route("/health", get(health))
        .route("/last", get(iss_last))
        .route("/fetch", get(iss_trigger))
        .route("/iss/trend", get(iss_trend))
        .route("/osdr/sync", get(osdr_sync))
        .route("/osdr/list", get(osdr_list))
        .route("/space/:src/latest", get(space_latest))
        // refresh/summary добавить аналогично
        .with_state(iss_state) // если нужны разные стейты – можно сделать общий AppState со всеми сервисами
        ;

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], cfg.port));
    tracing::info!("rust_iss listening on {}", addr);

    axum::serve(tokio::net::TcpListener::bind(addr).await?, app).await?;
    Ok(())
}
