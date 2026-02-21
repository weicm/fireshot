use std::path::Path;

use crate::app::contract::AppError;
use crate::app::runtime::ScreenshotSaver;
use crate::domain::annotation::AnnotationOp;

use super::image_encoder_wic::{PngEncodeError, PngEncoder, RgbaFrame};

#[derive(Debug)]
pub struct SelectionCapturePipeline<E: PngEncoder> {
    encoder: E,
    width: u32,
    height: u32,
}

impl<E: PngEncoder> SelectionCapturePipeline<E> {
    pub fn new(encoder: E, width: u32, height: u32) -> Self {
        Self {
            encoder,
            width,
            height,
        }
    }

    pub fn encoder_mut(&mut self) -> &mut E {
        &mut self.encoder
    }

    fn render_preview_frame(&self, annotations: &[AnnotationOp]) -> RgbaFrame {
        let mut frame = RgbaFrame::solid_color(self.width, self.height, [245, 245, 245, 255]);
        let pixel_count = self.width as usize * self.height as usize;
        if pixel_count == 0 {
            return frame;
        }

        if !annotations.is_empty() {
            write_pixel(&mut frame.pixels, 0, [30, 144, 255, 255]);
        }

        for (index, annotation) in annotations.iter().enumerate() {
            let pixel_index = (index + 1) % pixel_count;
            let color = match annotation {
                AnnotationOp::Rectangle { .. } => [220, 20, 60, 255],
                AnnotationOp::Circle { .. } => [50, 205, 50, 255],
                AnnotationOp::Brush { .. } => [72, 61, 139, 255],
                AnnotationOp::Arrow { .. } => [255, 140, 0, 255],
                AnnotationOp::Mosaic { .. } => [128, 128, 128, 255],
                AnnotationOp::Text { .. } => [25, 25, 25, 255],
            };
            write_pixel(&mut frame.pixels, pixel_index, color);
        }

        frame
    }
}

impl<E: PngEncoder> ScreenshotSaver for SelectionCapturePipeline<E> {
    fn save_selection_png(
        &mut self,
        path: &Path,
        annotations: &[AnnotationOp],
    ) -> Result<(), AppError> {
        let frame = self.render_preview_frame(annotations);
        self.encoder
            .save_png(&frame, path)
            .map_err(map_png_error_to_app_error)
    }
}

fn write_pixel(buffer: &mut [u8], pixel_index: usize, rgba: [u8; 4]) {
    let offset = pixel_index * 4;
    if offset + 4 <= buffer.len() {
        buffer[offset..offset + 4].copy_from_slice(&rgba);
    }
}

fn map_png_error_to_app_error(error: PngEncodeError) -> AppError {
    match error {
        PngEncodeError::Platform { api, code, .. } => AppError::Platform { api, code },
        PngEncodeError::Io { kind } => AppError::Io { kind },
        PngEncodeError::InvalidDimensions { width, height } => AppError::Encode {
            message: format!("invalid frame dimensions for png: width={width}, height={height}"),
        },
        PngEncodeError::PixelBufferLengthMismatch { expected, actual } => AppError::Encode {
            message: format!(
                "invalid frame pixel buffer length for png: expected={expected}, actual={actual}"
            ),
        },
    }
}
