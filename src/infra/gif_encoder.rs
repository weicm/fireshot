use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::platform::windows::CapturedFrame;

const GIF_HEADER: &[u8; 6] = b"GIF89a";
const GIF_TRAILER: u8 = 0x3B;
const GIF_MAX_CODE: u16 = 4095;
const GIF_MAX_BITS: u8 = 12;
const GIF_MIN_CODE_SIZE: u8 = 8;
const GIF_METADATA_MARKER: &str = "FSHOT ";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GifMetadata {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frame_count: u64,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GifEncodeError {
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
    MetadataMissing,
    MetadataMalformed,
    Io {
        kind: ErrorKind,
    },
}

pub trait GifEncoder {
    fn open(
        &mut self,
        path: &Path,
        width: u32,
        height: u32,
        fps: u32,
    ) -> Result<(), GifEncodeError>;
    fn push(&mut self, frame: &CapturedFrame) -> Result<(), GifEncodeError>;
    fn close(&mut self) -> Result<GifMetadata, GifEncodeError>;
}

#[derive(Debug)]
struct OpenSession {
    path: PathBuf,
    width: u32,
    height: u32,
    fps: u32,
    frames: Vec<CapturedFrame>,
}

#[derive(Debug, Default)]
pub struct MinimalGifEncoder {
    session: Option<OpenSession>,
}

impl GifEncoder for MinimalGifEncoder {
    fn open(
        &mut self,
        path: &Path,
        width: u32,
        height: u32,
        fps: u32,
    ) -> Result<(), GifEncodeError> {
        if self.session.is_some() {
            return Err(GifEncodeError::AlreadyOpened);
        }
        if width == 0 || height == 0 || fps == 0 {
            return Err(GifEncodeError::InvalidDimensions { width, height, fps });
        }

        self.session = Some(OpenSession {
            path: path.to_path_buf(),
            width,
            height,
            fps,
            frames: Vec::new(),
        });
        Ok(())
    }

    fn push(&mut self, frame: &CapturedFrame) -> Result<(), GifEncodeError> {
        let session = self.session.as_mut().ok_or(GifEncodeError::NotOpened)?;
        if frame.width != session.width || frame.height != session.height {
            return Err(GifEncodeError::FrameDimensionMismatch {
                expected_width: session.width,
                expected_height: session.height,
                actual_width: frame.width,
                actual_height: frame.height,
            });
        }
        let expected = session.width as usize * session.height as usize * 4;
        let actual = frame.pixels.len();
        if expected != actual {
            return Err(GifEncodeError::PixelBufferLengthMismatch { expected, actual });
        }
        session.frames.push(frame.clone());
        Ok(())
    }

    fn close(&mut self) -> Result<GifMetadata, GifEncodeError> {
        let session = self.session.take().ok_or(GifEncodeError::NotOpened)?;

        let mut frames = session.frames;
        if frames.is_empty() {
            frames.push(CapturedFrame::solid_color(
                session.width,
                session.height,
                0,
                0,
                [0, 0, 0, 255],
            ));
        }

        let metadata = build_metadata(
            session.path.clone(),
            session.width,
            session.height,
            session.fps,
            &frames,
        );
        let bytes = encode_gif(&frames, &metadata);

        if let Some(parent) = session.path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(map_io_error)?;
            }
        }
        std::fs::write(&session.path, bytes).map_err(map_io_error)?;
        Ok(metadata)
    }
}

pub fn read_mock_gif_metadata(path: &Path) -> Result<GifMetadata, GifEncodeError> {
    let bytes = std::fs::read(path).map_err(map_io_error)?;
    let content = String::from_utf8_lossy(&bytes);
    let start = content
        .find(GIF_METADATA_MARKER)
        .ok_or(GifEncodeError::MetadataMissing)?;
    let line = content[start + GIF_METADATA_MARKER.len()..]
        .split('\n')
        .next()
        .ok_or(GifEncodeError::MetadataMissing)?;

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

    Ok(GifMetadata {
        path: path.to_path_buf(),
        width: width.ok_or(GifEncodeError::MetadataMalformed)?,
        height: height.ok_or(GifEncodeError::MetadataMalformed)?,
        fps: fps.ok_or(GifEncodeError::MetadataMalformed)?,
        frame_count: frames.ok_or(GifEncodeError::MetadataMalformed)?,
        duration_ms: duration_ms.ok_or(GifEncodeError::MetadataMalformed)?,
    })
}

fn build_metadata(
    path: PathBuf,
    width: u32,
    height: u32,
    fps: u32,
    frames: &[CapturedFrame],
) -> GifMetadata {
    let frame_count = frames.len() as u64;
    let duration_ms = if frame_count == 0 {
        0
    } else if frame_count == 1 {
        1000 / fps as u64
    } else {
        let first = frames.first().map(|frame| frame.timestamp_ms).unwrap_or(0);
        let last = frames
            .last()
            .map(|frame| frame.timestamp_ms)
            .unwrap_or(first);
        (last.saturating_sub(first)) + (1000 / fps as u64)
    };

    GifMetadata {
        path,
        width,
        height,
        fps,
        frame_count,
        duration_ms,
    }
}

