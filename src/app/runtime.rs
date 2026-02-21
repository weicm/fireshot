use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::app::contract::{AppCommand, AppError, AppEvent, AppState, AppWarning};
use crate::app::state_machine::AppStateMachine;
use crate::domain::annotation::{AnnotationDocument, AnnotationOp};

pub trait ScreenshotSaver {
    fn save_selection_png(
        &mut self,
        path: &Path,
        annotations: &[AnnotationOp],
    ) -> Result<(), AppError>;
}

#[derive(Debug, Default)]
pub struct NoopScreenshotSaver;

impl ScreenshotSaver for NoopScreenshotSaver {
    fn save_selection_png(
        &mut self,
        _path: &Path,
        _annotations: &[AnnotationOp],
    ) -> Result<(), AppError> {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingArtifactMeta {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub frame_count: u64,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoRecordResult {
    pub path: PathBuf,
    pub dropped: u64,
    pub metadata: RecordingArtifactMeta,
}

pub trait VideoRecorder {
    fn start_recording(&mut self) -> Result<(), AppError>;
    fn stop_recording(&mut self, path: &Path) -> Result<VideoRecordResult, AppError>;
    fn cancel_recording(&mut self) -> Result<(), AppError>;
}

#[derive(Debug, Default)]
pub struct NoopVideoRecorder;

impl VideoRecorder for NoopVideoRecorder {
    fn start_recording(&mut self) -> Result<(), AppError> {
        Ok(())
    }

    fn stop_recording(&mut self, path: &Path) -> Result<VideoRecordResult, AppError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| AppError::Io { kind: error.kind() })?;
            }
        }
        std::fs::write(path, b"NOOP-MP4").map_err(|error| AppError::Io { kind: error.kind() })?;
        Ok(VideoRecordResult {
            path: path.to_path_buf(),
            dropped: 0,
            metadata: RecordingArtifactMeta {
                width: 0,
                height: 0,
                fps: 0,
                frame_count: 0,
                duration_ms: 0,
            },
        })
    }

    fn cancel_recording(&mut self) -> Result<(), AppError> {
        Ok(())
    }
}

pub struct AppRuntime {
    state_machine: AppStateMachine,
    annotations: AnnotationDocument,
    screenshot_saver: Box<dyn ScreenshotSaver>,
    video_recorder: Box<dyn VideoRecorder>,
    record_output_dir: PathBuf,
    run_id: String,
    record_counter: u64,
    last_record_result: Option<VideoRecordResult>,
}

impl Default for AppRuntime {
    fn default() -> Self {
        let run_id = std::env::var("FIRESHOT_REPORT_RUN_ID").unwrap_or_else(|_| {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs())
                .unwrap_or(0);
            format!("local-{timestamp}")
        });
        Self {
            state_machine: AppStateMachine::default(),
            annotations: AnnotationDocument::default(),
            screenshot_saver: Box::new(NoopScreenshotSaver),
            video_recorder: Box::new(NoopVideoRecorder),
            record_output_dir: PathBuf::from("captures"),
            run_id,
            record_counter: 0,
            last_record_result: None,
        }
    }
}

