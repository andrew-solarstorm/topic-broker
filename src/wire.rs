use std::io::ErrorKind;

use anyhow::{Result, ensure};
use bytes::{Buf, Bytes, BytesMut};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const MAX_FRAME_LEN: usize = 16 * 1024 * 1024;

pub async fn read_frame<R>(reader: &mut R, buf: &mut BytesMut) -> Result<Option<Bytes>>
where
    R: AsyncRead + Unpin,
{
    let len = match reader.read_u32_le().await {
        Ok(len) => len as usize,
        Err(err) if err.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    ensure!(len <= MAX_FRAME_LEN, "frame too large: {len} bytes");

    buf.resize(len, 0);
    reader.read_exact(buf).await?;
    Ok(Some(buf.split().freeze()))
}

pub async fn write_frame<W>(stream: &mut W, raw: Bytes) -> Result<()>
where
    W: AsyncWrite + Unpin,
{
    let header = (raw.len() as u32).to_le_bytes();
    stream
        .write_all_buf(&mut Buf::chain(&header[..], raw))
        .await?;
    Ok(())
}
