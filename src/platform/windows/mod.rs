mod fake;
mod interfaces;

pub use fake::{
    FakeCaptureBackend, FakeFileFinalizer, FakeHotkeyBackend, FakeWicBackend, FakeWindowsPlatform,
};
pub use interfaces::{
    CaptureBackend, CaptureRegion, FileFinalizer, HotkeyBackend, NoopCaptureBackend,
    NoopFileFinalizer, NoopHotkeyBackend, NoopWicBackend, NoopWindowsPlatform, PlatformError,
    WicBackend, WindowsPlatform,
};
