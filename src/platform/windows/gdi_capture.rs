use std::ffi::c_void;
use std::time::Instant;

use crate::platform::windows::interfaces::{
    CaptureBackend, CaptureRegion, CapturedFrame, PlatformError,
};

const BI_RGB: u32 = 0;
const CAPTUREBLT: u32 = 0x4000_0000;
const DIB_RGB_COLORS: u32 = 0;
const SM_CXVIRTUALSCREEN: i32 = 78;
const SM_CYVIRTUALSCREEN: i32 = 79;
const SM_XVIRTUALSCREEN: i32 = 76;
const SM_YVIRTUALSCREEN: i32 = 77;
const SRCCOPY: u32 = 0x00CC_0020;

type Hbitmap = *mut c_void;
type Hdc = *mut c_void;
type Hgdiobj = *mut c_void;
type Hwnd = *mut c_void;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct RgbQuad {
    rgb_blue: u8,
    rgb_green: u8,
    rgb_red: u8,
    rgb_reserved: u8,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [RgbQuad; 1],
}

#[derive(Debug, Clone)]
pub struct GdiCaptureBackend {
    active: bool,
    available: bool,
    region: CaptureRegion,
    frame_index: u64,
    fail_after: Option<u64>,
    started_at: Option<Instant>,
}

impl Default for GdiCaptureBackend {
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
            fail_after: None,
            started_at: None,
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
        self.frame_index = 0;
        self.started_at = Some(Instant::now());
        self.region = normalize_region(region);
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

fn normalize_region(region: CaptureRegion) -> CaptureRegion {
    if region.width > 0 && region.height > 0 {
        return region;
    }

    virtual_screen_region()
}

pub(crate) fn virtual_screen_region() -> CaptureRegion {
    let x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
    let y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
    let w = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) }.max(1) as u32;
    let h = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) }.max(1) as u32;
    CaptureRegion {
        x,
        y,
        width: w,
        height: h,
    }
}

pub(crate) fn normalize_capture_region(region: CaptureRegion) -> CaptureRegion {
    normalize_region(region)
}

pub(crate) fn capture_region_rgba(region: CaptureRegion) -> Result<Vec<u8>, PlatformError> {
    let width = region.width.max(1);
    let height = region.height.max(1);
    let pixel_count = (width as usize).saturating_mul(height as usize);
    let mut bgra = vec![0u8; pixel_count.saturating_mul(4)];

    let screen_dc = unsafe { GetDC(std::ptr::null_mut()) };
    if screen_dc.is_null() {
        return Err(PlatformError {
            api: "GetDC",
            code: -210,
            message: "failed to get screen dc",
        });
    }

    let mem_dc = unsafe { CreateCompatibleDC(screen_dc) };
    if mem_dc.is_null() {
        unsafe {
            ReleaseDC(std::ptr::null_mut(), screen_dc);
        }
        return Err(PlatformError {
            api: "CreateCompatibleDC",
            code: -211,
            message: "failed to create compatible dc",
        });
    }

    let bitmap = unsafe { CreateCompatibleBitmap(screen_dc, width as i32, height as i32) };
    if bitmap.is_null() {
        unsafe {
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
        }
        return Err(PlatformError {
            api: "CreateCompatibleBitmap",
            code: -212,
            message: "failed to create bitmap",
        });
    }

    let old_obj = unsafe { SelectObject(mem_dc, bitmap as Hgdiobj) };
    if old_obj.is_null() {
        unsafe {
            DeleteObject(bitmap as Hgdiobj);
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
        }
        return Err(PlatformError {
            api: "SelectObject",
            code: -213,
            message: "failed to select bitmap into dc",
        });
    }

    let blt_ok = unsafe {
        BitBlt(
            mem_dc,
            0,
            0,
            width as i32,
            height as i32,
            screen_dc,
            region.x,
            region.y,
            SRCCOPY | CAPTUREBLT,
        )
    };
    if blt_ok == 0 {
        unsafe {
            SelectObject(mem_dc, old_obj);
            DeleteObject(bitmap as Hgdiobj);
            DeleteDC(mem_dc);
            ReleaseDC(std::ptr::null_mut(), screen_dc);
        }
        return Err(PlatformError {
            api: "BitBlt",
            code: -214,
            message: "failed to copy screen region",
        });
    }

    let mut bmi = BitmapInfo::default();
    bmi.bmi_header.bi_size = std::mem::size_of::<BitmapInfoHeader>() as u32;
    bmi.bmi_header.bi_width = width as i32;
    bmi.bmi_header.bi_height = -(height as i32); // top-down
    bmi.bmi_header.bi_planes = 1;
    bmi.bmi_header.bi_bit_count = 32;
    bmi.bmi_header.bi_compression = BI_RGB;
    bmi.bmi_header.bi_size_image = (width as u64 * height as u64 * 4) as u32;

    let lines_copied = unsafe {
        GetDIBits(
            mem_dc,
            bitmap,
            0,
            height,
            bgra.as_mut_ptr() as *mut c_void,
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };

    unsafe {
        SelectObject(mem_dc, old_obj);
        DeleteObject(bitmap as Hgdiobj);
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut(), screen_dc);
    }

    if lines_copied == 0 {
        return Err(PlatformError {
            api: "GetDIBits",
            code: -215,
            message: "failed to read bitmap pixels",
        });
    }

    // Convert BGRA to RGBA.
    for px in bgra.chunks_exact_mut(4) {
        px.swap(0, 2);
    }
    Ok(bgra)
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn BitBlt(
        hdc_dest: Hdc,
        x_dest: i32,
        y_dest: i32,
        width: i32,
        height: i32,
        hdc_src: Hdc,
        x_src: i32,
        y_src: i32,
        rop: u32,
    ) -> i32;
    fn CreateCompatibleBitmap(hdc: Hdc, cx: i32, cy: i32) -> Hbitmap;
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn DeleteDC(hdc: Hdc) -> i32;
    fn DeleteObject(object: Hgdiobj) -> i32;
    fn GetDIBits(
        hdc: Hdc,
        hbitmap: Hbitmap,
        start: u32,
        c_lines: u32,
        bits: *mut c_void,
        bitmap_info: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
    fn SelectObject(hdc: Hdc, object: Hgdiobj) -> Hgdiobj;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDC(hwnd: Hwnd) -> Hdc;
    fn GetSystemMetrics(index: i32) -> i32;
    fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
}
