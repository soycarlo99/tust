mod bank;
mod routes;

use tokio::net::TcpListener;

const ADDRESS: &str = "127.0.0.1:3000";

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind(ADDRESS).await?;
    println!("ATM API listening on http://{ADDRESS}");

    axum::serve(listener, routes::router()).await
}
