use crate::platform::windows::interfaces::{
    CaptureBackend, CaptureRegion, CapturedFrame, PlatformError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveBackend {
    None,
    Dxgi,
    Gdi,
}

#[derive(Debug, Clone)]
pub struct DxgiWithGdiFallback<D: CaptureBackend, G: CaptureBackend> {
    dxgi: D,
    gdi: G,
    active: ActiveBackend,
    last_region: Option<CaptureRegion>,
    fallback_triggered: bool,
}

impl<D: CaptureBackend, G: CaptureBackend> DxgiWithGdiFallback<D, G> {
    pub fn new(dxgi: D, gdi: G) -> Self {
        Self {
            dxgi,
            gdi,
            active: ActiveBackend::None,
            last_region: None,
            fallback_triggered: false,
        }
    }

    pub fn fallback_triggered(&self) -> bool {
        self.fallback_triggered
    }

    pub fn using_gdi(&self) -> bool {
        self.active == ActiveBackend::Gdi
    }

    pub fn dxgi_backend_mut(&mut self) -> &mut D {
        &mut self.dxgi
    }

    pub fn gdi_backend_mut(&mut self) -> &mut G {
        &mut self.gdi
    }
}

impl<D: CaptureBackend, G: CaptureBackend> CaptureBackend for DxgiWithGdiFallback<D, G> {
    fn start(&mut self, region: CaptureRegion) -> Result<(), PlatformError> {
        self.last_region = Some(region);
        self.fallback_triggered = false;
        match self.dxgi.start(region) {
            Ok(()) => {
                self.active = ActiveBackend::Dxgi;
                Ok(())
            }
            Err(_) => {
                self.gdi.start(region)?;
                self.active = ActiveBackend::Gdi;
                self.fallback_triggered = true;
                Ok(())
            }
        }
    }

    fn next_frame(&mut self) -> Result<Option<CapturedFrame>, PlatformError> {
        match self.active {
            ActiveBackend::Dxgi => match self.dxgi.next_frame() {
                Ok(frame) => Ok(frame),
                Err(_) => {
                    self.dxgi.stop().ok();
                    let region = self.last_region.ok_or(PlatformError {
                        api: "DxgiFallback",
                        code: -401,
                        message: "missing capture region for fallback",
                    })?;
                    self.gdi.start(region)?;
                    self.active = ActiveBackend::Gdi;
                    self.fallback_triggered = true;
                    self.gdi.next_frame()
                }
            },
            ActiveBackend::Gdi => self.gdi.next_frame(),
            ActiveBackend::None => Err(PlatformError {
                api: "DxgiFallback",
                code: -400,
                message: "capture session not started",
            }),
        }
    }

    fn stop(&mut self) -> Result<(), PlatformError> {
        let result = match self.active {
            ActiveBackend::Dxgi => self.dxgi.stop(),
            ActiveBackend::Gdi => self.gdi.stop(),
            ActiveBackend::None => Ok(()),
        };
        self.active = ActiveBackend::None;
        result
    }

    fn is_available(&self) -> bool {
        self.dxgi.is_available() || self.gdi.is_available()
    }
}
