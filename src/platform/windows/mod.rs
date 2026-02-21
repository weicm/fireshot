mod fake;
mod interfaces;

pub use fake::{FakeCaptureBackend, FakeFileFinalizer, FakeHotkeyBackend, FakeWindowsPlatform};
pub use interfaces::{
    CaptureBackend, CaptureRegion, FileFinalizer, HotkeyBackend, NoopCaptureBackend,
    NoopFileFinalizer, NoopHotkeyBackend, NoopWindowsPlatform, PlatformError, WindowsPlatform,
};
