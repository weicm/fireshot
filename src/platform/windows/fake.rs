use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::platform::windows::interfaces::{
    CaptureBackend, CaptureRegion, FileFinalizer, HotkeyBackend, PlatformError, WicBackend,
    WindowsPlatform,
};

#[derive(Debug, Default)]
pub struct FakeCaptureBackend {
    available: bool,
    active: bool,
    pub start_calls: u32,
    pub stop_calls: u32,
    start_failure: Option<PlatformError>,
    stop_failure: Option<PlatformError>,
}

impl FakeCaptureBackend {
    pub fn set_available(&mut self, available: bool) {
        self.available = available;
    }

    pub fn inject_start_failure(&mut self, error: PlatformError) {
        self.start_failure = Some(error);
    }

    pub fn inject_stop_failure(&mut self, error: PlatformError) {
        self.stop_failure = Some(error);
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl CaptureBackend for FakeCaptureBackend {
    fn start(&mut self, _region: CaptureRegion) -> Result<(), PlatformError> {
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
        Ok(())
    }

    fn stop(&mut self) -> Result<(), PlatformError> {
        self.stop_calls += 1;
        if let Some(error) = self.stop_failure.clone() {
            return Err(error);
        }
        self.active = false;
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

#[derive(Debug)]
pub struct FakeWindowsPlatform {
    capture: FakeCaptureBackend,
    hotkeys: FakeHotkeyBackend,
    finalizer: FakeFileFinalizer,
    wic: FakeWicBackend,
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
}

impl WindowsPlatform for FakeWindowsPlatform {
    type Capture = FakeCaptureBackend;
    type Hotkeys = FakeHotkeyBackend;
    type Finalizer = FakeFileFinalizer;
    type Wic = FakeWicBackend;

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
