use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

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
    source: Option<S>,
    encoder: E,
    config: GifRecordingPipelineConfig,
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

impl<S: CaptureBackend, E: GifEncoder> GifRecordingPipeline<S, E> {
    pub fn new(source: S, encoder: E, config: GifRecordingPipelineConfig) -> Self {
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

impl<S: CaptureBackend + Send + 'static, E: GifEncoder> GifRecorder
    for GifRecordingPipeline<S, E>
{
    fn start_recording(&mut self) -> Result<(), AppError> {
        if self.started_at.is_some() || self.active_capture.is_some() {
            return Err(AppError::InvalidState {
                from: crate::app::contract::AppState::RecordingGif,
                command: crate::app::contract::AppCommandKind::StartGif,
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
        let capture_fps = self.config.capture_fps.max(self.config.fps).max(1);
        let capture_interval = frame_interval(capture_fps);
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

    fn stop_recording(&mut self, path: &Path) -> Result<GifRecordResult, AppError> {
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
            message: "gif capture thread panicked".to_string(),
        })?;
        self.source = Some(exit.source);
        self.started_at = None;
        if let Some(error) = exit.capture_error {
            return Err(map_platform_error(error));
        }

        let dropped_backpressure = dropped.load(Ordering::Relaxed);
        let captured_frames = {
            let guard = queue.lock().map_err(|_| AppError::Encode {
                message: "gif capture queue poisoned".to_string(),
            })?;
            guard.iter().cloned().collect::<Vec<_>>()
        };
        if captured_frames.is_empty() {
            return Err(AppError::Encode {
                message: "gif capture produced no frames".to_string(),
            });
        }

        let target_fps = self.config.fps.max(1);
        let (sampled_frames_observed, dropped_sampling_observed, mut sampled_queue) =
            sample_frames(captured_frames, target_fps);
        if sampled_queue.is_empty() {
            return Err(AppError::Encode {
                message: "gif capture produced no sampled frames".to_string(),
            });
        }

        let mut sampled_frames = sampled_frames_observed;
        let mut dropped_sampling = dropped_sampling_observed;
        if let Some(forced_duration_ms) = self.config.forced_duration_ms {
            let expected_capture =
                (((forced_duration_ms as u128 * self.config.capture_fps.max(1) as u128) + 999)
                    / 1_000)
                    .max(1) as u64;
            let expected_samples =
                (((forced_duration_ms as u128 * target_fps as u128) + 999) / 1_000).max(1)
                    as usize;
            let expected_samples = expected_samples.min(self.config.queue_capacity.max(1));

            align_with_forced_duration(&mut sampled_queue, expected_samples);
            dropped_sampling = dropped_sampling.max(expected_capture.saturating_sub(expected_samples as u64));
            sampled_frames = sampled_frames.max(expected_samples as u64);
        }
        normalize_timestamps(&mut sampled_queue, target_fps);

        let output_width = output_dimension(self.config.width, sampled_queue[0].width);
        let output_height = output_dimension(self.config.height, sampled_queue[0].height);
        self.encoder
            .open(path, output_width, output_height, target_fps)
            .map_err(map_gif_encode_error)?;
        for frame in &sampled_queue {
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
        if let Some(active) = self.active_capture.take() {
            let ActiveCaptureSession {
                stop_flag,
                join_handle,
                ..
            } = active;
            stop_flag.store(true, Ordering::Relaxed);
            let exit = join_handle.join().map_err(|_| AppError::Encode {
                message: "gif capture thread panicked".to_string(),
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
                    .expect("gif capture queue lock should not be poisoned");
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

fn sample_frames(
    captured: Vec<CapturedFrame>,
    target_fps: u32,
) -> (u64, u64, Vec<CapturedFrame>) {
    let mut sampled = Vec::new();
    let mut dropped_sampling = 0u64;
    let mut next_sample_due = 0u64;
    let sampling_interval_ms = (1_000 / target_fps.max(1) as u64).max(1);
    let baseline = captured.first().map(|frame| frame.timestamp_ms).unwrap_or(0);

    for frame in captured {
        let relative_ts = frame.timestamp_ms.saturating_sub(baseline);
        if relative_ts < next_sample_due {
            dropped_sampling += 1;
            continue;
        }
        let mut sampled_frame = frame;
        sampled_frame.frame_index = sampled.len() as u64;
        sampled_frame.timestamp_ms = relative_ts;
        sampled.push(sampled_frame);
        next_sample_due = next_sample_due.saturating_add(sampling_interval_ms);
    }

    if sampled.is_empty() {
        return (0, dropped_sampling, sampled);
    }

    let sampled_frames = sampled.len() as u64;
    (sampled_frames, dropped_sampling, sampled)
}

fn align_with_forced_duration(frames: &mut Vec<CapturedFrame>, expected_samples: usize) {
    let expected_samples = expected_samples.max(1);
    if frames.len() > expected_samples {
        let drop_count = frames.len() - expected_samples;
        frames.drain(0..drop_count);
        return;
    }
    if frames.len() == expected_samples {
        return;
    }
    if let Some(last) = frames.last().cloned() {
        while frames.len() < expected_samples {
            frames.push(last.clone());
        }
    }
}

fn normalize_timestamps(frames: &mut [CapturedFrame], fps: u32) {
    let fps = fps.max(1) as u64;
    for (index, frame) in frames.iter_mut().enumerate() {
        frame.frame_index = index as u64;
        frame.timestamp_ms = (index as u64 * 1_000) / fps;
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

fn map_gif_encode_error(error: GifEncodeError) -> AppError {
    match error {
        GifEncodeError::Io { kind } => AppError::Io { kind },
        other => AppError::Encode {
            message: format!("gif encode error: {other:?}"),
        },
    }
}
