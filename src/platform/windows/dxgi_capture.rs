use std::time::Instant;

use super::gdi_capture::{capture_region_rgba, normalize_capture_region};
use crate::platform::windows::interfaces::{
    CaptureBackend, CaptureRegion, CapturedFrame, PlatformError,
};

#[derive(Debug, Clone)]
pub struct DxgiCaptureBackend {
    active: bool,
    available: bool,
    region: CaptureRegion,
    frame_index: u64,
    started_at: Option<Instant>,
    start_failure: Option<PlatformError>,
    fail_after: Option<u64>,
}

impl Default for DxgiCaptureBackend {
    fn default() -> Self {
        Self {
            active: false,
            available: true,
            region: CaptureRegion {
                x: 0,
                y: 0,
                width: 1280,
                height: 720,
            },
            frame_index: 0,
            started_at: None,
            start_failure: None,
            fail_after: None,
        }
    }
}

impl DxgiCaptureBackend {
    pub fn set_available(&mut self, available: bool) {
        self.available = available;
    }

    pub fn inject_start_failure(&mut self, error: PlatformError) {
        self.start_failure = Some(error);
    }

    pub fn inject_frame_failure_after(&mut self, frame_index: u64) {
        self.fail_after = Some(frame_index);
    }
}

impl CaptureBackend for DxgiCaptureBackend {
    fn start(&mut self, region: CaptureRegion) -> Result<(), PlatformError> {
        if let Some(error) = self.start_failure.clone() {
            return Err(error);
        }
        if !self.available {
            return Err(PlatformError {
                api: "DxgiStart",
                code: -300,
                message: "dxgi capture unavailable",
            });
        }
        self.active = true;
        self.region = normalize_capture_region(region);
        self.frame_index = 0;
        self.started_at = Some(Instant::now());
        Ok(())
    }

    fn next_frame(&mut self) -> Result<Option<CapturedFrame>, PlatformError> {
        if !self.active {
            return Err(PlatformError {
                api: "DxgiNextFrame",
                code: -301,
                message: "dxgi capture not started",
            });
        }
        if self
            .fail_after
            .map(|target| self.frame_index >= target)
            .unwrap_or(false)
        {
            return Err(PlatformError {
                api: "DxgiNextFrame",
                code: -302,
                message: "dxgi frame acquisition failed",
            });
        }

        let timestamp_ms = self
            .started_at
            .map(|started| started.elapsed().as_millis() as u64)
            .unwrap_or(self.frame_index.saturating_mul(33));
        let pixels = capture_region_rgba(self.region)?;
        let frame = CapturedFrame {
            width: self.region.width.max(1),
            height: self.region.height.max(1),
            frame_index: self.frame_index,
            timestamp_ms,
            pixels,
        };
        self.frame_index = self.frame_index.saturating_add(1);
        Ok(Some(frame))
    }

    fn stop(&mut self) -> Result<(), PlatformError> {
        self.active = false;
        self.started_at = None;
        Ok(())
    }

    fn is_available(&self) -> bool {
        self.available
    }
}
