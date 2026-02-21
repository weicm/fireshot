use crate::app::contract::{AppCommand, AppError, AppEvent};
use crate::app::state_machine::AppStateMachine;

#[derive(Debug, Default)]
pub struct AppRuntime {
    state_machine: AppStateMachine,
}

impl AppRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> crate::app::contract::AppState {
        self.state_machine.state()
    }

    pub fn dispatch(&mut self, command: AppCommand) -> Result<Vec<AppEvent>, AppError> {
        let next_state = match self.state_machine.apply(&command) {
            Ok(state) => state,
            Err(warning) => return Ok(vec![AppEvent::Warning(warning)]),
        };

        let mut events = vec![AppEvent::StateChanged(next_state)];
        if let AppCommand::SaveTo(path) = command {
            events.push(AppEvent::Saved(path));
        }

        Ok(events)
    }
}
