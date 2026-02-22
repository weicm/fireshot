use std::path::{Path, PathBuf};

use crate::app::contract::AppError;
use crate::infra::recovery::{recover_temp_artifacts, RecoveryRecord};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupRecoveryCoordinator {
    workspace: PathBuf,
}

impl StartupRecoveryCoordinator {
    pub fn new(workspace: PathBuf) -> Self {
        Self { workspace }
    }

    pub fn workspace(&self) -> &Path {
        self.workspace.as_path()
    }

    pub fn recover(&self, run_id: &str) -> Result<RecoveryRecord, AppError> {
        recover_temp_artifacts(self.workspace.as_path(), run_id)
            .map_err(|error| AppError::Io { kind: error.kind() })
    }
}
