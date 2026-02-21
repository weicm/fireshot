use crate::platform::windows::interfaces::{
    CaptureBackend, CaptureRegion, CapturedFrame, PlatformError,
};

#[derive(Debug, Clone)]
pub struct GdiCaptureBackend {
    active: bool,
    available: bool,
    width: u32,
    height: u32,
    frame_index: u64,
    fail_after: Option<u64>,
}

impl Default for GdiCaptureBackend {
    fn default() -> Self {
        Self {
            active: false,
            available: true,
            width: 1280,
            height: 720,
            frame_index: 0,
            fail_after: None,
        }
    }
}

impl GdiCaptureBackend {
    pub fn set_available(&mut self, available: bool) {
        self.available = available;
    }

    pub fn inject_frame_failure_after(&mut self, frame_index: u64) {
        self.fail_after = Some(frame_index);
    }
}

impl CaptureBackend for GdiCaptureBackend {
    fn start(&mut self, region: CaptureRegion) -> Result<(), PlatformError> {
        if !self.available {
            return Err(PlatformError {
                api: "GdiStart",
                code: -200,
                message: "gdi capture unavailable",
            });
        }
        self.active = true;
        self.width = region.width.max(1);
        self.height = region.height.max(1);
        self.frame_index = 0;
        Ok(())
    }

    fn next_frame(&mut self) -> Result<Option<CapturedFrame>, PlatformError> {
        if !self.active {
            return Err(PlatformError {
                api: "GdiNextFrame",
                code: -201,
                message: "gdi capture not started",
            });
        }
        if self
            .fail_after
            .map(|target| self.frame_index >= target)
            .unwrap_or(false)
        {
            return Err(PlatformError {
                api: "GdiNextFrame",
                code: -202,
                message: "gdi frame acquisition failed",
            });
        }

        let frame = CapturedFrame::solid_color(
            self.width,
            self.height,
            self.frame_index,
            self.frame_index * 33,
            [25, 120, 210, 255],
        );
        self.frame_index += 1;
        Ok(Some(frame))
    }

    fn stop(&mut self) -> Result<(), PlatformError> {
        self.active = false;
        Ok(())
    }

    fn is_available(&self) -> bool {
        self.available
    }
}
