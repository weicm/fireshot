use std::io::ErrorKind;
use std::path::Path;

use crate::platform::windows::{PlatformError, WicBackend};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RgbaFrame {
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Self {
        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn solid_color(width: u32, height: u32, rgba: [u8; 4]) -> Self {
        let mut pixels = Vec::new();
        let count = width as usize * height as usize;
        pixels.reserve(count * 4);
        for _ in 0..count {
            pixels.extend_from_slice(&rgba);
        }
        Self::new(width, height, pixels)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PngEncodeError {
    InvalidDimensions {
        width: u32,
        height: u32,
    },
    PixelBufferLengthMismatch {
        expected: usize,
        actual: usize,
    },
    Platform {
        api: &'static str,
        code: i32,
        message: &'static str,
    },
    Io {
        kind: ErrorKind,
    },
}

pub trait PngEncoder {
    fn save_png(&mut self, frame: &RgbaFrame, path: &Path) -> Result<(), PngEncodeError>;
}

#[derive(Debug)]
pub struct WicPngEncoder<W: WicBackend> {
    wic_backend: W,
}

impl<W: WicBackend> WicPngEncoder<W> {
    pub fn new(wic_backend: W) -> Self {
        Self { wic_backend }
    }

    pub fn wic_backend_mut(&mut self) -> &mut W {
        &mut self.wic_backend
    }

    pub fn into_inner(self) -> W {
        self.wic_backend
    }
}

impl<W: WicBackend> PngEncoder for WicPngEncoder<W> {
    fn save_png(&mut self, frame: &RgbaFrame, path: &Path) -> Result<(), PngEncodeError> {
        self.wic_backend.initialize().map_err(map_platform_error)?;

        let bytes = encode_png(frame)?;
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(map_io_error)?;
            }
        }
        std::fs::write(path, bytes).map_err(map_io_error)?;
        Ok(())
    }
}

fn encode_png(frame: &RgbaFrame) -> Result<Vec<u8>, PngEncodeError> {
    validate_frame(frame)?;

    let row_len = frame.width as usize * 4;
    let mut scanlines = Vec::with_capacity((row_len + 1) * frame.height as usize);
    for row in 0..frame.height as usize {
        scanlines.push(0);
        let start = row * row_len;
        let end = start + row_len;
        scanlines.extend_from_slice(&frame.pixels[start..end]);
    }

    let idat_data = encode_zlib_stored_blocks(&scanlines);

    let mut out = Vec::new();
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&frame.width.to_be_bytes());
    ihdr.extend_from_slice(&frame.height.to_be_bytes());
    ihdr.push(8);
    ihdr.push(6);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    write_chunk(&mut out, *b"IHDR", &ihdr);
    write_chunk(&mut out, *b"IDAT", &idat_data);
    write_chunk(&mut out, *b"IEND", &[]);

    Ok(out)
}

fn validate_frame(frame: &RgbaFrame) -> Result<(), PngEncodeError> {
    if frame.width == 0 || frame.height == 0 {
        return Err(PngEncodeError::InvalidDimensions {
            width: frame.width,
            height: frame.height,
        });
    }

    let expected = frame
        .width
        .checked_mul(frame.height)
        .and_then(|pixels| pixels.checked_mul(4))
        .map(|size| size as usize)
        .ok_or(PngEncodeError::InvalidDimensions {
            width: frame.width,
            height: frame.height,
        })?;
    let actual = frame.pixels.len();
    if expected != actual {
        return Err(PngEncodeError::PixelBufferLengthMismatch { expected, actual });
    }

    Ok(())
}

fn encode_zlib_stored_blocks(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&[0x78, 0x01]);

    if data.is_empty() {
        out.push(0x01);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(!0u16).to_le_bytes());
        out.extend_from_slice(&adler32(data).to_be_bytes());
        return out;
    }

    let mut cursor = 0usize;
    while cursor < data.len() {
        let remaining = data.len() - cursor;
        let block_len = remaining.min(0xFFFF);
        let is_final = cursor + block_len == data.len();
        out.push(if is_final { 0x01 } else { 0x00 });
        let len = block_len as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(&data[cursor..cursor + block_len]);
        cursor += block_len;
    }

    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

fn write_chunk(out: &mut Vec<u8>, chunk_type: [u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(&chunk_type);
    out.extend_from_slice(data);

    let mut crc_data = Vec::with_capacity(chunk_type.len() + data.len());
    crc_data.extend_from_slice(&chunk_type);
    crc_data.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crc_data).to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for byte in data {
        a = (a + *byte as u32) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for byte in data {
        crc ^= *byte as u32;
        for _ in 0..8 {
            if crc & 1 == 1 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn map_io_error(error: std::io::Error) -> PngEncodeError {
    PngEncodeError::Io { kind: error.kind() }
}

fn map_platform_error(error: PlatformError) -> PngEncodeError {
    PngEncodeError::Platform {
        api: error.api,
        code: error.code,
        message: error.message,
    }
}
