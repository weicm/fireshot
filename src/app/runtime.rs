use std::path::Path;

use crate::app::contract::{AppCommand, AppError, AppEvent, AppState};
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

pub struct AppRuntime {
    state_machine: AppStateMachine,
    annotations: AnnotationDocument,
    screenshot_saver: Box<dyn ScreenshotSaver>,
}

impl Default for AppRuntime {
    fn default() -> Self {
        Self {
            state_machine: AppStateMachine::default(),
            annotations: AnnotationDocument::default(),
            screenshot_saver: Box::new(NoopScreenshotSaver),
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

    pub fn dispatch(&mut self, command: AppCommand) -> Result<Vec<AppEvent>, AppError> {
        let next_state = match self.state_machine.apply(&command) {
            Ok(state) => state,
            Err(warning) => return Ok(vec![AppEvent::Warning(warning)]),
        };

        let mut events = vec![AppEvent::StateChanged(next_state)];
        match command {
            AppCommand::StartSelection | AppCommand::Cancel => {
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
                                from: match warning {
                                    crate::app::contract::AppWarning::InvalidState {
                                        from, ..
                                    } => from,
                                    _ => AppState::Error,
                                },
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
                                    from: match warning {
                                        crate::app::contract::AppWarning::InvalidState {
                                            from,
                                            ..
                                        } => from,
                                        _ => AppState::Error,
                                    },
                                    command: AppCommand::Cancel.kind(),
                                })?;
                        events.push(AppEvent::StateChanged(idle_state));
                    }
                }
            }
            AppCommand::Done
            | AppCommand::StartRecord
            | AppCommand::StartGif
            | AppCommand::StopSession => {}
        }

        Ok(events)
    }
}
