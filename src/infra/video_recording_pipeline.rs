use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::app::contract::AppError;
use crate::app::runtime::{RecordingArtifactMeta, VideoRecordResult, VideoRecorder};
use crate::infra::video_encoder_mf::{VideoEncodeError, VideoEncoder};
use crate::platform::windows::{CaptureBackend, CaptureRegion, CapturedFrame, PlatformError};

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
    source: Option<S>,
    encoder: E,
    config: RecordingPipelineConfig,
    started_at: Option<Instant>,
    active_capture: Option<ActiveCaptureSession<S>>,
}

#[derive(Debug)]
struct ActiveCaptureSession<S: CaptureBackend> {
    stop_flag: Arc<AtomicBool>,
    dropped: Arc<AtomicU64>,
    queue: Arc<Mutex<VecDeque<CapturedFrame>>>,
    join_handle: JoinHandle<CaptureThreadExit<S>>,
}

#[derive(Debug)]
struct CaptureThreadExit<S: CaptureBackend> {
    source: S,
    capture_error: Option<PlatformError>,
}

impl<S: CaptureBackend, E: VideoEncoder> VideoRecordingPipeline<S, E> {
    pub fn new(source: S, encoder: E, config: RecordingPipelineConfig) -> Self {
        Self {
            source: Some(source),
            encoder,
            config,
            started_at: None,
            active_capture: None,
        }
    }

    pub fn source_mut(&mut self) -> &mut S {
        self.source
            .as_mut()
            .expect("capture source unavailable while recording is active")
    }

    pub fn encoder_mut(&mut self) -> &mut E {
        &mut self.encoder
    }
}

