use std::collections::VecDeque;
use std::path::Path;
use std::time::Instant;

use crate::app::contract::AppError;
use crate::app::runtime::{RecordingArtifactMeta, VideoRecordResult, VideoRecorder};
use crate::infra::video_encoder_mf::{VideoEncodeError, VideoEncoder};
use crate::platform::windows::{CaptureBackend, CaptureRegion, PlatformError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordingPipelineConfig {
    pub region: CaptureRegion,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub queue_capacity: usize,
    pub forced_duration_ms: Option<u64>,
}

impl Default for RecordingPipelineConfig {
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
            fps: 30,
            queue_capacity: 120,
            forced_duration_ms: None,
        }
    }
}

#[derive(Debug)]
pub struct VideoRecordingPipeline<S: CaptureBackend, E: VideoEncoder> {
    source: S,
    encoder: E,
    config: RecordingPipelineConfig,
    started_at: Option<Instant>,
}

impl<S: CaptureBackend, E: VideoEncoder> VideoRecordingPipeline<S, E> {
    pub fn new(source: S, encoder: E, config: RecordingPipelineConfig) -> Self {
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

impl<S: CaptureBackend, E: VideoEncoder> VideoRecorder for VideoRecordingPipeline<S, E> {
    fn start_recording(&mut self) -> Result<(), AppError> {
        self.source
            .start(self.config.region)
            .map_err(map_platform_error)?;
        self.started_at = Some(Instant::now());
        Ok(())
    }

    fn stop_recording(&mut self, path: &Path) -> Result<VideoRecordResult, AppError> {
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

        let expected_frames =
            (((duration_ms as u128 * self.config.fps as u128) + 999) / 1000).max(1) as usize;
        let queue_capacity = self.config.queue_capacity.max(1);

        let mut queue: VecDeque<crate::platform::windows::CapturedFrame> =
            VecDeque::with_capacity(queue_capacity);
        let mut dropped = 0u64;
        let mut normalized_index = 0u64;

        for _ in 0..expected_frames {
            match self.source.next_frame().map_err(map_platform_error)? {
                Some(mut frame) => {
                    frame.frame_index = normalized_index;
                    frame.timestamp_ms = (normalized_index * 1_000) / self.config.fps as u64;
                    normalized_index += 1;
                    if queue.len() >= queue_capacity {
                        queue.pop_front();
                        dropped += 1;
                    }
                    queue.push_back(frame);
                }
                None => break,
            }
        }

        self.source.stop().map_err(map_platform_error)?;
        self.started_at = None;

        self.encoder
            .open(path, self.config.width, self.config.height, self.config.fps)
            .map_err(map_video_encode_error)?;
        for frame in &queue {
            self.encoder.push(frame).map_err(map_video_encode_error)?;
        }
        let metadata = self.encoder.close().map_err(map_video_encode_error)?;

        Ok(VideoRecordResult {
            path: metadata.path,
            dropped,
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

fn map_video_encode_error(error: VideoEncodeError) -> AppError {
    match error {
        VideoEncodeError::Platform { api, code, .. } => AppError::Platform { api, code },
        VideoEncodeError::Io { kind } => AppError::Io { kind },
        other => AppError::Encode {
            message: format!("video encode error: {other:?}"),
        },
    }
}
