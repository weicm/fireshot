use std::path::{Path, PathBuf};

use crate::app::contract::{AppCommand, AppError, AppEvent, AppState, AppWarning};
use crate::app::runtime::{AppRuntime, ScreenshotSaver};
use crate::domain::annotation::AnnotationOp;
use crate::infra::gif_encoder::MinimalGifEncoder;
use crate::infra::gif_recording_pipeline::{GifRecordingPipeline, GifRecordingPipelineConfig};
use crate::infra::image_encoder_wic::{PngEncodeError, PngEncoder, RgbaFrame, WicPngEncoder};
use crate::infra::video_encoder_avi::AviVideoEncoder;
use crate::infra::video_recording_pipeline::{RecordingPipelineConfig, VideoRecordingPipeline};
use crate::platform::windows::{
    CaptureBackend, CaptureRegion, DesktopAction, DesktopActionFeedback, DesktopActionHandler,
    DxgiCaptureBackend, DxgiWithGdiFallback, GdiCaptureBackend, NoopFileFinalizer, NoopWicBackend,
    PlatformError, WindowsAppHost,
};

const DEFAULT_CAPTURE_DIR: &str = "captures";

pub fn run_desktop() -> Result<(), PlatformError> {
    let capture_dir = capture_output_dir();
    std::fs::create_dir_all(capture_dir.as_path()).map_err(|error| PlatformError {
        api: "CreateCaptureOutputDir",
        code: error.raw_os_error().unwrap_or(-1),
        message: "failed to prepare capture output directory",
    })?;

    let controller = DesktopRuntimeController::new(capture_dir);
    WindowsAppHost::new("Fireshot", Box::new(controller)).run()
}

struct DesktopRuntimeController {
    runtime: AppRuntime,
    capture_dir: PathBuf,
    selection_counter: u64,
}

impl DesktopRuntimeController {
    fn new(capture_dir: PathBuf) -> Self {
        let screenshot_saver = Box::new(SelectionScreenshotSaver::default());

        let video_source =
            DxgiWithGdiFallback::new(DxgiCaptureBackend::default(), GdiCaptureBackend::default());
        let video_encoder = AviVideoEncoder::new(NoopFileFinalizer::default());
        let video_recorder = Box::new(VideoRecordingPipeline::new(
            video_source,
            video_encoder,
            RecordingPipelineConfig {
                region: CaptureRegion {
                    x: 0,
                    y: 0,
                    width: 0,
                    height: 0,
                },
                width: 0,
                height: 0,
                fps: 24,
                queue_capacity: 180,
                forced_duration_ms: None,
            },
        ));

        let gif_source =
            DxgiWithGdiFallback::new(DxgiCaptureBackend::default(), GdiCaptureBackend::default());
        let gif_encoder = MinimalGifEncoder::default();
        let gif_recorder = Box::new(GifRecordingPipeline::new(
            gif_source,
            gif_encoder,
            GifRecordingPipelineConfig {
                region: CaptureRegion {
                    x: 0,
                    y: 0,
                    width: 0,
                    height: 0,
                },
                width: 0,
                height: 0,
                fps: 12,
                capture_fps: 24,
                queue_capacity: 96,
                forced_duration_ms: None,
            },
        ));

        let runtime = AppRuntime::with_ports_and_gif_with_record_ext(
            screenshot_saver,
            video_recorder,
            gif_recorder,
            capture_dir.clone(),
            "avi",
        );

        Self {
            runtime,
            capture_dir,
            selection_counter: 0,
        }
    }

