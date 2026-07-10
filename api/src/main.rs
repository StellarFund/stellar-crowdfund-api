mod indexer;
mod models;
mod routes;

use axum::routing::get;
use axum::Router;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use indexer::{AppState, Config};

#[tokio::main]
async fn main() {
    // Missing .env is fine — production deployments set real env vars directly.
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = Config::from_env();
    if config.registry_contract_id.is_empty() {
        tracing::warn!(
            "REGISTRY_CONTRACT_ID is not set — the indexer will poll Horizon but won't match any events"
        );
    }

    let state = AppState::new(config);
    indexer::spawn(state.clone());

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/campaigns", get(routes::campaigns::list_campaigns))
        .route("/campaigns/:id", get(routes::campaigns::get_campaign))
        .route(
            "/campaigns/:id/milestones",
            get(routes::milestones::list_milestones),
        )
        .route(
            "/campaigns/:id/contributions",
            get(routes::campaigns::list_contributions),
        )
        .route("/backers/:address", get(routes::backers::get_backer))
        .route("/stats", get(routes::stats::get_stats))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|err| panic!("failed to bind {bind_addr}: {err}"));

    tracing::info!(addr = %bind_addr, "stellar-crowdfund-api listening");
    axum::serve(listener, app).await.expect("server error");
}
