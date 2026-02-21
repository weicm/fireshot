use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::platform::windows::interfaces::{
    CaptureBackend, CaptureRegion, CapturedFrame, FileFinalizer, HotkeyBackend, MfBackend,
    PlatformError, WicBackend, WindowsPlatform,
};

#[derive(Debug, Default)]
pub struct FakeCaptureBackend {
    available: bool,
    active: bool,
    frame_index: u64,
    width: u32,
    height: u32,
    pub start_calls: u32,
    pub next_frame_calls: u32,
    pub stop_calls: u32,
    start_failure: Option<PlatformError>,
    next_frame_failure: Option<PlatformError>,
    next_frame_failure_after: Option<u64>,
    stop_failure: Option<PlatformError>,
}

impl FakeCaptureBackend {
    pub fn set_available(&mut self, available: bool) {
        self.available = available;
    }

    pub fn inject_start_failure(&mut self, error: PlatformError) {
        self.start_failure = Some(error);
    }

    pub fn inject_next_frame_failure(&mut self, error: PlatformError) {
        self.next_frame_failure = Some(error);
        self.next_frame_failure_after = None;
    }

    pub fn inject_next_frame_failure_after(&mut self, frame_index: u64, error: PlatformError) {
        self.next_frame_failure = Some(error);
        self.next_frame_failure_after = Some(frame_index);
    }

    pub fn inject_stop_failure(&mut self, error: PlatformError) {
        self.stop_failure = Some(error);
    }

