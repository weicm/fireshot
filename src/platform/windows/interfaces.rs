use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformError {
    pub api: &'static str,
    pub code: i32,
    pub message: &'static str,
}

pub trait CaptureBackend {
    fn start(&mut self, region: CaptureRegion) -> Result<(), PlatformError>;
    fn stop(&mut self) -> Result<(), PlatformError>;
    fn is_available(&self) -> bool;
}

pub trait HotkeyBackend {
    fn register(&mut self, action: &'static str, chord: &str) -> Result<(), PlatformError>;
    fn unregister_all(&mut self) -> Result<(), PlatformError>;
}

pub trait FileFinalizer {
    fn finalize(&mut self, path: &Path) -> Result<(), PlatformError>;
}

pub trait WicBackend {
    fn initialize(&mut self) -> Result<(), PlatformError>;
}

pub trait WindowsPlatform {
    type Capture: CaptureBackend;
    type Hotkeys: HotkeyBackend;
    type Finalizer: FileFinalizer;
    type Wic: WicBackend;

    fn capture_backend(&mut self) -> &mut Self::Capture;
    fn hotkey_backend(&mut self) -> &mut Self::Hotkeys;
    fn finalizer(&mut self) -> &mut Self::Finalizer;
    fn wic_backend(&mut self) -> &mut Self::Wic;
}

#[derive(Debug, Default)]
pub struct NoopCaptureBackend {
    started: bool,
}

impl CaptureBackend for NoopCaptureBackend {
    fn start(&mut self, _region: CaptureRegion) -> Result<(), PlatformError> {
        self.started = true;
        Ok(())
    }

    fn stop(&mut self) -> Result<(), PlatformError> {
        self.started = false;
        Ok(())
    }

    fn is_available(&self) -> bool {
        true
    }
}

#[derive(Debug, Default)]
pub struct NoopHotkeyBackend;

impl HotkeyBackend for NoopHotkeyBackend {
    fn register(&mut self, _action: &'static str, _chord: &str) -> Result<(), PlatformError> {
        Ok(())
    }

    fn unregister_all(&mut self) -> Result<(), PlatformError> {
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct NoopFileFinalizer;

impl FileFinalizer for NoopFileFinalizer {
    fn finalize(&mut self, _path: &Path) -> Result<(), PlatformError> {
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct NoopWicBackend;

impl WicBackend for NoopWicBackend {
    fn initialize(&mut self) -> Result<(), PlatformError> {
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct NoopWindowsPlatform {
    capture: NoopCaptureBackend,
    hotkeys: NoopHotkeyBackend,
    finalizer: NoopFileFinalizer,
    wic: NoopWicBackend,
}

impl WindowsPlatform for NoopWindowsPlatform {
    type Capture = NoopCaptureBackend;
    type Hotkeys = NoopHotkeyBackend;
    type Finalizer = NoopFileFinalizer;
    type Wic = NoopWicBackend;

    fn capture_backend(&mut self) -> &mut Self::Capture {
        &mut self.capture
    }

    fn hotkey_backend(&mut self) -> &mut Self::Hotkeys {
        &mut self.hotkeys
    }

    fn finalizer(&mut self) -> &mut Self::Finalizer {
        &mut self.finalizer
    }

    fn wic_backend(&mut self) -> &mut Self::Wic {
        &mut self.wic
    }
}