fn encode_gif(frames: &[CapturedFrame], metadata: &GifMetadata) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(GIF_HEADER);
    write_u16_le(&mut out, metadata.width as u16);
    write_u16_le(&mut out, metadata.height as u16);
    out.push(0xF7); // global color table flag + 8-bit color resolution + 256-size table
    out.push(0); // background color index
    out.push(0); // pixel aspect ratio

    out.extend_from_slice(&build_palette_332());
    write_comment_extension(&mut out, metadata);

    for frame in frames {
        write_graphic_control_extension(&mut out, metadata.fps);
        write_image_descriptor(&mut out, frame.width, frame.height);
        out.push(GIF_MIN_CODE_SIZE);
        let indexed = quantize_frame_332(frame);
        let compressed = lzw_encode(&indexed, GIF_MIN_CODE_SIZE);
        write_sub_blocks(&mut out, &compressed);
    }

    out.push(GIF_TRAILER);
    out
}

fn write_comment_extension(out: &mut Vec<u8>, metadata: &GifMetadata) {
    let comment = format!(
        "{}width={};height={};fps={};frames={};duration_ms={}\n",
        GIF_METADATA_MARKER,
        metadata.width,
        metadata.height,
        metadata.fps,
        metadata.frame_count,
        metadata.duration_ms
    );
    out.push(0x21);
    out.push(0xFE);
    write_sub_blocks(out, comment.as_bytes());
}

fn write_graphic_control_extension(out: &mut Vec<u8>, fps: u32) {
    let delay_cs = ((100 + (fps / 2)) / fps).max(1) as u16;
    out.push(0x21);
    out.push(0xF9);
    out.push(0x04);
    out.push(0x00);
    write_u16_le(out, delay_cs);
    out.push(0x00);
    out.push(0x00);
}

fn write_image_descriptor(out: &mut Vec<u8>, width: u32, height: u32) {
    out.push(0x2C);
    write_u16_le(out, 0);
    write_u16_le(out, 0);
    write_u16_le(out, width as u16);
    write_u16_le(out, height as u16);
    out.push(0x00);
}

fn write_sub_blocks(out: &mut Vec<u8>, payload: &[u8]) {
    if payload.is_empty() {
        out.push(0);
        return;
    }

    for chunk in payload.chunks(255) {
        out.push(chunk.len() as u8);
        out.extend_from_slice(chunk);
    }
    out.push(0);
}

fn write_u16_le(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn build_palette_332() -> [u8; 256 * 3] {
    let mut palette = [0u8; 256 * 3];
    for r in 0..8u8 {
        for g in 0..8u8 {
            for b in 0..4u8 {
                let index = ((r << 5) | (g << 2) | b) as usize;
                let base = index * 3;
                palette[base] = ((r as u16 * 255) / 7) as u8;
                palette[base + 1] = ((g as u16 * 255) / 7) as u8;
                palette[base + 2] = ((b as u16 * 255) / 3) as u8;
            }
        }
    }
    palette
}

fn quantize_frame_332(frame: &CapturedFrame) -> Vec<u8> {
    let mut indexed = Vec::with_capacity((frame.width as usize) * (frame.height as usize));
    for pixel in frame.pixels.chunks_exact(4) {
        let r = pixel[0] >> 5;
        let g = pixel[1] >> 5;
        let b = pixel[2] >> 6;
        indexed.push((r << 5) | (g << 2) | b);
    }
    indexed
}

fn lzw_encode(indices: &[u8], min_code_size: u8) -> Vec<u8> {
    let clear_code = 1u16 << min_code_size;
    let end_code = clear_code + 1;
    let mut next_code = end_code + 1;
    let mut code_size = min_code_size + 1;

    let mut dict = initialize_lzw_dict(clear_code);
    let mut writer = LsbBitWriter::default();
    writer.push(clear_code, code_size);

    if indices.is_empty() {
        writer.push(end_code, code_size);
        return writer.finish();
    }

    let mut current = vec![indices[0]];
    for &symbol in &indices[1..] {
        let mut candidate = current.clone();
        candidate.push(symbol);
        if dict.contains_key(&candidate) {
            current = candidate;
            continue;
        }

        if let Some(&code) = dict.get(&current) {
            writer.push(code, code_size);
        }

        if next_code <= GIF_MAX_CODE {
            dict.insert(candidate, next_code);
            next_code += 1;
            if next_code == (1u16 << code_size) && code_size < GIF_MAX_BITS {
                code_size += 1;
            }
        } else {
            writer.push(clear_code, code_size);
            dict = initialize_lzw_dict(clear_code);
            next_code = end_code + 1;
            code_size = min_code_size + 1;
        }

        current.clear();
        current.push(symbol);
    }

    if let Some(&code) = dict.get(&current) {
        writer.push(code, code_size);
    }
    writer.push(end_code, code_size);
    writer.finish()
}

fn initialize_lzw_dict(clear_code: u16) -> HashMap<Vec<u8>, u16> {
    let mut dict = HashMap::new();
    for symbol in 0..clear_code {
        dict.insert(vec![symbol as u8], symbol);
    }
    dict
}

#[derive(Debug, Default)]
struct LsbBitWriter {
    bits: u32,
    bit_len: u8,
    out: Vec<u8>,
}

impl LsbBitWriter {
    fn push(&mut self, code: u16, width: u8) {
        self.bits |= (code as u32) << self.bit_len;
        self.bit_len += width;
        while self.bit_len >= 8 {
            self.out.push((self.bits & 0xFF) as u8);
            self.bits >>= 8;
            self.bit_len -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.bit_len > 0 {
            self.out.push(self.bits as u8);
            self.bits = 0;
            self.bit_len = 0;
        }
        self.out
    }
}

fn map_io_error(error: std::io::Error) -> GifEncodeError {
    GifEncodeError::Io { kind: error.kind() }
}