impl<S: CaptureBackend + Send + 'static, E: VideoEncoder> VideoRecorder
    for VideoRecordingPipeline<S, E>
{
    fn start_recording(&mut self) -> Result<(), AppError> {
        if self.started_at.is_some() || self.active_capture.is_some() {
            return Err(AppError::InvalidState {
                from: crate::app::contract::AppState::RecordingVideo,
                command: crate::app::contract::AppCommandKind::StartRecord,
            });
        }

        let mut source = self.source.take().ok_or(AppError::Encode {
            message: "capture source unavailable".to_string(),
        })?;
        if let Err(error) = source.start(self.config.region) {
            self.source = Some(source);
            return Err(map_platform_error(error));
        }

        let queue_capacity = self.config.queue_capacity.max(1);
        let capture_interval = frame_interval(self.config.fps.max(1));
        let mut initial_queue = VecDeque::with_capacity(queue_capacity);
        match source.next_frame() {
            Ok(Some(frame)) => {
                initial_queue.push_back(frame);
            }
            Ok(None) => {}
            Err(error) => {
                source.stop().ok();
                self.source = Some(source);
                return Err(map_platform_error(error));
            }
        }

        let queue = Arc::new(Mutex::new(initial_queue));
        let stop_flag = Arc::new(AtomicBool::new(false));
        let dropped = Arc::new(AtomicU64::new(0));

        let thread_queue = Arc::clone(&queue);
        let thread_stop = Arc::clone(&stop_flag);
        let thread_dropped = Arc::clone(&dropped);
        let join_handle = thread::spawn(move || {
            capture_loop(
                source,
                thread_queue,
                thread_stop,
                thread_dropped,
                queue_capacity,
                capture_interval,
            )
        });

        self.active_capture = Some(ActiveCaptureSession {
            stop_flag,
            dropped,
            queue,
            join_handle,
        });
        self.started_at = Some(Instant::now());
        Ok(())
    }

    fn stop_recording(&mut self, path: &Path) -> Result<VideoRecordResult, AppError> {
        self.started_at.ok_or(AppError::InvalidState {
            from: crate::app::contract::AppState::Idle,
            command: crate::app::contract::AppCommandKind::StopSession,
        })?;

        let active = self.active_capture.take().ok_or(AppError::InvalidState {
            from: crate::app::contract::AppState::Idle,
            command: crate::app::contract::AppCommandKind::StopSession,
        })?;
        let ActiveCaptureSession {
            stop_flag,
            dropped,
            queue,
            join_handle,
        } = active;
        stop_flag.store(true, Ordering::Relaxed);
        let exit = join_handle.join().map_err(|_| AppError::Encode {
            message: "video capture thread panicked".to_string(),
        })?;
        self.source = Some(exit.source);
        self.started_at = None;
        if let Some(error) = exit.capture_error {
            return Err(map_platform_error(error));
        }

        let dropped = dropped.load(Ordering::Relaxed);
        let mut frames = {
            let guard = queue.lock().map_err(|_| AppError::Encode {
                message: "video capture queue poisoned".to_string(),
            })?;
            guard.iter().cloned().collect::<Vec<_>>()
        };

        if frames.is_empty() {
            return Err(AppError::Encode {
                message: "video capture produced no frames".to_string(),
            });
        }

        if let Some(forced_duration_ms) = self.config.forced_duration_ms {
            align_with_forced_duration(
                &mut frames,
                self.config.fps.max(1),
                forced_duration_ms,
                self.config.queue_capacity.max(1),
            );
        }
        normalize_timestamps(&mut frames, self.config.fps.max(1));
        let output_width = output_dimension(self.config.width, frames[0].width);
        let output_height = output_dimension(self.config.height, frames[0].height);

        self.encoder
            .open(path, output_width, output_height, self.config.fps.max(1))
            .map_err(map_video_encode_error)?;
        for frame in &frames {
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
        if let Some(active) = self.active_capture.take() {
            let ActiveCaptureSession {
                stop_flag,
                join_handle,
                ..
            } = active;
            stop_flag.store(true, Ordering::Relaxed);
            let exit = join_handle.join().map_err(|_| AppError::Encode {
                message: "video capture thread panicked".to_string(),
            })?;
            self.source = Some(exit.source);
            self.started_at = None;
            if let Some(error) = exit.capture_error {
                return Err(map_platform_error(error));
            }
            return Ok(());
        }

        self.started_at = None;
        if let Some(source) = self.source.as_mut() {
            source.stop().map_err(map_platform_error)?;
        }
        Ok(())
    }
}

fn capture_loop<S: CaptureBackend>(
    mut source: S,
    queue: Arc<Mutex<VecDeque<CapturedFrame>>>,
    stop_flag: Arc<AtomicBool>,
    dropped: Arc<AtomicU64>,
    queue_capacity: usize,
    frame_interval: Duration,
) -> CaptureThreadExit<S> {
    let mut capture_error = None;
    let mut next_tick = Instant::now();

    while !stop_flag.load(Ordering::Relaxed) {
        match source.next_frame() {
            Ok(Some(frame)) => {
                let mut guard = queue
                    .lock()
                    .expect("video capture queue lock should not be poisoned");
                if guard.len() >= queue_capacity {
                    guard.pop_front();
                    dropped.fetch_add(1, Ordering::Relaxed);
                }
                guard.push_back(frame);
            }
            Ok(None) => break,
            Err(error) => {
                capture_error = Some(error);
                break;
            }
        }

        next_tick = next_tick + frame_interval;
        let now = Instant::now();
        if now < next_tick {
            thread::sleep(next_tick.saturating_duration_since(now));
        } else {
            next_tick = now;
        }
    }

    if let Err(error) = source.stop() {
        if capture_error.is_none() {
            capture_error = Some(error);
        }
    }

    CaptureThreadExit {
        source,
        capture_error,
    }
}

fn normalize_timestamps(frames: &mut [CapturedFrame], fps: u32) {
    let fps = fps.max(1) as u64;
    for (index, frame) in frames.iter_mut().enumerate() {
        frame.frame_index = index as u64;
        frame.timestamp_ms = (index as u64 * 1_000) / fps;
    }
}

fn align_with_forced_duration(
    frames: &mut Vec<CapturedFrame>,
    fps: u32,
    duration_ms: u64,
    queue_capacity: usize,
) {
    let expected_frames = (((duration_ms as u128 * fps.max(1) as u128) + 999) / 1_000).max(1);
    let expected_frames = (expected_frames as usize).min(queue_capacity.max(1));

    if frames.len() > expected_frames {
        let drop_count = frames.len() - expected_frames;
        frames.drain(0..drop_count);
        return;
    }
    if frames.len() == expected_frames {
        return;
    }

    if let Some(last) = frames.last().cloned() {
        while frames.len() < expected_frames {
            frames.push(last.clone());
        }
    }
}

fn output_dimension(configured: u32, fallback: u32) -> u32 {
    if configured == 0 {
        fallback.max(1)
    } else {
        configured.max(1)
    }
}

fn frame_interval(fps: u32) -> Duration {
    let nanos = (1_000_000_000u64 / fps.max(1) as u64).max(1);
    Duration::from_nanos(nanos)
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
