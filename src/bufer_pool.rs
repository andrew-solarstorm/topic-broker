use anyhow::Result;
use bytes::BytesMut;
use std::{
    mem::take,
    ops::{Deref, DerefMut},
    sync::{Arc, Mutex, MutexGuard},
};

struct Inner {
    free_list: Mutex<Vec<BytesMut>>,
    buf_cap: usize,
    queue_size: usize,
}

impl Inner {
    pub fn new(size: usize, buf_cap: usize) -> Self {
        let mut q = Vec::with_capacity(size);
        for _ in 0..size {
            q.push(BytesMut::with_capacity(buf_cap));
        }

        Self {
            free_list: Mutex::new(q),
            buf_cap,
            queue_size: size,
        }
    }

    pub fn free_list(&self) -> MutexGuard<'_, Vec<BytesMut>> {
        self.free_list.lock().unwrap_or_else(|e| e.into_inner())
    }
}

pub struct BufferPool {
    inner: Arc<Inner>,
}

impl BufferPool {
    pub fn new(size: usize, buf_cap: usize) -> Self {
        Self {
            inner: Arc::new(Inner::new(size, buf_cap)),
        }
    }

    pub fn get(&self) -> Result<PooledBuf> {
        let l = self.inner.free_list().pop();
        Ok(PooledBuf {
            inner: Arc::clone(&self.inner),
            buf: l.unwrap_or_else(|| BytesMut::with_capacity(self.inner.buf_cap)),
        })
    }
}

pub struct PooledBuf {
    inner: Arc<Inner>,
    buf: BytesMut,
}

impl DerefMut for PooledBuf {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.buf
    }
}

impl Deref for PooledBuf {
    type Target = BytesMut;

    fn deref(&self) -> &Self::Target {
        &self.buf
    }
}

impl Drop for PooledBuf {
    fn drop(&mut self) {
        let mut buf = take::<BytesMut>(&mut self.buf);
        buf.clear();

        let ok = buf.try_reclaim(self.inner.buf_cap);
        if !ok && buf.len() != self.inner.buf_cap {
            return;
        }

        let mut free_list = self.inner.free_list();
        if free_list.len() < self.inner.queue_size {
            free_list.push(buf);
        }
    }
}
