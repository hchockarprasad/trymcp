mod server;

use rmcp::{ServiceExt, transport::stdio};
use server::MyServer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let server = MyServer;
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