    fn handle_selection(&mut self) -> DesktopActionFeedback {
        if self.runtime.state() != AppState::Idle {
            return DesktopActionFeedback::Continue {
                status: format!("Cannot start Selection from {:?}", self.runtime.state()),
                is_error: true,
            };
        }

        let mut all_events = Vec::new();
        if let Err(message) = self.dispatch_collect(AppCommand::StartSelection, &mut all_events) {
            return DesktopActionFeedback::Continue {
                status: message,
                is_error: true,
            };
        }
        if let Err(message) = self.dispatch_collect(AppCommand::Done, &mut all_events) {
            return DesktopActionFeedback::Continue {
                status: message,
                is_error: true,
            };
        }
        let output_path = self.next_selection_path();
        if let Err(message) =
            self.dispatch_collect(AppCommand::SaveTo(output_path), &mut all_events)
        {
            return DesktopActionFeedback::Continue {
                status: message,
                is_error: true,
            };
        }

        let summary = summarize_events(&all_events);
        DesktopActionFeedback::Continue {
            status: summary.status,
            is_error: summary.has_error,
        }
    }

    fn handle_record_toggle(&mut self) -> DesktopActionFeedback {
        match self.runtime.state() {
            AppState::Idle => self.handle_single_command(AppCommand::StartRecord),
            AppState::RecordingVideo => self.handle_single_command(AppCommand::StopSession),
            state => DesktopActionFeedback::Continue {
                status: format!("Record unavailable from {:?}", state),
                is_error: true,
            },
        }
    }

    fn handle_gif_toggle(&mut self) -> DesktopActionFeedback {
        match self.runtime.state() {
            AppState::Idle => self.handle_single_command(AppCommand::StartGif),
            AppState::RecordingGif => self.handle_single_command(AppCommand::StopSession),
            state => DesktopActionFeedback::Continue {
                status: format!("Record GIF unavailable from {:?}", state),
                is_error: true,
            },
        }
    }

    fn handle_exit(&mut self) -> DesktopActionFeedback {
        let status = match self.runtime.state() {
            AppState::RecordingVideo | AppState::RecordingGif => {
                let summary = summarize_events(
                    &self
                        .runtime
                        .dispatch(AppCommand::Cancel)
                        .unwrap_or_else(|error| vec![AppEvent::Error(error)]),
                );
                if summary.has_error {
                    format!("Exit with session cleanup warnings: {}", summary.status)
                } else {
                    "Exiting and stopping active session".to_string()
                }
            }
            _ => "Exiting".to_string(),
        };
        DesktopActionFeedback::Exit { status }
    }

    fn handle_single_command(&mut self, command: AppCommand) -> DesktopActionFeedback {
        let events = self
            .runtime
            .dispatch(command)
            .unwrap_or_else(|error| vec![AppEvent::Error(error)]);
        let summary = summarize_events(&events);
        DesktopActionFeedback::Continue {
            status: summary.status,
            is_error: summary.has_error,
        }
    }

    fn dispatch_collect(
        &mut self,
        command: AppCommand,
        collector: &mut Vec<AppEvent>,
    ) -> Result<(), String> {
        match self.runtime.dispatch(command) {
            Ok(events) => {
                collector.extend(events);
                Ok(())
            }
            Err(error) => Err(format!("Command failed: {}", format_app_error(&error))),
        }
    }

    fn next_selection_path(&mut self) -> PathBuf {
        self.selection_counter += 1;
        self.capture_dir
            .join(format!("selection-{:04}.png", self.selection_counter))
    }
}

impl DesktopActionHandler for DesktopRuntimeController {
    fn handle_action(&mut self, action: DesktopAction) -> DesktopActionFeedback {
        match action {
            DesktopAction::StartSelection => self.handle_selection(),
            DesktopAction::StartRecord => self.handle_record_toggle(),
            DesktopAction::StartGif => self.handle_gif_toggle(),
            DesktopAction::Exit => self.handle_exit(),
        }
    }
}

#[derive(Debug)]
struct SelectionScreenshotSaver {
    source: DxgiWithGdiFallback<DxgiCaptureBackend, GdiCaptureBackend>,
    encoder: WicPngEncoder<NoopWicBackend>,
    region: CaptureRegion,
}

