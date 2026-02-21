use crate::app::contract::{AppCommand, AppState, AppWarning};

#[derive(Debug, Clone)]
pub struct AppStateMachine {
    current: AppState,
}

impl Default for AppStateMachine {
    fn default() -> Self {
        Self {
            current: AppState::Idle,
        }
    }
}

impl AppStateMachine {
    pub fn state(&self) -> AppState {
        self.current
    }

    pub fn apply(&mut self, command: &AppCommand) -> Result<AppState, AppWarning> {
        if matches!(command, AppCommand::Cancel) {
            self.current = AppState::Idle;
            return Ok(self.current);
        }

        let next = match (self.current, command) {
            (AppState::Idle, AppCommand::StartSelection) => Some(AppState::Selecting),
            (AppState::Selecting, AppCommand::Done) => Some(AppState::Annotating),
            (AppState::Annotating, AppCommand::ApplyAnnotation(_)) => Some(AppState::Annotating),
            (AppState::Annotating, AppCommand::Undo) => Some(AppState::Annotating),
            (AppState::Annotating, AppCommand::Redo) => Some(AppState::Annotating),
            (AppState::Annotating, AppCommand::Done | AppCommand::SaveTo(_)) => {
                Some(AppState::Saving)
            }
            (AppState::Saving, AppCommand::SaveTo(_)) => Some(AppState::Saving),
            (AppState::Saving, AppCommand::Done | AppCommand::StopSession) => Some(AppState::Idle),
            (AppState::Idle, AppCommand::StartRecord) => Some(AppState::RecordingVideo),
            (AppState::RecordingVideo, AppCommand::Done | AppCommand::StopSession) => {
                Some(AppState::Idle)
            }
            (AppState::Idle, AppCommand::StartGif) => Some(AppState::RecordingGif),
            (AppState::RecordingGif, AppCommand::Done | AppCommand::StopSession) => {
                Some(AppState::Idle)
            }
            _ => None,
        };

        match next {
            Some(state) => {
                self.current = state;
                Ok(self.current)
            }
            None => Err(AppWarning::InvalidState {
                from: self.current,
                command: command.kind(),
            }),
        }
    }
}
