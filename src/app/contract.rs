use std::io::ErrorKind;
use std::path::PathBuf;

use crate::domain::annotation::AnnotationOp;

pub const CONTRACT_VERSION: &str = "contract_v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Idle,
    Selecting,
    Annotating,
    RecordingVideo,
    RecordingGif,
    Saving,
    Error,
}

pub const ALL_APP_STATES: [AppState; 7] = [
    AppState::Idle,
    AppState::Selecting,
    AppState::Annotating,
    AppState::RecordingVideo,
    AppState::RecordingGif,
    AppState::Saving,
    AppState::Error,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCommandKind {
    StartSelection,
    StartRecord,
    StartGif,
    ApplyAnnotation,
    Undo,
    Redo,
    Cancel,
    Done,
    SaveTo,
    StopSession,
}

pub const ALL_COMMAND_KINDS: [AppCommandKind; 10] = [
    AppCommandKind::StartSelection,
    AppCommandKind::StartRecord,
    AppCommandKind::StartGif,
    AppCommandKind::ApplyAnnotation,
    AppCommandKind::Undo,
    AppCommandKind::Redo,
    AppCommandKind::Cancel,
    AppCommandKind::Done,
    AppCommandKind::SaveTo,
    AppCommandKind::StopSession,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppCommand {
    StartSelection,
    StartRecord,
    StartGif,
    ApplyAnnotation(AnnotationOp),
    Undo,
    Redo,
    Cancel,
    Done,
    SaveTo(PathBuf),
    StopSession,
}

impl AppCommand {
    pub fn kind(&self) -> AppCommandKind {
        match self {
            Self::StartSelection => AppCommandKind::StartSelection,
            Self::StartRecord => AppCommandKind::StartRecord,
            Self::StartGif => AppCommandKind::StartGif,
            Self::ApplyAnnotation(_) => AppCommandKind::ApplyAnnotation,
            Self::Undo => AppCommandKind::Undo,
            Self::Redo => AppCommandKind::Redo,
            Self::Cancel => AppCommandKind::Cancel,
            Self::Done => AppCommandKind::Done,
            Self::SaveTo(_) => AppCommandKind::SaveTo,
            Self::StopSession => AppCommandKind::StopSession,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreviewFrameMeta {
    pub width: u32,
    pub height: u32,
    pub frame_index: u64,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppWarning {
    InvalidState {
        from: AppState,
        command: AppCommandKind,
    },
    ConfigFallback {
        key: &'static str,
        raw_value: String,
        fallback: String,
    },
    QueueBackpressure {
        dropped: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    Platform {
        api: &'static str,
        code: i32,
    },
    Io {
        kind: ErrorKind,
    },
    InvalidState {
        from: AppState,
        command: AppCommandKind,
    },
    Encode {
        message: String,
    },
    Config {
        key: &'static str,
        message: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppErrorCategory {
    Platform,
    Io,
    InvalidState,
    Encode,
    Config,
}

impl AppError {
    pub fn category(&self) -> AppErrorCategory {
        match self {
            Self::Platform { .. } => AppErrorCategory::Platform,
            Self::Io { .. } => AppErrorCategory::Io,
            Self::InvalidState { .. } => AppErrorCategory::InvalidState,
            Self::Encode { .. } => AppErrorCategory::Encode,
            Self::Config { .. } => AppErrorCategory::Config,
        }
    }
}

pub const ALL_ERROR_CATEGORIES: [AppErrorCategory; 5] = [
    AppErrorCategory::Platform,
    AppErrorCategory::Io,
    AppErrorCategory::InvalidState,
    AppErrorCategory::Encode,
    AppErrorCategory::Config,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppEvent {
    StateChanged(AppState),
    PreviewReady(PreviewFrameMeta),
    Saved(PathBuf),
    Warning(AppWarning),
    Error(AppError),
}
