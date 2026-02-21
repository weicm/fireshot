use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::platform::windows::{FileFinalizer, MfBackend, PlatformError};

use crate::platform::windows::CapturedFrame;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoMetadata {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frame_count: u64,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VideoEncodeError {
    AlreadyOpened,
    NotOpened,
    InvalidDimensions {
        width: u32,
        height: u32,
        fps: u32,
    },
    PixelBufferLengthMismatch {
        expected: usize,
        actual: usize,
    },
    FrameDimensionMismatch {
        expected_width: u32,
        expected_height: u32,
        actual_width: u32,
        actual_height: u32,
    },
    Platform {
        api: &'static str,
        code: i32,
        message: &'static str,
    },
    MetadataMissing,
    MetadataMalformed,
    Io {
        kind: ErrorKind,
    },
}

pub trait VideoEncoder {
    fn open(
        &mut self,
        path: &Path,
        width: u32,
        height: u32,
        fps: u32,
    ) -> Result<(), VideoEncodeError>;
    fn push(&mut self, frame: &CapturedFrame) -> Result<(), VideoEncodeError>;
    fn close(&mut self) -> Result<VideoMetadata, VideoEncodeError>;
}

#[derive(Debug)]
struct OpenSession {
    path: PathBuf,
    width: u32,
    height: u32,
    fps: u32,
    frames: Vec<CapturedFrame>,
}

#[derive(Debug)]
pub struct MfVideoEncoder<M: MfBackend, F: FileFinalizer> {
    mf_backend: M,
    finalizer: F,
    session: Option<OpenSession>,
}

impl<M: MfBackend, F: FileFinalizer> MfVideoEncoder<M, F> {
    pub fn new(mf_backend: M, finalizer: F) -> Self {
        Self {
            mf_backend,
            finalizer,
            session: None,
        }
    }

    pub fn mf_backend_mut(&mut self) -> &mut M {
        &mut self.mf_backend
    }

    pub fn finalizer_mut(&mut self) -> &mut F {
        &mut self.finalizer
    }
}

impl<M: MfBackend, F: FileFinalizer> VideoEncoder for MfVideoEncoder<M, F> {
    fn open(
        &mut self,
        path: &Path,
        width: u32,
        height: u32,
        fps: u32,
    ) -> Result<(), VideoEncodeError> {
        if self.session.is_some() {
            return Err(VideoEncodeError::AlreadyOpened);
        }
        if width == 0 || height == 0 || fps == 0 {
            return Err(VideoEncodeError::InvalidDimensions { width, height, fps });
        }

        self.mf_backend.initialize().map_err(map_platform_error)?;
        self.session = Some(OpenSession {
            path: path.to_path_buf(),
            width,
            height,
            fps,
            frames: Vec::new(),
        });
        Ok(())
    }

    fn push(&mut self, frame: &CapturedFrame) -> Result<(), VideoEncodeError> {
        let session = self.session.as_mut().ok_or(VideoEncodeError::NotOpened)?;
        if frame.width != session.width || frame.height != session.height {
            return Err(VideoEncodeError::FrameDimensionMismatch {
                expected_width: session.width,
                expected_height: session.height,
                actual_width: frame.width,
                actual_height: frame.height,
            });
        }
        let expected = session.width as usize * session.height as usize * 4;
        let actual = frame.pixels.len();
        if expected != actual {
            return Err(VideoEncodeError::PixelBufferLengthMismatch { expected, actual });
        }
        session.frames.push(frame.clone());
        Ok(())
    }

    fn close(&mut self) -> Result<VideoMetadata, VideoEncodeError> {
        let session = self.session.take().ok_or(VideoEncodeError::NotOpened)?;
        let metadata = build_metadata(&session);
        let bytes = encode_mock_mp4(&session, &metadata);

        if let Some(parent) = session.path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(map_io_error)?;
            }
        }
        std::fs::write(&session.path, bytes).map_err(map_io_error)?;
        self.finalizer
            .finalize(&session.path)
            .map_err(map_platform_error)?;
        Ok(metadata)
    }
}

