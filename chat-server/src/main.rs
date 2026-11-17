mod server;

use tokio::net::TcpListener;

const ADDRESS: &str = "127.0.0.1:4000";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind(ADDRESS).await?;
    println!("Chat server listening on {ADDRESS}");

    server::run(listener).await;
    Ok(())
}