impl Default for SelectionScreenshotSaver {
    fn default() -> Self {
        Self {
            source: DxgiWithGdiFallback::new(
                DxgiCaptureBackend::default(),
                GdiCaptureBackend::default(),
            ),
            encoder: WicPngEncoder::new(NoopWicBackend::default()),
            region: CaptureRegion {
                x: 0,
                y: 0,
                width: 0,
                height: 0,
            },
        }
    }
}

impl ScreenshotSaver for SelectionScreenshotSaver {
    fn save_selection_png(
        &mut self,
        path: &Path,
        _annotations: &[AnnotationOp],
    ) -> Result<(), AppError> {
        self.source.start(self.region).map_err(map_platform_error)?;
        let frame = self
            .source
            .next_frame()
            .map_err(map_platform_error)?
            .ok_or(AppError::Encode {
                message: "capture returned no frame".to_string(),
            })?;
        self.source.stop().map_err(map_platform_error)?;

        let rgba = RgbaFrame::new(frame.width, frame.height, frame.pixels);
        self.encoder
            .save_png(&rgba, path)
            .map_err(map_png_encode_error)?;
        Ok(())
    }
}

struct EventSummary {
    status: String,
    has_error: bool,
}

fn summarize_events(events: &[AppEvent]) -> EventSummary {
    let mut latest_state = None;
    let mut saved_path = None;
    let mut warnings = Vec::new();
    let mut errors = Vec::new();

    for event in events {
        match event {
            AppEvent::StateChanged(state) => latest_state = Some(*state),
            AppEvent::Saved(path) => saved_path = Some(path.clone()),
            AppEvent::Warning(warning) => warnings.push(format_warning(warning)),
            AppEvent::Error(error) => errors.push(format_app_error(error)),
            AppEvent::PreviewReady(_) => {}
        }
    }

    if let Some(error) = errors.first() {
        return EventSummary {
            status: error.clone(),
            has_error: true,
        };
    }

    let mut parts = Vec::new();
    if let Some(path) = saved_path {
        parts.push(format!("Saved: {}", path.display()));
    }
    if let Some(state) = latest_state {
        parts.push(format!("State: {:?}", state));
    }
    if !warnings.is_empty() {
        parts.push(format!("Warnings: {}", warnings.join(" | ")));
    }
    if parts.is_empty() {
        parts.push("Ready".to_string());
    }

    EventSummary {
        status: parts.join(" ; "),
        has_error: false,
    }
}

fn capture_output_dir() -> PathBuf {
    std::env::var("FIRESHOT_CAPTURE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(DEFAULT_CAPTURE_DIR))
}

fn format_warning(warning: &AppWarning) -> String {
    match warning {
        AppWarning::InvalidState { from, command } => {
            format!("InvalidState from {:?} by {:?}", from, command)
        }
        AppWarning::ConfigFallback {
            key,
            raw_value,
            fallback,
        } => format!("ConfigFallback {key}: {raw_value} -> {fallback}"),
        AppWarning::QueueBackpressure { dropped } => {
            format!("QueueBackpressure dropped={dropped}")
        }
    }
}

fn format_app_error(error: &AppError) -> String {
    match error {
        AppError::Platform { api, code } => format!("Platform error: api={api} code={code}"),
        AppError::Io { kind } => format!("I/O error: {kind:?}"),
        AppError::InvalidState { from, command } => {
            format!("InvalidState from {:?} by {:?}", from, command)
        }
        AppError::Encode { message } => format!("Encode error: {message}"),
        AppError::Config { key, message } => format!("Config error {key}: {message}"),
    }
}

fn map_platform_error(error: PlatformError) -> AppError {
    AppError::Platform {
        api: error.api,
        code: error.code,
    }
}

fn map_png_encode_error(error: PngEncodeError) -> AppError {
    match error {
        PngEncodeError::Io { kind } => AppError::Io { kind },
        PngEncodeError::Platform { api, code, .. } => AppError::Platform { api, code },
        other => AppError::Encode {
            message: format!("png encode error: {other:?}"),
        },
    }
}
