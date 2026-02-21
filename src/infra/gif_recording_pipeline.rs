use std::collections::VecDeque;
use std::path::Path;
use std::time::Instant;

use crate::app::contract::AppError;
use crate::app::runtime::{GifRecordResult, GifRecorder, RecordingArtifactMeta};
use crate::infra::gif_encoder::{GifEncodeError, GifEncoder};
use crate::platform::windows::{CaptureBackend, CaptureRegion, CapturedFrame, PlatformError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GifRecordingPipelineConfig {
    pub region: CaptureRegion,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub capture_fps: u32,
    pub queue_capacity: usize,
    pub forced_duration_ms: Option<u64>,
}

impl Default for GifRecordingPipelineConfig {
    fn default() -> Self {
        Self {
            region: CaptureRegion {
                x: 0,
                y: 0,
                width: 1280,
                height: 720,
            },
            width: 1280,
            height: 720,
            fps: 12,
            capture_fps: 30,
            queue_capacity: 72,
            forced_duration_ms: None,
        }
    }
}

#[derive(Debug)]
pub struct GifRecordingPipeline<S: CaptureBackend, E: GifEncoder> {
    source: S,
    encoder: E,
    config: GifRecordingPipelineConfig,
    started_at: Option<Instant>,
}

impl<S: CaptureBackend, E: GifEncoder> GifRecordingPipeline<S, E> {
    pub fn new(source: S, encoder: E, config: GifRecordingPipelineConfig) -> Self {
        Self {
            source,
            encoder,
            config,
            started_at: None,
        }
    }

    pub fn source_mut(&mut self) -> &mut S {
        &mut self.source
    }

    pub fn encoder_mut(&mut self) -> &mut E {
        &mut self.encoder
    }
}

impl<S: CaptureBackend, E: GifEncoder> GifRecorder for GifRecordingPipeline<S, E> {
    fn start_recording(&mut self) -> Result<(), AppError> {
        self.source
            .start(self.config.region)
            .map_err(map_platform_error)?;
        self.started_at = Some(Instant::now());
        Ok(())
    }

    fn stop_recording(&mut self, path: &Path) -> Result<GifRecordResult, AppError> {
        if self.started_at.is_none() {
            return Err(AppError::InvalidState {
                from: crate::app::contract::AppState::Idle,
                command: crate::app::contract::AppCommandKind::StopSession,
            });
        }

        let duration_ms = self.config.forced_duration_ms.unwrap_or_else(|| {
            self.started_at
                .map(|started| started.elapsed().as_millis() as u64)
                .unwrap_or(0)
        });
        let capture_fps = self.config.capture_fps.max(self.config.fps).max(1);
        let target_fps = self.config.fps.max(1);
        let capture_frames =
            (((duration_ms as u128 * capture_fps as u128) + 999) / 1000).max(1) as usize;
        let sampling_interval_ms = (1000 / target_fps as u64).max(1);
        let queue_capacity = self.config.queue_capacity.max(1);

        let mut queue: VecDeque<CapturedFrame> = VecDeque::with_capacity(queue_capacity);
        let mut dropped_sampling = 0u64;
        let mut dropped_backpressure = 0u64;
        let mut sampled_frames = 0u64;
        let mut next_sample_due = 0u64;
        let mut sampled_index = 0u64;

        for capture_index in 0..capture_frames {
            match self.source.next_frame().map_err(map_platform_error)? {
                Some(mut frame) => {
                    let capture_timestamp_ms = (capture_index as u64 * 1_000) / capture_fps as u64;
                    frame.frame_index = capture_index as u64;
                    frame.timestamp_ms = capture_timestamp_ms;

                    if capture_timestamp_ms < next_sample_due {
                        dropped_sampling += 1;
                        continue;
                    }

                    frame.frame_index = sampled_index;
                    frame.timestamp_ms = capture_timestamp_ms;
                    sampled_index += 1;
                    sampled_frames += 1;
                    next_sample_due = next_sample_due.saturating_add(sampling_interval_ms);

                    if queue.len() >= queue_capacity {
                        queue.pop_front();
                        dropped_backpressure += 1;
                    }
                    queue.push_back(frame);
                }
                None => break,
            }
        }

        self.source.stop().map_err(map_platform_error)?;
        self.started_at = None;

        self.encoder
            .open(path, self.config.width, self.config.height, target_fps)
            .map_err(map_gif_encode_error)?;
        for frame in &queue {
            self.encoder.push(frame).map_err(map_gif_encode_error)?;
        }
        let metadata = self.encoder.close().map_err(map_gif_encode_error)?;

        Ok(GifRecordResult {
            path: metadata.path.clone(),
            sampled_frames,
            dropped_frames: dropped_sampling + dropped_backpressure,
            metadata: RecordingArtifactMeta {
                width: metadata.width,
                height: metadata.height,
                fps: metadata.fps,
                frame_count: metadata.frame_count,
                duration_ms: metadata.duration_ms,
            },
        })
    }

    fn cancel_recording(&mut self) -> Result<(), AppError> {
        self.source.stop().map_err(map_platform_error)?;
        self.started_at = None;
        Ok(())
    }
}

fn map_platform_error(error: PlatformError) -> AppError {
    AppError::Platform {
        api: error.api,
        code: error.code,
    }
}

fn map_gif_encode_error(error: GifEncodeError) -> AppError {
    match error {
        GifEncodeError::Io { kind } => AppError::Io { kind },
        other => AppError::Encode {
            message: format!("gif encode error: {other:?}"),
        },
    }
}
