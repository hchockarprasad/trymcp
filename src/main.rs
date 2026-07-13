mod server;

use std::{net::SocketAddr, sync::Arc};

use axum::{Router, routing::any};
use rmcp::{
    ServiceExt,
    transport::{
        StreamableHttpServerConfig, StreamableHttpService, stdio,
        streamable_http_server::session::local::LocalSessionManager,
    },
};
use server::MyServer;
use tracing_subscriber::EnvFilter;

fn init_logging() {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    init_logging();

    tracing::info!("Starting MCP server");
    let mongo = mongodb::Client::with_uri_str("mongodb://localhost:27017")
        .await
        .unwrap();

    let config = StreamableHttpServerConfig::default().disable_allowed_hosts();

    let service = StreamableHttpService::new(
        move || {
            Ok(MyServer {
                mongo: mongo.clone(),
            })
        },
        LocalSessionManager::default().into(),
        config,
    );

    let app = Router::new().nest_service("/mcp", service);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));

    println!("Listening on http://{addr}/mcp");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
