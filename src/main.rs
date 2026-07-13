mod server;

use rmcp::{ServiceExt, transport::stdio};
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
    let server = MyServer { mongo };
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