    pub fn set_frame_size(&mut self, width: u32, height: u32) {
        self.width = width.max(1);
        self.height = height.max(1);
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl CaptureBackend for FakeCaptureBackend {
    fn start(&mut self, region: CaptureRegion) -> Result<(), PlatformError> {
        self.start_calls += 1;
        if let Some(error) = self.start_failure.clone() {
            return Err(error);
        }
        if !self.available {
            return Err(PlatformError {
                api: "CaptureStart",
                code: -10,
                message: "capture backend unavailable",
            });
        }
        self.active = true;
        self.frame_index = 0;
        self.width = region.width.max(1);
        self.height = region.height.max(1);
        Ok(())
    }

    fn next_frame(&mut self) -> Result<Option<CapturedFrame>, PlatformError> {
        self.next_frame_calls += 1;
        if !self.active {
            return Err(PlatformError {
                api: "CaptureNextFrame",
                code: -11,
                message: "capture backend not started",
            });
        }
        if let Some(error) = self.next_frame_failure.clone() {
            if self
                .next_frame_failure_after
                .map(|target| self.frame_index >= target)
                .unwrap_or(true)
            {
                return Err(error);
            }
        }

        let frame = CapturedFrame::solid_color(
            self.width.max(1),
            self.height.max(1),
            self.frame_index,
            self.frame_index * 33,
            [200, 80, 80, 255],
        );
        self.frame_index += 1;
        Ok(Some(frame))
    }

    fn stop(&mut self) -> Result<(), PlatformError> {
        self.stop_calls += 1;
        if let Some(error) = self.stop_failure.clone() {
            return Err(error);
        }
        self.active = false;
        self.frame_index = 0;
        Ok(())
    }

    fn is_available(&self) -> bool {
        self.available
    }
}

#[derive(Debug, Default)]
pub struct FakeHotkeyBackend {
    registered: HashMap<String, &'static str>,
    register_failure: Option<PlatformError>,
    unregister_failure: Option<PlatformError>,
}

impl FakeHotkeyBackend {
    pub fn inject_register_failure(&mut self, error: PlatformError) {
        self.register_failure = Some(error);
    }

    pub fn inject_unregister_failure(&mut self, error: PlatformError) {
        self.unregister_failure = Some(error);
    }

    pub fn registered_count(&self) -> usize {
        self.registered.len()
    }
}

impl HotkeyBackend for FakeHotkeyBackend {
    fn register(&mut self, action: &'static str, chord: &str) -> Result<(), PlatformError> {
        if let Some(error) = self.register_failure.clone() {
            return Err(error);
        }

        if let Some(existing_action) = self.registered.get(chord) {
            if existing_action != &action {
                return Err(PlatformError {
                    api: "RegisterHotKey",
                    code: 409,
                    message: "hotkey conflict",
                });
            }
        }

        self.registered.insert(chord.to_string(), action);
        Ok(())
    }

    fn unregister_all(&mut self) -> Result<(), PlatformError> {
        if let Some(error) = self.unregister_failure.clone() {
            return Err(error);
        }
        self.registered.clear();
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct FakeFileFinalizer {
    finalized_paths: Vec<PathBuf>,
    finalize_failure: Option<PlatformError>,
}

impl FakeFileFinalizer {
    pub fn inject_finalize_failure(&mut self, error: PlatformError) {
        self.finalize_failure = Some(error);
    }

    pub fn finalized_paths(&self) -> &[PathBuf] {
        &self.finalized_paths
    }
}

impl FileFinalizer for FakeFileFinalizer {
    fn finalize(&mut self, path: &Path) -> Result<(), PlatformError> {
        if let Some(error) = self.finalize_failure.clone() {
            return Err(error);
        }
        self.finalized_paths.push(path.to_path_buf());
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct FakeWicBackend {
    initialize_calls: u32,
    initialize_failure: Option<PlatformError>,
}

impl FakeWicBackend {
    pub fn inject_initialize_failure(&mut self, error: PlatformError) {
        self.initialize_failure = Some(error);
    }

    pub fn initialize_calls(&self) -> u32 {
        self.initialize_calls
    }
}

impl WicBackend for FakeWicBackend {
    fn initialize(&mut self) -> Result<(), PlatformError> {
        self.initialize_calls += 1;
        if let Some(error) = self.initialize_failure.clone() {
            return Err(error);
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct FakeMfBackend {
    initialize_calls: u32,
    initialize_failure: Option<PlatformError>,
}

impl FakeMfBackend {
    pub fn inject_initialize_failure(&mut self, error: PlatformError) {
        self.initialize_failure = Some(error);
    }

    pub fn initialize_calls(&self) -> u32 {
        self.initialize_calls
    }
}

impl MfBackend for FakeMfBackend {
    fn initialize(&mut self) -> Result<(), PlatformError> {
        self.initialize_calls += 1;
        if let Some(error) = self.initialize_failure.clone() {
            return Err(error);
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct FakeWindowsPlatform {
    capture: FakeCaptureBackend,
    hotkeys: FakeHotkeyBackend,
    finalizer: FakeFileFinalizer,
    wic: FakeWicBackend,
    mf: FakeMfBackend,
}

impl Default for FakeWindowsPlatform {
    fn default() -> Self {
        let mut capture = FakeCaptureBackend::default();
        capture.set_available(true);
        Self {
            capture,
            hotkeys: FakeHotkeyBackend::default(),
            finalizer: FakeFileFinalizer::default(),
            wic: FakeWicBackend::default(),
            mf: FakeMfBackend::default(),
        }
    }
}

impl FakeWindowsPlatform {
    pub fn capture_backend_mut(&mut self) -> &mut FakeCaptureBackend {
        &mut self.capture
    }

    pub fn hotkey_backend_mut(&mut self) -> &mut FakeHotkeyBackend {
        &mut self.hotkeys
    }

    pub fn finalizer_mut(&mut self) -> &mut FakeFileFinalizer {
        &mut self.finalizer
    }

    pub fn wic_backend_mut(&mut self) -> &mut FakeWicBackend {
        &mut self.wic
    }

    pub fn mf_backend_mut(&mut self) -> &mut FakeMfBackend {
        &mut self.mf
    }
}

impl WindowsPlatform for FakeWindowsPlatform {
    type Capture = FakeCaptureBackend;
    type Hotkeys = FakeHotkeyBackend;
    type Finalizer = FakeFileFinalizer;
    type Wic = FakeWicBackend;
    type Mf = FakeMfBackend;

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
