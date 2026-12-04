use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    sync::Arc,
};

use anyhow::Result;
use topic_broker::{broker::Broker, server};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let ip_v4 = SocketAddrV4::new(Ipv4Addr::new(0, 0, 0, 0), 8080);
    let addr = SocketAddr::V4(ip_v4);

    println!("Server is running at {}", addr);

    let listener = TcpListener::bind(addr).await?;
    let broker = Arc::new(Broker::default());

    server::serve(listener, broker).await
}
