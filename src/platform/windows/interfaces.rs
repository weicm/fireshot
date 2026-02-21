use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub frame_index: u64,
    pub timestamp_ms: u64,
    pub pixels: Vec<u8>,
}

impl CapturedFrame {
    pub fn solid_color(
        width: u32,
        height: u32,
        frame_index: u64,
        timestamp_ms: u64,
        rgba: [u8; 4],
    ) -> Self {
        let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
        let count = width as usize * height as usize;
        for _ in 0..count {
            pixels.extend_from_slice(&rgba);
        }
        Self {
            width,
            height,
            frame_index,
            timestamp_ms,
            pixels,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformError {
    pub api: &'static str,
    pub code: i32,
    pub message: &'static str,
}

pub trait CaptureBackend {
    fn start(&mut self, region: CaptureRegion) -> Result<(), PlatformError>;
    fn next_frame(&mut self) -> Result<Option<CapturedFrame>, PlatformError>;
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

pub trait MfBackend {
    fn initialize(&mut self) -> Result<(), PlatformError>;
}

pub trait WindowsPlatform {
    type Capture: CaptureBackend;
    type Hotkeys: HotkeyBackend;
    type Finalizer: FileFinalizer;
    type Wic: WicBackend;
    type Mf: MfBackend;

    fn capture_backend(&mut self) -> &mut Self::Capture;
    fn hotkey_backend(&mut self) -> &mut Self::Hotkeys;
    fn finalizer(&mut self) -> &mut Self::Finalizer;
    fn wic_backend(&mut self) -> &mut Self::Wic;
    fn mf_backend(&mut self) -> &mut Self::Mf;
}

#[derive(Debug, Default)]
pub struct NoopCaptureBackend {
    started: bool,
    frame_index: u64,
    width: u32,
    height: u32,
}

impl CaptureBackend for NoopCaptureBackend {
    fn start(&mut self, region: CaptureRegion) -> Result<(), PlatformError> {
        self.started = true;
        self.frame_index = 0;
        self.width = region.width.max(1);
        self.height = region.height.max(1);
        Ok(())
    }

    fn next_frame(&mut self) -> Result<Option<CapturedFrame>, PlatformError> {
        if !self.started {
            return Err(PlatformError {
                api: "CaptureNextFrame",
                code: -11,
                message: "capture backend not started",
            });
        }
        let frame = CapturedFrame::solid_color(
            self.width.max(1),
            self.height.max(1),
            self.frame_index,
            self.frame_index * 33,
            [66, 135, 245, 255],
        );
        self.frame_index += 1;
        Ok(Some(frame))
    }

    fn stop(&mut self) -> Result<(), PlatformError> {
        self.started = false;
        self.frame_index = 0;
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
pub struct NoopMfBackend;

impl MfBackend for NoopMfBackend {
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
    mf: NoopMfBackend,
}

impl WindowsPlatform for NoopWindowsPlatform {
    type Capture = NoopCaptureBackend;
    type Hotkeys = NoopHotkeyBackend;
    type Finalizer = NoopFileFinalizer;
    type Wic = NoopWicBackend;
    type Mf = NoopMfBackend;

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

    fn mf_backend(&mut self) -> &mut Self::Mf {
        &mut self.mf
    }
}
