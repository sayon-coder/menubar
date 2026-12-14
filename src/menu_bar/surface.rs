use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC,
    CreateDIBSection,
    DeleteDC,
    DeleteObject,
    SelectObject,
    BI_RGB,
    BITMAPINFO,
    BITMAPINFOHEADER,
    DIB_RGB_COLORS,
    HBITMAP,
    HDC,
    HGDIOBJ,
};

pub(super) struct DibSurface {
    w: i32,
    h: i32,
    pub(super) mem_dc: HDC,
    pub(super) hbmp: HBITMAP,
    old_obj: HGDIOBJ,
    bits: *mut u8,
}

impl DibSurface {
    pub(super) fn new() -> Self {
        Self {
            w: 0,
            h: 0,
            mem_dc: HDC::default(),
            hbmp: HBITMAP::default(),
            old_obj: HGDIOBJ::default(),
            bits: std::ptr::null_mut(),
        }
    }

    pub(super) fn bits_mut(&mut self) -> &mut [u8] {
        if self.bits.is_null() || self.w <= 0 || self.h <= 0 {
            return &mut [];
        }
        let len = (self.w as usize).saturating_mul(self.h as usize).saturating_mul(4);
        unsafe { std::slice::from_raw_parts_mut(self.bits, len) }
    }

    pub(super) fn ensure_size(&mut self, w: i32, h: i32) -> bool {
        if w <= 0 || h <= 0 {
            return false;
        }
        if self.w == w && self.h == h && !self.mem_dc.0.is_null() && !self.hbmp.0.is_null() {
            return true;
        }
        self.release();
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.0.is_null() {
                return false;
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let Ok(hbmp) = CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(dc);
                return false;
            };
            if hbmp.0.is_null() {
                let _ = DeleteDC(dc);
                return false;
            }
            let old = SelectObject(dc, HGDIOBJ(hbmp.0));
            self.w = w;
            self.h = h;
            self.mem_dc = dc;
            self.hbmp = hbmp;
            self.old_obj = old;
            self.bits = bits as *mut u8;
        }
        true
    }

    pub(super) fn release(&mut self) {
        unsafe {
            if !self.mem_dc.0.is_null() && !self.old_obj.0.is_null() {
                let _ = SelectObject(self.mem_dc, self.old_obj);
                self.old_obj = HGDIOBJ::default();
            }
            if !self.hbmp.0.is_null() {
                let _ = DeleteObject(HGDIOBJ(self.hbmp.0));
                self.hbmp = HBITMAP::default();
            }
            if !self.mem_dc.0.is_null() {
                let _ = DeleteDC(self.mem_dc);
                self.mem_dc = HDC::default();
            }
        }
        self.w = 0;
        self.h = 0;
        self.bits = std::ptr::null_mut();
    }
}

impl Drop for DibSurface {
    fn drop(&mut self) {
        self.release();
    }
}
