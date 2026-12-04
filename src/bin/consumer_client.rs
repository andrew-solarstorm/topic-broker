//! Usage: cargo run --bin consumer_client -- [topic number]

use anyhow::Result;
use bytes::BytesMut;
use tokio::{io::AsyncReadExt, net::TcpStream};
use topic_broker::{
    payload::{Payload, Role},
    topics::Topic,
    wire,
};

#[tokio::main]
async fn main() -> Result<()> {
    let topic = match std::env::args().nth(1) {
        Some(arg) => Topic::from_u8(arg.parse()?),
        None => Topic::Account,
    };

    let mut stream = TcpStream::connect("127.0.0.1:8080").await?;

    let subscribe = Payload::Subsribe {
        topic,
        role: Role::Consumer,
    };
    let mut buf = BytesMut::new();
    subscribe.encode(&mut buf)?;
    wire::write_frame(&mut stream, buf.freeze()).await?;
    println!("Subscribed to {topic}");

    loop {
        // The server forwards only the message bytes, not an encoded `Payload`,
        // so read the frame here instead of calling `wire::read_frame`.
        let len = stream.read_u32_le().await?;
        let mut data = vec![0u8; len as usize];
        stream.read_exact(&mut data).await?;
        println!("{}", String::from_utf8_lossy(&data));
    }
}
