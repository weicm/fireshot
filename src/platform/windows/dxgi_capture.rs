use crate::platform::windows::interfaces::{
    CaptureBackend, CaptureRegion, CapturedFrame, PlatformError,
};

#[derive(Debug, Clone)]
pub struct DxgiCaptureBackend {
    active: bool,
    available: bool,
    width: u32,
    height: u32,
    frame_index: u64,
    start_failure: Option<PlatformError>,
    fail_after: Option<u64>,
}

impl Default for DxgiCaptureBackend {
    fn default() -> Self {
        Self {
            active: false,
            available: true,
            width: 1280,
            height: 720,
            frame_index: 0,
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
        self.width = region.width.max(1);
        self.height = region.height.max(1);
        self.frame_index = 0;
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

        let frame = CapturedFrame::solid_color(
            self.width,
            self.height,
            self.frame_index,
            self.frame_index * 33,
            [190, 40, 200, 255],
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
