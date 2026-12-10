//! Shared Win32/WIC/D2D app-launch and icon-loading helpers for the macOS-style menu bar.

#![allow(unused_imports)]

use std::ffi::c_void;

use std::mem::size_of;

use std::path::::{Path, PathBuf};

use windows::core::::{w, PCWSTR};

use windows::Win32::Foundation::::{SIZE};

use windows::Win32::Graphics::Direct2D::Common::::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT, D2D_SIZE_U};

use windows::Win32::Graphics::Direct2D::::{ID2D1Bitmap, ID2D1RenderTarget, D2D1_BITMAP_PROPERTIES};

use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

use windows::Win32::Graphics::Gdi::::{DeleteObject, HGDIOBJ, HPALETTE};

use windows::Win32::Graphics::Imaging::::{GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom, WICBitmapUseAlpha, WICDecodeMetadataCacheOnDemand};

use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;

use windows::Win32::UI::Shell::::{IShellItemImageFactory, SHCreateItemFromParsingName, SHCreateMemStream, SHGetFileInfoW, ShellExecuteW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES, SIIGBF, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY};

use windows::Win32::UI::WindowsAndMessaging::::{DestroyIcon, SW_SHOWNORMAL};

use crate::config::::{resolve_resources_dir};

use crate::theme::::{AUTUMN_ICON_TINT};



fn to_wide(s: &str) -> Vec<u16> {

    s.encode_utf16().chain(std::iter::once(0)).collect()

}



pub(crate) const EMBED_ICON_SETTINGS: &[u8] = include_bytes!(r"..\assets\icons\App_settings_2.png");

pub(crate) const EMBED_ICON_GEMINI: &[u8] = include_bytes!(r"..\assets\icons\App_Gemini.png");

pub(crate) const EMBED_ICON_WISPR: &[u8] = include_bytes!(r"..\assets\icons\App_Wispr_Flow.png");



pub(crate) fn resolve_executable_path(app_path: &str) -> String {
    let portable = crate::config::resolve_portable_app_path(app_path);
    let trimmed = portable.trim();
    if trimmed.is_empty() || trimmed.contains('\\') || trimmed.contains('/') || trimmed.contains(':') {
        return trimmed.to_string();
    }
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".to_string());
    let cand1 = PathBuf::from(&windir).join(trimmed);
    if cand1.exists() {
        return cand1.to_string_lossy().to_string();
    }
    let cand2 = PathBuf::from(&windir).join("System32").join(trimmed);
    if cand2.exists() {
        return cand2.to_string_lossy().to_string();
    }
    trimmed.to_string()
}

