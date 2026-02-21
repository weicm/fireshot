mod dxgi_capture;
mod dxgi_fallback;
mod fake;
mod gdi_capture;
mod interfaces;

pub use dxgi_capture::DxgiCaptureBackend;
pub use dxgi_fallback::DxgiWithGdiFallback;
pub use fake::{
    FakeCaptureBackend, FakeFileFinalizer, FakeHotkeyBackend, FakeMfBackend, FakeWicBackend,
    FakeWindowsPlatform,
};
pub use gdi_capture::GdiCaptureBackend;
pub use interfaces::{
    CaptureBackend, CaptureRegion, CapturedFrame, FileFinalizer, HotkeyBackend, MfBackend,
    NoopCaptureBackend, NoopFileFinalizer, NoopHotkeyBackend, NoopMfBackend, NoopWicBackend,
    NoopWindowsPlatform, PlatformError, WicBackend, WindowsPlatform,
};
