//! `FolderSink`: recordings as FLV files in a folder the host gives.
//!
//! Pattern: Strategy (a `RecordingSink`) — names are generated here (stream id, time, a counter), never
//! taken from outside, so a stream name cannot make a path. Handing over to fs-files will be another sink.

use std::path::PathBuf;

use async_trait::async_trait;
use fs_broadcast_module::{
    RecordingInfo, RecordingSink, RecordingStart, RecordingWriter, SinkError,
};
use tokio::fs::File;
use tokio::io::{AsyncWriteExt, BufWriter};

/// Writes `stream-<id>-<yyyymmdd-hhmmss>[-n].flv` into a folder.
pub struct FolderSink {
    dir: PathBuf,
}

impl FolderSink {
    /// A sink for `dir`; it is created when the first recording starts.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }
}

struct FolderWriter {
    file: BufWriter<File>,
    path: PathBuf,
    start: RecordingStart,
    bytes: u64,
}

#[async_trait]
impl RecordingSink for FolderSink {
    async fn create(&self, start: &RecordingStart) -> Result<Box<dyn RecordingWriter>, SinkError> {
        make_dir(&self.dir).await.map_err(|_| SinkError)?;
        let stamp = start.from.format("%Y%m%d-%H%M%S");
        for n in 0..1000u32 {
            let suffix = if n == 0 {
                String::new()
            } else {
                format!("-{n}")
            };
            let path = self
                .dir
                .join(format!("stream-{}-{stamp}{suffix}.flv", start.stream));
            match private_file().open(&path).await {
                Ok(f) => {
                    if !own_folder(&f, &self.dir).await {
                        drop(f);
                        let _ = tokio::fs::remove_file(&path).await;
                        return Err(SinkError);
                    }
                    return Ok(Box::new(FolderWriter {
                        file: BufWriter::new(f),
                        path,
                        start: start.clone(),
                        bytes: 0,
                    }));
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(_) => return Err(SinkError),
            }
        }
        Err(SinkError)
    }
}

#[async_trait]
impl RecordingWriter for FolderWriter {
    async fn write(&mut self, bytes: &[u8]) -> Result<(), SinkError> {
        self.file.write_all(bytes).await.map_err(|_| SinkError)?;
        self.bytes += bytes.len() as u64;
        Ok(())
    }

    async fn finish(mut self: Box<Self>) -> Result<RecordingInfo, SinkError> {
        self.file.flush().await.map_err(|_| SinkError)?;
        self.file.shutdown().await.map_err(|_| SinkError)?;
        Ok(RecordingInfo {
            stream: self.start.stream,
            name: self.start.name.clone(),
            file: self.path.to_string_lossy().into_owned(),
            file_id: None,
            bytes: self.bytes,
            from: self.start.from,
            to: chrono::Utc::now(),
        })
    }
}

/// The recording folder (and the folders above it that do not exist yet), readable by its owner only on Unix; a folder that exists
/// keeps its mode and is refused when group or others can read or write it.
async fn make_dir(dir: &std::path::Path) -> std::io::Result<()> {
    let mut b = tokio::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    b.mode(0o700);
    b.create(dir).await?;
    // A folder that already existed keeps its mode: one that group or others can read or write is refused, never used.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // `symlink_metadata`: a link in the place of the folder is refused, never followed.
        let meta = tokio::fs::symlink_metadata(dir).await?;
        if meta.file_type().is_symlink() || meta.permissions().mode() & 0o077 != 0 {
            return Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        }
    }
    Ok(())
}

/// A recording file: a new file only, readable and writable by its owner only on Unix (a recording is the person's own material).
fn private_file() -> tokio::fs::OpenOptions {
    let mut o = tokio::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    o.mode(0o600);
    o
}

/// The folder belongs to the user the process runs as: the file this process has just made is owned by that user, so the folder's owner
/// must be the file's owner (Unix; Windows has no owner to compare).
#[cfg_attr(
    not(unix),
    allow(clippy::unused_async, reason = "the owner check is Unix only")
)]
async fn own_folder(file: &tokio::fs::File, dir: &std::path::Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let (Ok(f), Ok(d)) = (file.metadata().await, tokio::fs::metadata(dir).await) else {
            return false;
        };
        f.uid() == d.uid()
    }
    #[cfg(not(unix))]
    {
        let _ = (file, dir);
        true
    }
}
