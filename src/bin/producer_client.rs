//! Usage: cargo run --bin producer_client -- [topic number]

use std::time::Duration;

use anyhow::Result;
use bytes::{Bytes, BytesMut};
use tokio::{net::TcpStream, time::interval};
use topic_broker::{
    payload::{Payload, Role},
    topics::Topic,
    wire,
};

/// Encodes a payload and sends it as one frame.
async fn send(stream: &mut TcpStream, payload: Payload) -> Result<()> {
    let mut buf = BytesMut::new();
    payload.encode(&mut buf)?;
    wire::write_frame(stream, buf.freeze()).await
}

#[tokio::main]
async fn main() -> Result<()> {
    let topic = match std::env::args().nth(1) {
        Some(arg) => Topic::from_u8(arg.parse()?),
        None => Topic::Account,
    };

    let mut stream = TcpStream::connect("127.0.0.1:8080").await?;

    // The first frame tells the server who we are.
    let subscribe = Payload::Subsribe {
        topic,
        role: Role::Producer,
    };
    send(&mut stream, subscribe).await?;
    println!("Producing to {topic}. Type a message and press Enter (Ctrl+D to quit).");

    let mut ticker = interval(Duration::from_millis(100));
    for i in 0..1000 {
        ticker.tick().await;
        let message = Payload::Message {
            topic,
            raw: Bytes::from(format!("DATA: {}", i)),
        };
        send(&mut stream, message).await?;
    }

    Ok(())
}