impl AppRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_screenshot_saver(screenshot_saver: Box<dyn ScreenshotSaver>) -> Self {
        Self {
            state_machine: AppStateMachine::default(),
            annotations: AnnotationDocument::default(),
            screenshot_saver,
            video_recorder: Box::new(NoopVideoRecorder),
            record_output_dir: PathBuf::from("captures"),
            run_id: std::env::var("FIRESHOT_REPORT_RUN_ID").unwrap_or_else(|_| "local".to_string()),
            record_counter: 0,
            last_record_result: None,
        }
    }

    pub fn with_video_recorder(video_recorder: Box<dyn VideoRecorder>) -> Self {
        Self {
            state_machine: AppStateMachine::default(),
            annotations: AnnotationDocument::default(),
            screenshot_saver: Box::new(NoopScreenshotSaver),
            video_recorder,
            record_output_dir: PathBuf::from("captures"),
            run_id: std::env::var("FIRESHOT_REPORT_RUN_ID").unwrap_or_else(|_| "local".to_string()),
            record_counter: 0,
            last_record_result: None,
        }
    }

    pub fn with_ports(
        screenshot_saver: Box<dyn ScreenshotSaver>,
        video_recorder: Box<dyn VideoRecorder>,
        record_output_dir: PathBuf,
    ) -> Self {
        Self {
            state_machine: AppStateMachine::default(),
            annotations: AnnotationDocument::default(),
            screenshot_saver,
            video_recorder,
            record_output_dir,
            run_id: std::env::var("FIRESHOT_REPORT_RUN_ID").unwrap_or_else(|_| "local".to_string()),
            record_counter: 0,
            last_record_result: None,
        }
    }

    pub fn state(&self) -> crate::app::contract::AppState {
        self.state_machine.state()
    }

    pub fn annotation_count(&self) -> usize {
        self.annotations.len()
    }

    pub fn annotations(&self) -> &[AnnotationOp] {
        self.annotations.operations()
    }

    pub fn last_record_result(&self) -> Option<&VideoRecordResult> {
        self.last_record_result.as_ref()
    }

    pub fn dispatch(&mut self, command: AppCommand) -> Result<Vec<AppEvent>, AppError> {
        let previous_state = self.state_machine.state();
        let next_state = match self.state_machine.apply(&command) {
            Ok(state) => state,
            Err(warning) => return Ok(vec![AppEvent::Warning(warning)]),
        };

        let mut events = vec![AppEvent::StateChanged(next_state)];
        match command {
            AppCommand::StartSelection | AppCommand::Cancel => {
                if matches!(previous_state, AppState::RecordingVideo) {
                    if let Err(error) = self.video_recorder.cancel_recording() {
                        events.push(AppEvent::Error(error));
                    }
                }
                self.annotations.clear();
            }
            AppCommand::ApplyAnnotation(op) => {
                if let Err(error) = self.annotations.apply(op) {
                    events.push(AppEvent::Error(AppError::Encode {
                        message: format!("invalid annotation operation: {error:?}"),
                    }));
                }
            }
            AppCommand::Undo => {
                self.annotations.undo();
            }
            AppCommand::Redo => {
                self.annotations.redo();
            }
            AppCommand::SaveTo(path) => {
                match self
                    .screenshot_saver
                    .save_selection_png(path.as_path(), self.annotations.operations())
                {
                    Ok(()) => {
                        events.push(AppEvent::Saved(path));
                        self.annotations.clear();
                        let idle_state = self
                            .state_machine
                            .apply(&AppCommand::StopSession)
                            .map_err(|warning| AppError::InvalidState {
                                from: invalid_state_from_warning(warning),
                                command: AppCommand::StopSession.kind(),
                            })?;
                        events.push(AppEvent::StateChanged(idle_state));
                    }
                    Err(error) => {
                        events.push(AppEvent::Error(error));
                        let idle_state =
                            self.state_machine
                                .apply(&AppCommand::Cancel)
                                .map_err(|warning| AppError::InvalidState {
                                    from: invalid_state_from_warning(warning),
                                    command: AppCommand::Cancel.kind(),
                                })?;
                        events.push(AppEvent::StateChanged(idle_state));
                    }
                }
            }
            AppCommand::StartRecord => {
                if let Err(error) = self.video_recorder.start_recording() {
                    events.push(AppEvent::Error(error));
                    let idle_state =
                        self.state_machine
                            .apply(&AppCommand::Cancel)
                            .map_err(|warning| AppError::InvalidState {
                                from: invalid_state_from_warning(warning),
                                command: AppCommand::Cancel.kind(),
                            })?;
                    events.push(AppEvent::StateChanged(idle_state));
                }
            }
            AppCommand::StopSession | AppCommand::Done => {
                if matches!(previous_state, AppState::RecordingVideo) {
                    let path = self.next_record_output_path();
                    match self.video_recorder.stop_recording(path.as_path()) {
                        Ok(result) => {
                            if result.dropped > 0 {
                                events.push(AppEvent::Warning(AppWarning::QueueBackpressure {
                                    dropped: result.dropped,
                                }));
                            }
                            events.push(AppEvent::Saved(result.path.clone()));
                            self.last_record_result = Some(result);
                        }
                        Err(error) => events.push(AppEvent::Error(error)),
                    }
                }
            }
            AppCommand::StartGif => {}
        }

        Ok(events)
    }

    fn next_record_output_path(&mut self) -> PathBuf {
        self.record_counter += 1;
        self.record_output_dir.join(format!(
            "record-{}-{:04}.mp4",
            self.run_id, self.record_counter
        ))
    }
}

fn invalid_state_from_warning(warning: AppWarning) -> AppState {
    match warning {
        AppWarning::InvalidState { from, .. } => from,
        _ => AppState::Error,
    }
}