/// Launches either a regular file/URI shortcut or a `shell:AppsFolder\<AUMID>` modern app cleanly.
pub(crate) fn launch_app_path(app_path: &str) {
    let portable = crate::config::resolve_portable_app_path(app_path);
    let trimmed = portable.trim();
    if trimmed.is_empty() {
        return;
    }
    unsafe {
        if trimmed.to_ascii_lowercase().starts_with("shell:") {
            let arg = to_wide(trimmed);
            let _ = ShellExecuteW(
                None,
                w!("open"),
                w!("explorer.exe"),
                PCWSTR(arg.as_ptr()),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        } else {
            let p = to_wide(trimmed);
            let _ = ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(p.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
    }
}

pub(crate) fn apply_duotone_tint_pbgra(buf: &mut [u8], tint: ((u8, u8, u8), (u8, u8, u8))) {
    let is_autumn = tint == AUTUMN_ICON_TINT;
    let (dark, light) = tint;
    for px in buf.chunks_exact_mut(4) {
        let a = px[3];
        if a > 12 {
            let af = a as f32 / 255.0;
            let bf = (px[0] as f32 / af).min(255.0);
            let gf = (px[1] as f32 / af).min(255.0);
            let rf = (px[2] as f32 / af).min(255.0);
            let lum = (0.299 * rf + 0.587 * gf + 0.114 * bf) / 255.0;
            let (nr, ng, nb) = if is_autumn {
                // Classic AutumnHelper.cs warm amber/gold tint curve (32bpp PBGRA)
                let t = lum.clamp(0.15, 1.0).powf(0.75);
                (
                    (224.0 + 31.0 * t).min(255.0) * af,
                    (130.0 + 113.0 * t).min(255.0) * af,
                    (42.0 + 178.0 * (t * t)).min(255.0) * af,
                )
            } else {
                let t = lum.clamp(0.12, 1.0).powf(0.78);
                (
                    (dark.0 as f32 + (light.0 as f32 - dark.0 as f32) * t).clamp(0.0, 255.0) * af,
                    (dark.1 as f32 + (light.1 as f32 - dark.1 as f32) * t).clamp(0.0, 255.0) * af,
                    (dark.2 as f32 + (light.2 as f32 - dark.2 as f32) * t).clamp(0.0, 255.0) * af,
                )
            };
            px[0] = nb.round().clamp(0.0, a as f32) as u8;
            px[1] = ng.round().clamp(0.0, a as f32) as u8;
            px[2] = nr.round().clamp(0.0, a as f32) as u8;
        }
    }
}

/// Crops excessive transparent dead-space from extracted shell/custom icons (such as Windows
/// `IShellItemImageFactory::GetImage(256, 256)` returning a tiny 32x32 or 48x48 icon centered
/// inside a 256x256 transparent canvas) and centers the art in a crisp square buffer with a
/// subtle 3% breathing margin. Zero-allocation fast path when the icon already fills >= 86%.
pub(crate) fn trim_transparent_icon_pbgra(w: u32, h: u32, buf: Vec<u8>) -> (u32, u32, Vec<u8>) {
    let expected = (w as usize).saturating_mul(h as usize).saturating_mul(4);
    if w < 8 || h < 8 || buf.len() < expected {
        return (w, h, buf);
    }
    let mut min_x = w;
    let mut max_x = 0u32;
    let mut min_y = h;
    let mut max_y = 0u32;
    let wu = w as usize;
    for y in 0..h {
        let row = (y as usize) * wu * 4;
        for x in 0..w {
            let a = buf[row + (x as usize) * 4 + 3];
            if a > 14 {
                if x < min_x {
                    min_x = x;
                }
                if x > max_x {
                    max_x = x;
                }
                if y < min_y {
                    min_y = y;
                }
                if y > max_y {
                    max_y = y;
                }
            }
        }
    }
    if min_x > max_x || min_y > max_y {
        return (w, h, buf);
    }
    let bw = max_x - min_x + 1;
    let bh = max_y - min_y + 1;
    let content_side = bw.max(bh);
    let max_dim = w.max(h);
    const MAX_ICON_SIDE: u32 = 256;

    // Detect Windows Shell's 256x256 "tiny icon inside a translucent grey/glass box" output
    // (returned by IShellItemImageFactory / SHIL_JUMBO for legacy 32x32 or 48x48 Win32 icons):
    // when the outer 10% border ring has NO opaque pixels (max alpha < 135) while the actual
    // opaque icon core (alpha >= 165) occupies <= 55% of the canvas, strip the outer Shell
    // plate and crop tightly around the icon core so it renders full-bleed at 24..96px!
    if w >= 96
        && h >= 96
        && content_side.saturating_mul(100) >= max_dim.saturating_mul(80)
    {
        let ring = (max_dim / 10).max(4);
        let mut outer_max_a = 0u8;
        let mut core_min_x = w;
        let mut core_max_x = 0u32;
        let mut core_min_y = h;
        let mut core_max_y = 0u32;
        for y in 0..h {
            let row = (y as usize) * wu * 4;
            let in_y_ring = y < ring || y >= h - ring;
            for x in 0..w {
                let a = buf[row + (x as usize) * 4 + 3];
                if in_y_ring || x < ring || x >= w - ring {
                    if a > outer_max_a {
                        outer_max_a = a;
                    }
                }
                if a >= 165 {
                    if x < core_min_x {
                        core_min_x = x;
                    }
                    if x > core_max_x {
                        core_max_x = x;
                    }
                    if y < core_min_y {
                        core_min_y = y;
                    }
                    if y > core_max_y {
                        core_max_y = y;
                    }
                }
            }
        }
        if outer_max_a < 135 && core_min_x <= core_max_x && core_min_y <= core_max_y {
            let core_bw = core_max_x - core_min_x + 1;
            let core_bh = core_max_y - core_min_y + 1;
            let core_side = core_bw.max(core_bh);
            if core_side >= 12 && core_side.saturating_mul(100) <= max_dim.saturating_mul(58) {
                // Keep soft anti-aliased edge up to 4px around the opaque core, excluding outer plate
                let pad = 4u32;
                let rx0 = core_min_x.saturating_sub(pad);
                let rx1 = (core_max_x + pad).min(w - 1);
                let ry0 = core_min_y.saturating_sub(pad);
                let ry1 = (core_max_y + pad).min(h - 1);
                let mut t_min_x = core_min_x;
                let mut t_max_x = core_max_x;
                let mut t_min_y = core_min_y;
                let mut t_max_y = core_max_y;
                let edge_thresh = outer_max_a.saturating_add(24).max(90);
                for y in ry0..=ry1 {
                    let row = (y as usize) * wu * 4;
                    for x in rx0..=rx1 {
                        if buf[row + (x as usize) * 4 + 3] >= edge_thresh {
                            t_min_x = t_min_x.min(x);
                            t_max_x = t_max_x.max(x);
                            t_min_y = t_min_y.min(y);
                            t_max_y = t_max_y.max(y);
                        }
                    }
                }
                min_x = t_min_x;
                max_x = t_max_x;
                min_y = t_min_y;
                max_y = t_max_y;
            }
        }
    }

    let bw = max_x - min_x + 1;
    let bh = max_y - min_y + 1;
    let content_side = bw.max(bh);
    if content_side.saturating_mul(100) >= max_dim.saturating_mul(86)
        && w == h
        && max_dim <= MAX_ICON_SIDE
    {
        return (w, h, buf);
    }
    let dst_side = (((content_side as f32) * 1.06).ceil() as u32).max(content_side).max(1);
    let mut out = vec![0u8; (dst_side as usize) * (dst_side as usize) * 4];
    let ox = (dst_side - bw) / 2;
    let oy = (dst_side - bh) / 2;
    let dst_u = dst_side as usize;
    for row_i in 0..bh {
        let sy = (min_y + row_i) as usize;
        let dy = (oy + row_i) as usize;
        let src_off = (sy * wu + min_x as usize) * 4;
        let dst_off = (dy * dst_u + ox as usize) * 4;
        let bytes = (bw as usize) * 4;
        out[dst_off..dst_off + bytes].copy_from_slice(&buf[src_off..src_off + bytes]);
    }
    if dst_side <= MAX_ICON_SIDE {
        return (dst_side, dst_side, out);
    }
    // Downscale oversized custom icon canvases cleanly to 256x256 so large PNGs never panic
    // or waste GPU texture memory.
    let target = MAX_ICON_SIDE;
    let mut scaled = vec![0u8; (target as usize) * (target as usize) * 4];
    let ratio = dst_side as f32 / target as f32;
    for ty in 0..target {
        let fy = ((ty as f32) + 0.5) * ratio - 0.5;
        let y0 = (fy.floor().max(0.0) as u32).min(dst_side - 1);
        let y1 = (y0 + 1).min(dst_side - 1);
        let wy = (fy - y0 as f32).clamp(0.0, 1.0);
        for tx in 0..target {
            let fx = ((tx as f32) + 0.5) * ratio - 0.5;
            let x0 = (fx.floor().max(0.0) as u32).min(dst_side - 1);
            let x1 = (x0 + 1).min(dst_side - 1);
            let wx = (fx - x0 as f32).clamp(0.0, 1.0);
            let i00 = ((y0 * dst_side + x0) * 4) as usize;
            let i10 = ((y0 * dst_side + x1) * 4) as usize;
            let i01 = ((y1 * dst_side + x0) * 4) as usize;
            let i11 = ((y1 * dst_side + x1) * 4) as usize;
            let di = ((ty * target + tx) * 4) as usize;
            for c in 0..4 {
                let top = out[i00 + c] as f32 * (1.0 - wx) + out[i10 + c] as f32 * wx;
                let bot = out[i01 + c] as f32 * (1.0 - wx) + out[i11 + c] as f32 * wx;
                scaled[di + c] = (top * (1.0 - wy) + bot * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    (target, target, scaled)
}

/// Decodes a user-selected custom dock icon file (`.ico`, `.png`, `.jpg`, `.bmp`, `.webp`, or
/// `.exe`/`.lnk`). For multi-frame `.ico` files, automatically chooses the largest crisp frame,
/// downscales oversized images (>256px) via WIC Fant scaler before pixel copy, and trims
/// excessive transparent margins.
pub(crate) unsafe fn load_custom_icon_file_pbgra(
    wic: &IWICImagingFactory,
    icon_path: &str,
) -> Option<(u32, u32, Vec<u8>)> {
    let p = Path::new(icon_path.trim());
    if !p.exists() {
        return None;
    }
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    if matches!(ext.as_str(), "exe" | "lnk" | "dll") {
        return load_shell_item_pixels(wic, icon_path);
    }
    let wide = to_wide(&p.to_string_lossy());
    let decoder = wic
        .CreateDecoderFromFilename(
            PCWSTR(wide.as_ptr()),
            None,
            windows::Win32::Foundation::GENERIC_READ,
            WICDecodeMetadataCacheOnDemand,
        )
        .ok()?;
    let frame_count = decoder.GetFrameCount().unwrap_or(1).max(1);
    let mut best_idx = 0u32;
    let mut best_area = 0u64;
    for idx in 0..frame_count {
        if let Ok(fr) = decoder.GetFrame(idx) {
            let mut fw = 0u32;
            let mut fh = 0u32;
            if fr.GetSize(&mut fw, &mut fh).is_ok() {
                let area = (fw as u64) * (fh as u64);
                if area >= best_area {
                    best_area = area;
                    best_idx = idx;
                }
            }
        }
    }
    let frame = decoder.GetFrame(best_idx).ok()?;
    let mut fw = 0u32;
    let mut fh = 0u32;
    let src: IWICBitmapSource = if frame.GetSize(&mut fw, &mut fh).is_ok() && fw.max(fh) > 256 {
        let max_side = fw.max(fh) as f32;
        let sw = ((fw as f32 * 256.0 / max_side).round() as u32).clamp(1, 256);
        let sh = ((fh as f32 * 256.0 / max_side).round() as u32).clamp(1, 256);
        if let Ok(scaler) = wic.CreateBitmapScaler() {
            let raw_src: IWICBitmapSource = frame.clone().into();
            if scaler
                .Initialize(&raw_src, sw, sh, WICBitmapInterpolationModeFant)
                .is_ok()
            {
                scaler.into()
            } else {
                frame.into()
            }
        } else {
            frame.into()
        }
    } else {
        frame.into()
    };
    let (w, h, buf) = wic_src_to_pbgra_pixels(wic, &src)?;
    Some(trim_transparent_icon_pbgra(w, h, buf))
}

pub(crate) unsafe fn wic_src_to_pbgra_pixels(
    wic: &IWICImagingFactory,
    src: &IWICBitmapSource,
) -> Option<(u32, u32, Vec<u8>)> {
    let converter = wic.CreateFormatConverter().ok()?;
    converter
        .Initialize(
            src,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )
        .ok()?;
    let mut w = 0u32;
    let mut h = 0u32;
    if converter.GetSize(&mut w, &mut h).is_err() || w == 0 || h == 0 {
        return None;
    }
    let stride = w.checked_mul(4)?;
    let byte_len = (stride as usize).checked_mul(h as usize)?;
    let mut buf = vec![0u8; byte_len];
    if converter.CopyPixels(std::ptr::null(), stride, &mut buf).is_err() {
        return None;
    }
    Some((w, h, buf))
}

pub(crate) unsafe fn pbgra_pixels_to_d2d_tinted(
    rt: &ID2D1RenderTarget,
    w: u32,
    h: u32,
    raw: &[u8],
    tint: Option<((u8, u8, u8), (u8, u8, u8))>,
) -> Option<ID2D1Bitmap> {
    let stride = w.checked_mul(4)?;
    let props = D2D1_BITMAP_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
    };
    if let Some(t) = tint {
        let mut buf = raw.to_vec();
        apply_duotone_tint_pbgra(&mut buf, t);
        rt.CreateBitmap(
            D2D_SIZE_U { width: w, height: h },
            Some(buf.as_ptr() as *const c_void),
            stride,
            &props,
        )
        .ok()
    } else {
        rt.CreateBitmap(
            D2D_SIZE_U { width: w, height: h },
            Some(raw.as_ptr() as *const c_void),
            stride,
            &props,
        )
        .ok()
    }
}

pub(crate) unsafe fn load_png_file_pixels(wic: &IWICImagingFactory, path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    if !path.exists() {
        return None;
    }
    let wide = to_wide(&path.to_string_lossy());
    let decoder = wic
        .CreateDecoderFromFilename(
            PCWSTR(wide.as_ptr()),
            None,
            windows::Win32::Foundation::GENERIC_READ,
            WICDecodeMetadataCacheOnDemand,
        )
        .ok()?;
    let frame = decoder.GetFrame(0).ok()?;
    let src: IWICBitmapSource = frame.into();
    wic_src_to_pbgra_pixels(wic, &src)
}

pub(crate) unsafe fn load_png_bytes_pixels(wic: &IWICImagingFactory, bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let stream = SHCreateMemStream(Some(bytes))?;
    let decoder = wic
        .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
        .ok()?;
    let frame = decoder.GetFrame(0).ok()?;
    let src: IWICBitmapSource = frame.into();
    wic_src_to_pbgra_pixels(wic, &src)
}

pub(crate) unsafe fn wic_src_to_d2d_tinted(
    wic: &IWICImagingFactory,
    rt: &ID2D1RenderTarget,
    src: &IWICBitmapSource,
    tint: Option<((u8, u8, u8), (u8, u8, u8))>,
) -> Option<ID2D1Bitmap> {
    let converter = wic.CreateFormatConverter().ok()?;
    converter
        .Initialize(
            src,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )
        .ok()?;
    let mut w = 0u32;
    let mut h = 0u32;
    if converter.GetSize(&mut w, &mut h).is_err() || w == 0 || h == 0 {
        return rt.CreateBitmapFromWicBitmap(&converter, None).ok();
    }
    if tint.is_none() && (w != h || w > 512) {
        return rt.CreateBitmapFromWicBitmap(&converter, None).ok();
    }
    let stride = w * 4;
    let mut buf = vec![0u8; (stride * h) as usize];
    if converter.CopyPixels(std::ptr::null(), stride, &mut buf).is_err() {
        return rt.CreateBitmapFromWicBitmap(&converter, None).ok();
    }
    let (tw, th, mut tbuf) = if w == h && w <= 512 {
        trim_transparent_icon_pbgra(w, h, buf)
    } else {
        (w, h, buf)
    };
    if let Some(t) = tint {
        apply_duotone_tint_pbgra(&mut tbuf, t);
    }
    let props = D2D1_BITMAP_PROPERTIES {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
    };
    rt.CreateBitmap(
        D2D_SIZE_U { width: tw, height: th },
        Some(tbuf.as_ptr() as *const c_void),
        tw * 4,
        &props,
    )
    .ok()
}

pub(crate) unsafe fn wic_src_to_d2d(
    wic: &IWICImagingFactory,
    rt: &ID2D1RenderTarget,
    src: &IWICBitmapSource,
    match_theme: bool,
) -> Option<ID2D1Bitmap> {
    wic_src_to_d2d_tinted(wic, rt, src, match_theme.then_some(AUTUMN_ICON_TINT))
}

pub(crate) unsafe fn load_shell_item_pixels(
    wic: &IWICImagingFactory,
    parsing_path: &str,
) -> Option<(u32, u32, Vec<u8>)> {
    let wide = to_wide(parsing_path);
    let factory: IShellItemImageFactory =
        SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
    // For Store/UWP shell:AppsFolder items, prefer BIGGERSIZEOK first for crisp official package
    // logos (SIIGBF_ICONONLY can return E_PENDING or generic tiles on packaged apps); for Win32
    // EXEs/LNKs prefer ICONONLY first. Request 256px so large 88-96px docks stay razor-sharp.
    let is_shell_uri = parsing_path.to_ascii_lowercase().starts_with("shell:");
    let flag_order = if is_shell_uri {
        [
            SIIGBF_BIGGERSIZEOK,
            SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            SIIGBF(0),
        ]
    } else {
        [
            SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            SIIGBF_BIGGERSIZEOK,
            SIIGBF(0),
        ]
    };
    let mut hbm_opt = None;
    for flags in flag_order {
        if let Ok(hbm) = factory.GetImage(SIZE { cx: 256, cy: 256 }, flags) {
            hbm_opt = Some(hbm);
            break;
        }
    }
    let hbm = hbm_opt?;
    let out = wic
        .CreateBitmapFromHBITMAP(hbm, HPALETTE::default(), WICBitmapUseAlpha)
        .ok()
        .and_then(|wb| {
            let src: IWICBitmapSource = wb.into();
            wic_src_to_pbgra_pixels(wic, &src)
                .map(|(w, h, buf)| trim_transparent_icon_pbgra(w, h, buf))
        });
    let _ = DeleteObject(HGDIOBJ(hbm.0));
    out
}

/// Loads raw untinted PBGRA icon pixels once via Shell COM / WIC so subsequent color-slider
/// edits can re-tint in pure RAM without ever re-invoking Explorer Shell COM IPC.
/// Returns `(w, h, pbgra_bytes, is_pre_tinted_autumn_png)`.
pub(crate) unsafe fn load_app_pixels_for_path(
    wic: &IWICImagingFactory,
    app_path: &str,
    prefer_themed_png: bool,
) -> Option<(u32, u32, Vec<u8>, bool)> {
    let lower = app_path.to_ascii_lowercase();
    if lower == "ms-settings:" || lower.ends_with("\\settings.url") {
        if prefer_themed_png {
            if let Some((w, h, buf)) = resolve_resources_dir()
                .map(|r| r.join("Images").join("Icons").join("App_settings_2.png"))
                .and_then(|p| load_png_file_pixels(wic, &p))
                .or_else(|| load_png_bytes_pixels(wic, EMBED_ICON_SETTINGS))
            {
                return Some((w, h, buf, true));
            }
        }
        let sys_settings = PathBuf::from(r"C:\Windows\ImmersiveControlPanel\SystemSettings.exe");
        if sys_settings.exists() {
            let wide = to_wide(&sys_settings.to_string_lossy());
            let mut shfi = SHFILEINFOW::default();
            if SHGetFileInfoW(
                PCWSTR(wide.as_ptr()),
                FILE_ATTRIBUTE_NORMAL,
                Some(&mut shfi),
                size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_LARGEICON,
            ) != 0
                && !shfi.hIcon.is_invalid()
            {
                let out = wic
                    .CreateBitmapFromHICON(shfi.hIcon)
                    .ok()
                    .and_then(|wb| {
                        let src: IWICBitmapSource = wb.into();
                        wic_src_to_pbgra_pixels(wic, &src)
                    });
                let _ = DestroyIcon(shfi.hIcon);
                if let Some((w, h, buf)) = out {
                    return Some((w, h, buf, false));
                }
            }
        }
    }

    if prefer_themed_png {
        let icon_dir = resolve_resources_dir().map(|r| r.join("Images").join("Icons"));
        if lower.ends_with("gemini.lnk") {
            if let Some((w, h, buf)) = icon_dir
                .as_ref()
                .and_then(|d| load_png_file_pixels(wic, &d.join("App_Gemini.png")))
                .or_else(|| load_png_bytes_pixels(wic, EMBED_ICON_GEMINI))
            {
                return Some((w, h, buf, true));
            }
        } else if lower.ends_with("wispr flow.lnk") {
            if let Some((w, h, buf)) = icon_dir
                .as_ref()
                .and_then(|d| load_png_file_pixels(wic, &d.join("App_Wispr_Flow.png")))
                .or_else(|| load_png_bytes_pixels(wic, EMBED_ICON_WISPR))
            {
                return Some((w, h, buf, true));
            }
        }
    }

    // Modern UWP/Store/AppsFolder & Start Menu items render sharpest via IShellItemImageFactory
    if lower.starts_with("shell:") {
        if let Some((w, h, buf)) = load_shell_item_pixels(wic, app_path.trim()) {
            return Some((w, h, buf, false));
        }
    }

    let resolved = resolve_executable_path(app_path);
    let wide = to_wide(&resolved);
    let mut shfi = SHFILEINFOW::default();
    let mut res = SHGetFileInfoW(
        PCWSTR(wide.as_ptr()),
        FILE_ATTRIBUTE_NORMAL,
        Some(&mut shfi),
        size_of::<SHFILEINFOW>() as u32,
        SHGFI_ICON | SHGFI_LARGEICON,
    );
    if (res == 0 || shfi.hIcon.is_invalid()) && !resolved.contains(':') {
        res = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut shfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON | SHGFI_USEFILEATTRIBUTES,
        );
    }
    if res != 0 && !shfi.hIcon.is_invalid() {
        let out = wic
            .CreateBitmapFromHICON(shfi.hIcon)
            .ok()
            .and_then(|wb| {
                let src: IWICBitmapSource = wb.into();
                wic_src_to_pbgra_pixels(wic, &src)
            });
        let _ = DestroyIcon(shfi.hIcon);
        if let Some((w, h, buf)) = out {
            return Some((w, h, buf, false));
        }
    }
    load_shell_item_pixels(wic, &resolved).map(|(w, h, buf)| (w, h, buf, false))
}

pub(crate) unsafe fn load_app_bitmap_for_path_tinted(
    wic: &IWICImagingFactory,
    rt: &ID2D1RenderTarget,
    app_path: &str,
    tint: Option<((u8, u8, u8), (u8, u8, u8))>,
) -> Option<ID2D1Bitmap> {
    let (w, h, buf, is_pre_tinted_autumn) = load_app_pixels_for_path(wic, app_path, tint.is_some())?;
    let eff_tint = if is_pre_tinted_autumn && tint == Some(AUTUMN_ICON_TINT) {
        None
    } else {
        tint
    };
    pbgra_pixels_to_d2d_tinted(rt, w, h, &buf, eff_tint)
}

pub(crate) unsafe fn load_app_bitmap_for_path(
    wic: &IWICImagingFactory,
    rt: &ID2D1RenderTarget,
    app_path: &str,
    match_theme: bool,
) -> Option<ID2D1Bitmap> {
    load_app_bitmap_for_path_tinted(wic, rt, app_path, match_theme.then_some(AUTUMN_ICON_TINT))
}