pub fn read_mock_mp4_metadata(path: &Path) -> Result<VideoMetadata, VideoEncodeError> {
    let bytes = std::fs::read(path).map_err(map_io_error)?;
    let content = String::from_utf8_lossy(&bytes);
    let marker = "FSHOT ";
    let start = content
        .find(marker)
        .ok_or(VideoEncodeError::MetadataMissing)?;
    let line = content[start + marker.len()..]
        .split('\n')
        .next()
        .ok_or(VideoEncodeError::MetadataMissing)?;

    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut fps: Option<u32> = None;
    let mut frames: Option<u64> = None;
    let mut duration_ms: Option<u64> = None;

    for pair in line.split(';') {
        let mut parts = pair.split('=');
        let key = parts.next().unwrap_or("").trim();
        let value = parts.next().unwrap_or("").trim();
        match key {
            "width" => width = value.parse().ok(),
            "height" => height = value.parse().ok(),
            "fps" => fps = value.parse().ok(),
            "frames" => frames = value.parse().ok(),
            "duration_ms" => duration_ms = value.parse().ok(),
            _ => {}
        }
    }

    Ok(VideoMetadata {
        path: path.to_path_buf(),
        width: width.ok_or(VideoEncodeError::MetadataMalformed)?,
        height: height.ok_or(VideoEncodeError::MetadataMalformed)?,
        fps: fps.ok_or(VideoEncodeError::MetadataMalformed)?,
        frame_count: frames.ok_or(VideoEncodeError::MetadataMalformed)?,
        duration_ms: duration_ms.ok_or(VideoEncodeError::MetadataMalformed)?,
    })
}

fn build_metadata(session: &OpenSession) -> VideoMetadata {
    let frame_count = session.frames.len() as u64;
    let duration_ms = if frame_count == 0 {
        0
    } else if frame_count == 1 {
        1000 / session.fps as u64
    } else {
        let first = session.frames.first().map(|f| f.timestamp_ms).unwrap_or(0);
        let last = session
            .frames
            .last()
            .map(|f| f.timestamp_ms)
            .unwrap_or(first);
        (last.saturating_sub(first)) + (1000 / session.fps as u64)
    };

    VideoMetadata {
        path: session.path.clone(),
        width: session.width,
        height: session.height,
        fps: session.fps,
        frame_count,
        duration_ms,
    }
}

fn encode_mock_mp4(session: &OpenSession, metadata: &VideoMetadata) -> Vec<u8> {
    let mut out = Vec::new();

    let mut ftyp = Vec::new();
    ftyp.extend_from_slice(b"isom");
    ftyp.extend_from_slice(&[0, 0, 2, 0]);
    ftyp.extend_from_slice(b"isomiso2mp41");
    write_box(&mut out, *b"ftyp", &ftyp);

    let marker = format!(
        "FSHOT width={};height={};fps={};frames={};duration_ms={}\n",
        metadata.width, metadata.height, metadata.fps, metadata.frame_count, metadata.duration_ms
    );
    write_box(&mut out, *b"free", marker.as_bytes());

    let mut mdat = Vec::new();
    for frame in &session.frames {
        mdat.extend_from_slice(&frame.frame_index.to_be_bytes());
        mdat.extend_from_slice(&frame.timestamp_ms.to_be_bytes());
    }
    write_box(&mut out, *b"mdat", &mdat);

    out
}

fn write_box(out: &mut Vec<u8>, box_type: [u8; 4], payload: &[u8]) {
    let total_size = (8 + payload.len()) as u32;
    out.extend_from_slice(&total_size.to_be_bytes());
    out.extend_from_slice(&box_type);
    out.extend_from_slice(payload);
}

fn map_platform_error(error: PlatformError) -> VideoEncodeError {
    VideoEncodeError::Platform {
        api: error.api,
        code: error.code,
        message: error.message,
    }
}

fn map_io_error(error: std::io::Error) -> VideoEncodeError {
    VideoEncodeError::Io { kind: error.kind() }
}
