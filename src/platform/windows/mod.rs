mod interfaces;

pub use interfaces::{
    CaptureBackend, CaptureRegion, FileFinalizer, HotkeyBackend, NoopCaptureBackend,
    NoopFileFinalizer, NoopHotkeyBackend, NoopWindowsPlatform, PlatformError, WindowsPlatform,
};
