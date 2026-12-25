use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};

pub trait ProductImageStorage {
    fn write(&self, key: &str, bytes: Vec<u8>) -> impl Future<Output = io::Result<()>> + Send;
    fn remove(&self, key: &str) -> impl Future<Output = io::Result<()>> + Send;
    fn path(&self, key: &str) -> Option<PathBuf>;
}

pub struct LocalProductImageStorage {
    root: PathBuf,
}

impl LocalProductImageStorage {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn resolve(&self, key: &str) -> Option<PathBuf> {
        let path = Path::new(key);
        if key.is_empty()
            || key == "."
            || key == ".."
            || !key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
            || path.components().count() != 1
            || !path.file_name().is_some_and(|name| name == key)
        {
            return None;
        }
        Some(self.root.join(path))
    }
}

impl ProductImageStorage for LocalProductImageStorage {
    async fn write(&self, key: &str, bytes: Vec<u8>) -> io::Result<()> {
        let path = self
            .resolve(key)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid image storage key"))?;
        tokio::fs::create_dir_all(&self.root).await?;
        tokio::fs::write(path, bytes).await
    }

    async fn remove(&self, key: &str) -> io::Result<()> {
        let path = self
            .resolve(key)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid image storage key"))?;
        match tokio::fs::remove_file(path).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn path(&self, key: &str) -> Option<PathBuf> {
        self.resolve(key)
    }
}
