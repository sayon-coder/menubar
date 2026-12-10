//! Shared Direct2D, DirectWrite, transform, cache, layout and media-rendering primitives.
#![allow(dead_code, unused_imports)]

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::mem::size_of;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::core::{w, BOOL, Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::{
    COLORREF, FILETIME, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, SYSTEMTIME, WPARAM,
};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_OPEN,
    D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U,
    ID2D1SimplifiedGeometrySink,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1DCRenderTarget, ID2D1Factory, ID2D1Geometry,
    ID2D1LinearGradientBrush, ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES, D2D1_CAP_STYLE_ROUND,
    D2D1_COMBINE_MODE_EXCLUDE, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_DRAW_TEXT_OPTIONS_NONE,
    D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_SOFTWARE,
    D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteFactory5, IDWriteFontCollection,
    IDWriteFontSetBuilder1, IDWriteInMemoryFontFileLoader, IDWriteTextFormat, IDWriteTextLayout,
    IDWriteTextLayout1, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_FONT_WEIGHT_BOLD,
    DWRITE_FONT_WEIGHT_LIGHT, DWRITE_FONT_WEIGHT_REGULAR, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_RANGE,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory4, DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
    DXGI_QUERY_VIDEO_MEMORY_INFO,
};
use windows::Win32::Graphics::Gdi::{
    AddFontMemResourceEx, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject,
    EnumDisplayMonitors, GetMonitorInfoW, MonitorFromPoint, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP,
    HDC, HGDIOBJ, HMONITOR, HPALETTE, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeCustom,
    WICBitmapUseAlpha, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::Performance::{
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterValue,
    PdhOpenQueryW, PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GetLocalTime, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_NODEREFERENCELINKS, OPENFILENAMEW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItemImageFactory,
    KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHCreateMemStream, SHGetFileInfoW,
    SHGetKnownFolderItem, ShellExecuteW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
    SHGFI_USEFILEATTRIBUTES, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY,
    SIGDN_PARENTRELATIVEPARSING, SIIGBF, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyWindow, EnumWindows, FindWindowExW,
    FindWindowW, GetCursorPos, GetTopWindow, GetWindow, GetWindowLongPtrW, IsIconic, IsWindow,
    IsWindowVisible, KillTimer, LoadCursorW, PostMessageW, RegisterClassExW, SetCursor, SetTimer,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, UpdateLayeredWindow, WindowFromPoint,
    GWLP_HWNDPARENT,
    GWLP_USERDATA, GWL_EXSTYLE, GW_HWNDNEXT, GW_HWNDPREV, HWND_BOTTOM, HWND_NOTOPMOST, IDC_ARROW,
    IDC_HAND, IDC_SIZEALL, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER,
    SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SW_RESTORE, SW_SHOWNORMAL, ULW_ALPHA, WM_SETCURSOR,
    WM_SYSCOMMAND, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows_numerics::{Matrix3x2, Vector2};

use crate::config::{
    resolve_resources_dir, self_exe_path, AppConfig, AppShortcut, ClockAlign, ClockElemId,
    ClockElemTransform, ClockStyle, MacDockHideMode, TaskbarMode, TaskbarVizStyle,
};
use crate::dcomp_surface::DCompSwapSurface;
use crate::system_media::{CcAction, CcSnapshot, MediaSnapshot, SystemMediaEngine};
use crate::taskbar_styler::{paint_widget_elemental_fx, VizSnapshot};
use crate::theme::{
    resolve_apps_icon_tint, resolve_apps_palette, resolve_clock_palette, resolve_palette_for,
    tint_u64_key, ThemePalette, AUTUMN_ICON_TINT,
};

use crate::widget_config::{ExtWidgetId, EXT_WIDGET_COUNT};


pub(crate) use crate::bar_render_support::{
    apply_duotone_tint_pbgra,
    launch_app_path,
    load_app_bitmap_for_path,
    load_app_bitmap_for_path_tinted,
    load_app_pixels_for_path,
    load_custom_icon_file_pbgra,
    load_png_bytes_pixels,
    load_png_file_pixels,
    pbgra_pixels_to_d2d_tinted,
    trim_transparent_icon_pbgra,
    wic_src_to_d2d,
    wic_src_to_d2d_tinted,
    wic_src_to_pbgra_pixels,
    load_shell_item_pixels,
    EMBED_ICON_SETTINGS,
    EMBED_ICON_GEMINI,
    EMBED_ICON_WISPR
};

const EMBED_FONTS: [&[u8]; 9] = [
    include_bytes!(r"..\assets\fonts\Morganite Bold.ttf"),
    include_bytes!(r"..\assets\fonts\Morganite Book.ttf"),
    include_bytes!(r"..\assets\fonts\Tuesday Night.otf"),
    include_bytes!(r"..\assets\fonts\SF-Pro-Display-Light.otf"),
    include_bytes!(r"..\assets\fonts\SF-Pro-Display-Regular.otf"),
    include_bytes!(r"..\assets\fonts\SF-Pro-Display-Medium.otf"),
    include_bytes!(r"..\assets\fonts\SF-Pro-Display-Semibold.otf"),
    include_bytes!(r"..\assets\fonts\Metropolis Extra Bold.ttf"),
    include_bytes!(r"..\assets\fonts\Fivo Sans Light.otf"),
];


const PT_TO_PX_DOC_PAD: f32 = 96.0 / 72.0;
pub const PT_TO_PX: f32 = PT_TO_PX_DOC_PAD; // Rainmeter specifies FontSize in pt; DirectWrite uses DIPs (96 DPI px).
const SC_MINIMIZE_CMD: usize = 0xF020;

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn filetime_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

pub fn rgba_u8(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: a.clamp(0.0, 1.0),
    }
}

pub unsafe fn create_linear_grad(
    rt: &ID2D1RenderTarget,
    p0: (f32, f32),
    p1: (f32, f32),
    stops: &[D2D1_GRADIENT_STOP],
) -> Option<ID2D1LinearGradientBrush> {
    let coll = rt
        .CreateGradientStopCollection(stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
        .ok()?;
    let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
        startPoint: Vector2 { X: p0.0, Y: p0.1 },
        endPoint: Vector2 { X: p1.0, Y: p1.1 },
    };
    rt.CreateLinearGradientBrush(&props, None, &coll).ok()
}

struct SendFontLoader(IDWriteInMemoryFontFileLoader);
unsafe impl Send for SendFontLoader {}
unsafe impl Sync for SendFontLoader {}

struct SendFontColl(IDWriteFontCollection);
unsafe impl Send for SendFontColl {}
unsafe impl Sync for SendFontColl {}

static MEM_FONT_LOADER: OnceLock<SendFontLoader> = OnceLock::new();
static CACHED_CUSTOM_FONTS: OnceLock<Option<SendFontColl>> = OnceLock::new();
static CACHED_SYS_FONTS: OnceLock<Option<SendFontColl>> = OnceLock::new();

pub unsafe fn cached_system_font_collection(dw: &IDWriteFactory) -> Option<IDWriteFontCollection> {
    CACHED_SYS_FONTS
        .get_or_init(|| {
            let mut sys_coll: Option<IDWriteFontCollection> = None;
            let _ = dw.GetSystemFontCollection(&mut sys_coll, false);
            sys_coll.map(SendFontColl)
        })
        .as_ref()
        .map(|s| s.0.clone())
}

/// Builds (and caches process-wide) a DirectWrite private font collection from embedded @Resources\Fonts
/// bytes plus any exe-relative @Resources\Fonts overrides. Works cleanly regardless of current working
/// directory or folder relocation (zero dependency on Rainmeter installation paths).
pub unsafe fn build_custom_font_collection(dw: &IDWriteFactory) -> Option<IDWriteFontCollection> {
    CACHED_CUSTOM_FONTS
        .get_or_init(|| {
            let f5: IDWriteFactory5 = dw.cast().ok()?;
            let base_builder = f5.CreateFontSetBuilder().ok()?;
            let builder1: IDWriteFontSetBuilder1 = base_builder.cast().ok()?;
            let mut added = 0usize;

            // Optional exe-relative @Resources\Fonts override files first
            let mut disk_dirs: Vec<PathBuf> = Vec::new();
            if let Some(res) = resolve_resources_dir() {
                disk_dirs.push(res.join("Fonts"));
            }
            if let Some(dir) = self_exe_path().parent() {
                disk_dirs.push(dir.join("Fonts"));
            }
            for base in &disk_dirs {
                if let Ok(entries) = std::fs::read_dir(base) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                            if ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf") {
                                let wide = to_wide(&path.to_string_lossy());
                                if let Ok(ff) = f5.CreateFontFileReference(PCWSTR(wide.as_ptr()), None) {
                                    if builder1.AddFontFile(&ff).is_ok() {
                                        added += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                if added > 0 {
                    break;
                }
            }

            // Always register embedded fonts in-memory so Morganite / Tuesday Night / SF Pro
            // render instantaneously on cold boot even if @Resources is absent or offline.
            let loader = MEM_FONT_LOADER.get_or_init(|| {
                let l = f5
                    .CreateInMemoryFontFileLoader()
                    .expect("CreateInMemoryFontFileLoader failed");
                let _ = f5.RegisterFontFileLoader(&l);
                SendFontLoader(l)
            });
            for bytes in EMBED_FONTS {
                if let Ok(ff) = loader.0.CreateInMemoryFontFileReference(
                    dw,
                    bytes.as_ptr() as *const c_void,
                    bytes.len() as u32,
                    None,
                ) {
                    if builder1.AddFontFile(&ff).is_ok() {
                        added += 1;
                    }
                }
            }

            if added == 0 {
                return None;
            }
            let font_set = base_builder.CreateFontSet().ok()?;
            let coll1 = f5.CreateFontCollectionFromFontSet(&font_set).ok()?;
            let coll: IDWriteFontCollection = coll1.cast().ok()?;
            Some(SendFontColl(coll))
        })
        .as_ref()
        .map(|s| s.0.clone())
}

unsafe fn font_exists_in_collection(coll: &IDWriteFontCollection, family: PCWSTR) -> bool {
    let mut idx = 0u32;
    let mut exists = BOOL(0);
    coll.FindFamilyName(family, &mut idx, &mut exists).is_ok() && exists.as_bool()
}

struct CachedTfEntry {
    dw_ptr: usize,
    custom_ptr: usize,
    preferred: String,
    families: Vec<Vec<u16>>,
    size_tenths: u32,
    weight: i32,
    align: i32,
    para_align: i32,
    tf: IDWriteTextFormat,
}

thread_local! {
    static TF_CACHE: std::cell::RefCell<HashMap<u64, CachedTfEntry>> =
        std::cell::RefCell::new(HashMap::with_capacity(96));
}

/// Clears thread-local DirectWrite text format COM references prior to `CoUninitialize`.
pub fn evict_tf_cache() {
    TF_CACHE.with(|c| {
        if let Ok(mut map) = c.try_borrow_mut() {
            map.clear();
        }
    });
}

#[inline]
unsafe fn pcwstr_wide_units<'a>(p: PCWSTR) -> &'a [u16] {
    if p.0.is_null() {
        return &[];
    }
    let mut len = 0usize;
    while len < 128 && *p.0.add(len) != 0 {
        len += 1;
    }
    std::slice::from_raw_parts(p.0, len)
}

#[inline]
fn fnv1a_u64(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

unsafe fn tf_cache_hash(
    dw_ptr: usize,
    custom_ptr: usize,
    preferred: &str,
    families: &[PCWSTR],
    size_tenths: u32,
    weight: i32,
    align: i32,
    para_align: i32,
) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    h = fnv1a_u64(h, &dw_ptr.to_le_bytes());
    h = fnv1a_u64(h, &custom_ptr.to_le_bytes());
    h = fnv1a_u64(h, &size_tenths.to_le_bytes());
    h = fnv1a_u64(h, &weight.to_le_bytes());
    h = fnv1a_u64(h, &align.to_le_bytes());
    h = fnv1a_u64(h, &para_align.to_le_bytes());
    h = fnv1a_u64(h, preferred.as_bytes());
    h = fnv1a_u64(h, &[0xff]);
    for &fam in families {
        let w = pcwstr_wide_units(fam);
        let bytes = std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * 2);
        h = fnv1a_u64(h, bytes);
        h = fnv1a_u64(h, &[0xfe]);
    }
    h
}

unsafe fn tf_entry_matches(
    e: &CachedTfEntry,
    dw_ptr: usize,
    custom_ptr: usize,
    preferred: &str,
    families: &[PCWSTR],
    size_tenths: u32,
    weight: i32,
    align: i32,
    para_align: i32,
) -> bool {
    if e.dw_ptr != dw_ptr
        || e.custom_ptr != custom_ptr
        || e.size_tenths != size_tenths
        || e.weight != weight
        || e.align != align
        || e.para_align != para_align
        || e.preferred != preferred
        || e.families.len() != families.len()
    {
        return false;
    }
    for (cached_w, &fam) in e.families.iter().zip(families.iter()) {
        if cached_w.as_slice() != pcwstr_wide_units(fam) {
            return false;
        }
    }
    true
}

unsafe fn make_resolved_tf_uncached(
    dw: &IDWriteFactory,
    custom: Option<&IDWriteFontCollection>,
    families: &[PCWSTR],
    size_px: f32,
    weight: DWRITE_FONT_WEIGHT,
    align: DWRITE_TEXT_ALIGNMENT,
    para_align: DWRITE_PARAGRAPH_ALIGNMENT,
) -> Option<IDWriteTextFormat> {
    // Pass 1: try custom @Resources font collection
    if let Some(coll) = custom {
        for &family in families {
            if font_exists_in_collection(coll, family) {
                if let Ok(tf) = dw.CreateTextFormat(
                    family,
                    Some(coll),
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size_px,
                    w!("en-US"),
                ) {
                    let _ = tf.SetTextAlignment(align);
                    let _ = tf.SetParagraphAlignment(para_align);
                    return Some(tf);
                }
            }
        }
    }
    // Pass 2: fallback to Windows system fonts (cached)
    let sys_coll = cached_system_font_collection(dw);
    for &family in families {
        let valid = sys_coll
            .as_ref()
            .map(|c| font_exists_in_collection(c, family))
            .unwrap_or(false);
        if valid {
            if let Ok(tf) = dw.CreateTextFormat(
                family,
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size_px,
                w!("en-US"),
            ) {
                let _ = tf.SetTextAlignment(align);
                let _ = tf.SetParagraphAlignment(para_align);
                return Some(tf);
            }
        }
    }
    // Pass 3: guaranteed Segoe UI fallback
    if let Ok(tf) = dw.CreateTextFormat(
        w!("Segoe UI"),
        None,
        weight,
        DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_STRETCH_NORMAL,
        size_px,
        w!("en-US"),
    ) {
        let _ = tf.SetTextAlignment(align);
        let _ = tf.SetParagraphAlignment(para_align);
        return Some(tf);
    }
    None
}

unsafe fn get_or_build_cached_tf(
    dw: &IDWriteFactory,
    custom: Option<&IDWriteFontCollection>,
    preferred: &str,
    families: &[PCWSTR],
    size_px: f32,
    weight: DWRITE_FONT_WEIGHT,
    align: DWRITE_TEXT_ALIGNMENT,
    para_align: DWRITE_PARAGRAPH_ALIGNMENT,
) -> Option<IDWriteTextFormat> {
    let eff_sz = size_px.max(4.0);
    let size_tenths = (eff_sz * 10.0).round() as u32;
    let quant_sz = (size_tenths as f32 / 10.0).max(4.0);
    let dw_ptr = dw.as_raw() as usize;
    let custom_ptr = custom.map(|c| c.as_raw() as usize).unwrap_or(0);
    let trimmed = preferred.trim();
    let hash = tf_cache_hash(
        dw_ptr,
        custom_ptr,
        trimmed,
        families,
        size_tenths,
        weight.0,
        align.0,
        para_align.0,
    );

    if let Some(hit) = TF_CACHE.with(|cell| {
        let map = cell.borrow();
        if let Some(entry) = map.get(&hash) {
            if tf_entry_matches(
                entry,
                dw_ptr,
                custom_ptr,
                trimmed,
                families,
                size_tenths,
                weight.0,
                align.0,
                para_align.0,
            ) {
                // Restore default wrapping in case a previous caller set NO_WRAP.
                let _ = entry.tf.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);
                return Some(entry.tf.clone());
            }
        }
        None
    }) {
        return Some(hit);
    }

    let mut created: Option<IDWriteTextFormat> = None;
    if !trimmed.is_empty() {
        let wide: Vec<u16> = trimmed.encode_utf16().chain(std::iter::once(0)).collect();
        let p = PCWSTR(wide.as_ptr());
        if let Some(coll) = custom {
            if font_exists_in_collection(coll, p) {
                if let Ok(tf) = dw.CreateTextFormat(
                    p,
                    Some(coll),
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    quant_sz,
                    w!("en-US"),
                ) {
                    let _ = tf.SetTextAlignment(align);
                    let _ = tf.SetParagraphAlignment(para_align);
                    created = Some(tf);
                }
            }
        }
        if created.is_none() {
            if let Some(sys) = cached_system_font_collection(dw) {
                if font_exists_in_collection(&sys, p) {
                    if let Ok(tf) = dw.CreateTextFormat(
                        p,
                        None,
                        weight,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        quant_sz,
                        w!("en-US"),
                    ) {
                        let _ = tf.SetTextAlignment(align);
                        let _ = tf.SetParagraphAlignment(para_align);
                        created = Some(tf);
                    }
                }
            }
        }
    }
    if created.is_none() {
        created = make_resolved_tf_uncached(dw, custom, families, quant_sz, weight, align, para_align);
    }

    if let Some(ref tf) = created {
        let fam_vecs: Vec<Vec<u16>> = families
            .iter()
            .map(|&f| pcwstr_wide_units(f).to_vec())
            .collect();
        TF_CACHE.with(|cell| {
            let mut map = cell.borrow_mut();
            if map.len() >= 192 {
                map.clear();
            }
            map.insert(
                hash,
                CachedTfEntry {
                    dw_ptr,
                    custom_ptr,
                    preferred: trimmed.to_string(),
                    families: fam_vecs,
                    size_tenths,
                    weight: weight.0,
                    align: align.0,
                    para_align: para_align.0,
                    tf: tf.clone(),
                },
            );
        });
    }
    created
}

pub unsafe fn make_resolved_tf(
    dw: &IDWriteFactory,
    custom: Option<&IDWriteFontCollection>,
    families: &[PCWSTR],
    size_px: f32,
    weight: DWRITE_FONT_WEIGHT,
    align: DWRITE_TEXT_ALIGNMENT,
    para_align: DWRITE_PARAGRAPH_ALIGNMENT,
) -> Option<IDWriteTextFormat> {
    get_or_build_cached_tf(dw, custom, "", families, size_px, weight, align, para_align)
}

pub unsafe fn make_resolved_tf_named(
    dw: &IDWriteFactory,
    custom: Option<&IDWriteFontCollection>,
    preferred: &str,
    fallbacks: &[PCWSTR],
    size_px: f32,
    weight: DWRITE_FONT_WEIGHT,
    align: DWRITE_TEXT_ALIGNMENT,
    para_align: DWRITE_PARAGRAPH_ALIGNMENT,
) -> Option<IDWriteTextFormat> {
    get_or_build_cached_tf(dw, custom, preferred, fallbacks, size_px, weight, align, para_align)
}

thread_local! {
    static ACTIVE_ELEM_STACK: std::cell::Cell<([ClockElemTransform; 4], usize)> =
        const { std::cell::Cell::new(([ClockElemTransform {
            dx: 0,
            dy: 0,
            scale_pct: 100,
            rot_deg: 0,
            color_rgb: None,
            font_scale_pct: 100,
            visible: true,
            color2_rgb: None,
            gradient_angle: 135,
            shadow_blur: 0,
            glow_rgb: None,
            border_width: 0,
            border_rgb: None,
        }; 4], 0)) };
}

#[inline]
pub(crate) fn current_active_elem_tr() -> Option<ClockElemTransform> {
    ACTIVE_ELEM_STACK.with(|c| {
        let (arr, len) = c.get();
        if len > 0 {
            Some(arr[(len - 1).min(3)])
        } else {
            None
        }
    })
}

#[inline]
pub fn grad_endpoints_for_rect(rect: (f32, f32, f32, f32), angle_deg: u16) -> ((f32, f32), (f32, f32)) {
    let (x0, y0, x1, y1) = rect;
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hw = ((x1 - x0) * 0.5).max(1.0);
    let hh = ((y1 - y0) * 0.5).max(1.0);
    let rad = (angle_deg as f32).to_radians();
    let (s, c) = rad.sin_cos();
    ((cx - c * hw, cy - s * hh), (cx + c * hw, cy + s * hh))
}

pub unsafe fn draw_shadowed_text(
    rt: &ID2D1RenderTarget,
    text: &str,
    tf: &IDWriteTextFormat,
    rc: D2D_RECT_F,
    br: &ID2D1SolidColorBrush,
    shadow_br: Option<&ID2D1SolidColorBrush>,
    shadow_off: f32,
    clip: bool,
) {
    let wide = to_wide(text);
    let len = wide.len().saturating_sub(1);
    let opts = if clip {
        D2D1_DRAW_TEXT_OPTIONS_CLIP
    } else {
        D2D1_DRAW_TEXT_OPTIONS_NONE
    };
    let active_tr = current_active_elem_tr();
    if let Some(tr) = active_tr {
        if tr.shadow_blur > 0 {
            let blur_r = (tr.shadow_blur as f32 * 0.45).clamp(0.8, 11.0);
            let glow_u32 = tr.glow_rgb.or(tr.color_rgb).unwrap_or(0x00E5FF);
            let (gr, gg, gb) = crate::theme::u32_to_rgb(glow_u32);
            if let Ok(g_outer) = rt.CreateSolidColorBrush(&rgba_u8(gr, gg, gb, 0.14), None) {
                for (ox, oy) in [
                    (-blur_r, 0.0),
                    (blur_r, 0.0),
                    (0.0, -blur_r),
                    (0.0, blur_r),
                ] {
                    let g_rc = D2D_RECT_F {
                        left: rc.left + ox,
                        top: rc.top + oy,
                        right: rc.right + ox,
                        bottom: rc.bottom + oy,
                    };
                    rt.DrawText(&wide[..len], tf, &g_rc, &g_outer, opts, DWRITE_MEASURING_MODE_NATURAL);
                }
            }
            let inner_r = blur_r * 0.48;
            if let Ok(g_inner) = rt.CreateSolidColorBrush(&rgba_u8(gr, gg, gb, 0.26), None) {
                for (ox, oy) in [
                    (-inner_r, -inner_r),
                    (inner_r, -inner_r),
                    (-inner_r, inner_r),
                    (inner_r, inner_r),
                ] {
                    let g_rc = D2D_RECT_F {
                        left: rc.left + ox,
                        top: rc.top + oy,
                        right: rc.right + ox,
                        bottom: rc.bottom + oy,
                    };
                    rt.DrawText(&wide[..len], tf, &g_rc, &g_inner, opts, DWRITE_MEASURING_MODE_NATURAL);
                }
            }
        }
    }
    if let Some(sb) = shadow_br {
        let s_rc = D2D_RECT_F {
            left: rc.left + shadow_off,
            top: rc.top + shadow_off,
            right: rc.right + shadow_off,
            bottom: rc.bottom + shadow_off,
        };
        rt.DrawText(&wide[..len], tf, &s_rc, sb, opts, DWRITE_MEASURING_MODE_NATURAL);
    }
    if let Some(tr) = active_tr {
        if let Some((c1, c2)) = tr.gradient_rgb() {
            let (r1, g1, b1) = crate::theme::u32_to_rgb(c1);
            let (r2, g2, b2) = crate::theme::u32_to_rgb(c2);
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: rgba_u8(r1, g1, b1, 1.0) },
                D2D1_GRADIENT_STOP { position: 1.0, color: rgba_u8(r2, g2, b2, 1.0) },
            ];
            let (p0, p1) = grad_endpoints_for_rect((rc.left, rc.top, rc.right, rc.bottom), tr.gradient_angle);
            if let Some(grad_br) = create_linear_grad(rt, p0, p1, &stops) {
                rt.DrawText(&wide[..len], tf, &rc, &grad_br, opts, DWRITE_MEASURING_MODE_NATURAL);
                return;
            }
        }
    }
    rt.DrawText(&wide[..len], tf, &rc, br, opts, DWRITE_MEASURING_MODE_NATURAL);
}

unsafe fn draw_layout_with_shadow(
    rt: &ID2D1RenderTarget,
    layout: &IDWriteTextLayout,
    x: f32,
    y: f32,
    br: &ID2D1SolidColorBrush,
    shadow_br: Option<&ID2D1SolidColorBrush>,
    shadow_off: f32,
) {
    let active_tr = current_active_elem_tr();
    if let Some(tr) = active_tr {
        if tr.shadow_blur > 0 {
            let blur_r = (tr.shadow_blur as f32 * 0.45).clamp(0.8, 11.0);
            let glow_u32 = tr.glow_rgb.or(tr.color_rgb).unwrap_or(0x00E5FF);
            let (gr, gg, gb) = crate::theme::u32_to_rgb(glow_u32);
            if let Ok(g_br) = rt.CreateSolidColorBrush(&rgba_u8(gr, gg, gb, 0.20), None) {
                for (ox, oy) in [
                    (-blur_r, 0.0),
                    (blur_r, 0.0),
                    (0.0, -blur_r),
                    (0.0, blur_r),
                ] {
                    rt.DrawTextLayout(
                        Vector2 { X: x + ox, Y: y + oy },
                        layout,
                        &g_br,
                        D2D1_DRAW_TEXT_OPTIONS_NONE,
                    );
                }
            }
        }
    }
    if let Some(sb) = shadow_br {
        rt.DrawTextLayout(
            Vector2 { X: x + shadow_off, Y: y + shadow_off },
            layout,
            sb,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
        );
    }
    if let Some(tr) = active_tr {
        if let (Some(c1), Some(c2)) = (tr.color_rgb, tr.color2_rgb) {
            let (r1, g1, b1) = crate::theme::u32_to_rgb(c1);
            let (r2, g2, b2) = crate::theme::u32_to_rgb(c2);
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: rgba_u8(r1, g1, b1, 1.0) },
                D2D1_GRADIENT_STOP { position: 1.0, color: rgba_u8(r2, g2, b2, 1.0) },
            ];
            let w = layout.GetMaxWidth().max(40.0);
            let h = layout.GetMaxHeight().max(32.0);
            let (p0, p1) = grad_endpoints_for_rect((x, y, x + w, y + h), tr.gradient_angle);
            if let Some(grad_br) = create_linear_grad(rt, p0, p1, &stops) {
                rt.DrawTextLayout(Vector2 { X: x, Y: y }, layout, &grad_br, D2D1_DRAW_TEXT_OPTIONS_NONE);
                return;
            }
        }
    }
    rt.DrawTextLayout(Vector2 { X: x, Y: y }, layout, br, D2D1_DRAW_TEXT_OPTIONS_NONE);
}

pub fn derive_app_name(path: &str) -> String {
    let lower = path.trim().to_ascii_lowercase();
    if lower == "ms-settings:" {
        return "Settings".to_string();
    }
    if lower == "explorer.exe" {
        return "Files".to_string();
    }
    Path::new(path.trim())
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("App")
        .to_string()
}

pub fn pick_app_file(owner: HWND) -> Option<String> {
    let mut buf = vec![0u16; 520];
    let filter = to_wide("Apps & Shortcuts (*.exe;*.lnk;*.url)\0*.exe;*.lnk;*.url\0All Files (*.*)\0*.*\0");
    let title = to_wide("Select App, Shortcut, or URL to Add");
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        lpstrTitle: PCWSTR(title.as_ptr()),
        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_NODEREFERENCELINKS,
        ..Default::default()
    };
    let ok = unsafe { GetOpenFileNameW(&mut ofn).as_bool() };
    if ok {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let s = String::from_utf16_lossy(&buf[..end]).trim().to_string();
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}


#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledAppInfo {
    pub name: String,
    pub path: String,
}

unsafe fn pwstr_to_string_free(p: PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *p.0.add(len) != 0 {
        len += 1;
    }
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p.0, len));
    CoTaskMemFree(Some(p.0 as *const c_void));
    s
}

/// Enumerates all installed applications visible in Windows `Applications` (`shell:AppsFolder`),
/// including Store/UWP/MSIX packages, Electron/Squirrel apps, and Start Menu Win32 shortcuts.
pub fn enumerate_installed_apps() -> Vec<InstalledAppInfo> {
    unsafe {
        let com_ok = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let mut out: Vec<InstalledAppInfo> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();

        if let Ok(folder) =
            SHGetKnownFolderItem::<IShellItem>(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None)
        {
            if let Ok(enum_items) = folder.BindToHandler::<_, IEnumShellItems>(None, &BHID_EnumItems)
            {
                let mut batch: [Option<IShellItem>; 32] = std::array::from_fn(|_| None);
                loop {
                    let mut fetched = 0u32;
                    let hr = enum_items.Next(&mut batch, Some(&mut fetched));
                    let count = fetched as usize;
                    if count == 0 {
                        break;
                    }
                    for item_opt in &mut batch[..count] {
                        if let Some(item) = item_opt.take() {
                            let name = item
                                .GetDisplayName(SIGDN_NORMALDISPLAY)
                                .ok()
                                .map(|p| pwstr_to_string_free(p).trim().to_string())
                                .unwrap_or_default();
                            if name.is_empty() {
                                continue;
                            }
                            let rel = item
                                .GetDisplayName(SIGDN_PARENTRELATIVEPARSING)
                                .ok()
                                .map(|p| pwstr_to_string_free(p).trim().to_string())
                                .unwrap_or_default();
                            let abs = item
                                .GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)
                                .ok()
                                .map(|p| pwstr_to_string_free(p).trim().to_string())
                                .unwrap_or_default();

                            // Skip bare web documentation URLs often dumped into Start Menu folders
                            let low_rel = rel.to_ascii_lowercase();
                            let low_abs = abs.to_ascii_lowercase();
                            if low_rel.starts_with("http://")
                                || low_rel.starts_with("https://")
                                || low_abs.starts_with("http://")
                                || low_abs.starts_with("https://")
                            {
                                continue;
                            }

                            let launch_path = if !rel.is_empty() {
                                if rel.contains(":\\") || rel.starts_with("\\\\") {
                                    rel
                                } else {
                                    format!(r"shell:AppsFolder\{}", rel)
                                }
                            } else if !abs.is_empty() {
                                abs
                            } else {
                                continue;
                            };

                            let dedup_key = format!(
                                "{}|{}",
                                name.to_ascii_lowercase(),
                                launch_path.to_ascii_lowercase()
                            );
                            if seen.insert(dedup_key) {
                                out.push(InstalledAppInfo {
                                    name,
                                    path: launch_path,
                                });
                            }
                        }
                    }
                    if hr.is_err() || count < batch.len() {
                        break;
                    }
                }
            }
        }

        out.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
        if com_ok {
            CoUninitialize();
        }
        out
    }
}















pub struct AppIconPool {
    cache: HashMap<String, Option<ID2D1Bitmap>>,
}

impl AppIconPool {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    pub fn invalidate(&mut self) {
        self.cache.clear();
    }

    pub fn get(&self, path: &str) -> Option<&ID2D1Bitmap> {
        self.cache.get(path)?.as_ref()
    }

    pub unsafe fn sync_paths(
        &mut self,
        paths: &[&str],
        wic: Option<&IWICImagingFactory>,
        rt: &ID2D1RenderTarget,
    ) {
        let Some(w) = wic else {
            return;
        };
        if self.cache.len() >= 96 {
            self.cache.clear();
        }
        for &p in paths {
            if !self.cache.contains_key(p) {
                let bmp = load_app_bitmap_for_path(w, rt, p, false);
                self.cache.insert(p.to_string(), bmp);
            }
        }
    }
}

struct CachedAppIconSlot {
    path: String,
    prefer_themed_png: bool,
    raw_pixels: Option<(u32, u32, Vec<u8>, bool)>,
    tint_key: u64,
    bmp: Option<ID2D1Bitmap>,
}

pub struct AppIconCache {
    slots: Vec<Option<CachedAppIconSlot>>,
}

impl AppIconCache {
    pub fn new() -> Self {
        Self { slots: Vec::new() }
    }

    pub fn invalidate(&mut self) {
        self.slots.clear();
    }

    pub fn slot(&self, idx: usize) -> Option<&ID2D1Bitmap> {
        self.slots.get(idx)?.as_ref()?.bmp.as_ref()
    }

    pub unsafe fn sync_apps(
        &mut self,
        apps: &[AppShortcut],
        wic: Option<&IWICImagingFactory>,
        rt: &ID2D1RenderTarget,
        tint: Option<((u8, u8, u8), (u8, u8, u8))>,
    ) {
        let target_key = tint_u64_key(tint);
        let prefer_themed_png = tint.is_some();
        self.slots.resize_with(apps.len(), || None);
        for (idx, app) in apps.iter().enumerate() {
            let need_shell_load = match &self.slots[idx] {
                Some(entry) => {
                    entry.path != app.path || entry.prefer_themed_png != prefer_themed_png
                }
                None => true,
            };
            if need_shell_load {
                if let Some(w) = wic {
                    let raw_pixels = load_app_pixels_for_path(w, &app.path, prefer_themed_png);
                    let bmp = raw_pixels.as_ref().and_then(|(pw, ph, buf, pre_autumn)| {
                        let eff_tint = if *pre_autumn && tint == Some(AUTUMN_ICON_TINT) {
                            None
                        } else {
                            tint
                        };
                        pbgra_pixels_to_d2d_tinted(rt, *pw, *ph, buf, eff_tint)
                    });
                    // Cache both hits and misses (None) so missing icons never repeat Shell COM lookups per frame.
                    self.slots[idx] = Some(CachedAppIconSlot {
                        path: app.path.clone(),
                        prefer_themed_png,
                        raw_pixels,
                        tint_key: target_key,
                        bmp,
                    });
                }
            } else if let Some(entry) = self.slots[idx].as_mut() {
                if entry.tint_key != target_key {
                    // Pure in-RAM duotone re-tint: zero Shell COM IPC or disk reads during Hue slider drags!
                    entry.bmp = entry.raw_pixels.as_ref().and_then(|(pw, ph, buf, pre_autumn)| {
                        let eff_tint = if *pre_autumn && tint == Some(AUTUMN_ICON_TINT) {
                            None
                        } else {
                            tint
                        };
                        pbgra_pixels_to_d2d_tinted(rt, *pw, *ph, buf, eff_tint)
                    });
                    entry.tint_key = target_key;
                }
            }
        }
    }
}

/// Zero-allocation deterministic FNV-1a key builder for cached widget foreground bitmaps.
pub struct FgKeyHasher(u64);

impl FgKeyHasher {
    #[inline]
    pub fn new(tag: u64) -> Self {
        let mut h = Self(0xcbf2_9ce4_8422_2325);
        h.mix_u64(tag);
        h
    }

    #[inline]
    pub fn mix_u64(&mut self, mut v: u64) {
        for _ in 0..8 {
            self.0 ^= (v & 0xFF) as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
            v >>= 8;
        }
    }

    #[inline]
    pub fn mix_usize(&mut self, v: usize) {
        self.mix_u64(v as u64);
    }

    #[inline]
    pub fn mix_i32(&mut self, v: i32) {
        self.mix_u64(v as u32 as u64);
    }

    #[inline]
    pub fn mix_u8(&mut self, v: u8) {
        self.0 ^= v as u64;
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
    }

    #[inline]
    pub fn mix_bool(&mut self, v: bool) {
        self.mix_u8(if v { 1 } else { 0 });
    }

    #[inline]
    pub fn mix_f32(&mut self, v: f32) {
        self.mix_u64(v.to_bits() as u64);
    }

    #[inline]
    pub fn mix_bytes(&mut self, bytes: &[u8]) {
        self.mix_usize(bytes.len());
        for &b in bytes {
            self.0 ^= b as u64;
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01B3);
        }
    }

    #[inline]
    pub fn mix_str(&mut self, s: &str) {
        self.mix_bytes(s.as_bytes());
    }

    #[inline]
    pub fn mix_rgb(&mut self, rgb: (u8, u8, u8)) {
        self.mix_u64(((rgb.0 as u64) << 16) | ((rgb.1 as u64) << 8) | (rgb.2 as u64));
    }

    #[inline]
    pub fn mix_pal(&mut self, pal: &ThemePalette) {
        self.mix_rgb(pal.accent);
        self.mix_rgb(pal.accent_light);
        self.mix_rgb(pal.accent_deep);
        self.mix_rgb(pal.rim);
        self.mix_rgb(pal.text_primary);
        self.mix_rgb(pal.text_muted);
        self.mix_rgb(pal.glass_top);
        self.mix_rgb(pal.glass_bot);
    }

    #[inline]
    pub fn mix_tr(&mut self, tr: &ClockElemTransform) {
        self.mix_i32(tr.dx as i32);
        self.mix_i32(tr.dy as i32);
        self.mix_u64(tr.scale_pct as u64);
        self.mix_i32(tr.rot_deg as i32);
        self.mix_u64(tr.color_rgb.map(|c| c as u64 | (1u64 << 32)).unwrap_or(0));
        self.mix_u64(tr.font_scale_pct as u64);
        self.mix_bool(tr.visible);
        self.mix_u64(tr.color2_rgb.map(|c| c as u64 | (1u64 << 32)).unwrap_or(0));
        self.mix_u64(tr.gradient_angle as u64);
        self.mix_u8(tr.shadow_blur);
        self.mix_u64(tr.glow_rgb.map(|c| c as u64 | (1u64 << 32)).unwrap_or(0));
        self.mix_u8(tr.border_width);
        self.mix_u64(tr.border_rgb.map(|c| c as u64 | (1u64 << 32)).unwrap_or(0));
    }

    pub fn mix_horology(&mut self, hp: &crate::horology_pbr::HorologyPartConfig) {
        self.mix_u8(hp.bezel_finish.map(|f| f as u8 + 1).unwrap_or(0));
        self.mix_u64(hp.bezel_rgb.map(|c| c as u64 | (1u64 << 32)).unwrap_or(0));
        self.mix_u8(hp.dial_finish.map(|f| f as u8 + 1).unwrap_or(0));
        self.mix_u64(hp.dial_rgb.map(|c| c as u64 | (1u64 << 32)).unwrap_or(0));
        self.mix_u64(hp.hands_rgb.map(|c| c as u64 | (1u64 << 32)).unwrap_or(0));
        self.mix_u64(hp.lume_rgb.map(|c| c as u64 | (1u64 << 32)).unwrap_or(0));
        self.mix_u8(hp.glare_pct);
        self.mix_bool(hp.show_screws);
        self.mix_bool(hp.show_needle_shadows);
    }

    #[inline]
    pub fn finish(self) -> u64 {
        if self.0 == 0 { 1 } else { self.0 }
    }
}

/// Offscreen `ID2D1BitmapRenderTarget` cache slot for static widget typography & vector UI.
/// Keeps card plates and ambient FX animating on the live render target at 32 FPS while
/// avoiding per-frame DirectWrite shaping (`CreateTextLayout` / `DrawText`) churn.
#[derive(Default)]
pub struct WidgetFgCacheSlot {
    key: u64,
    rt_ptr: usize,
    cache_gen: u64,
    pad: f32,
    aw: f32,
    ah: f32,
    pix_w: u32,
    pix_h: u32,
    compat_rt: Option<windows::Win32::Graphics::Direct2D::ID2D1BitmapRenderTarget>,
    bmp: Option<ID2D1Bitmap>,
}

impl WidgetFgCacheSlot {
    fn evict_compat_rt_caches(&self) {
        if let Some(ref crt) = self.compat_rt {
            let crt_rt: &ID2D1RenderTarget = crt;
            crate::realistic_pbr::evict_rt(crt_rt);
            crate::horology_pbr::evict_rt(crt_rt);
            crate::taskbar_styler::evict_styler_rt(crt_rt);
            crate::dock_themes::evict_luxury_hud_rt(crt_rt);
        }
    }

    pub fn clear(&mut self) {
        self.evict_compat_rt_caches();
        self.key = 0;
        self.rt_ptr = 0;
        self.pad = 0.0;
        self.pix_w = 0;
        self.pix_h = 0;
        self.bmp = None;
        self.compat_rt = None;
    }

    pub unsafe fn draw_cached<F>(
        &mut self,
        rt: &ID2D1RenderTarget,
        cache_gen: u64,
        key: u64,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        margin: f32,
        draw_fn: F,
    ) where
        F: FnMut(&ID2D1RenderTarget),
    {
        self.draw_cached_with_interp(
            rt,
            cache_gen,
            key,
            x,
            y,
            w,
            h,
            margin,
            windows::Win32::Graphics::Direct2D::D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            draw_fn,
        );
    }

    pub unsafe fn draw_cached_with_interp<F>(
        &mut self,
        rt: &ID2D1RenderTarget,
        cache_gen: u64,
        key: u64,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        margin: f32,
        interp: windows::Win32::Graphics::Direct2D::D2D1_BITMAP_INTERPOLATION_MODE,
        mut draw_fn: F,
    ) where
        F: FnMut(&ID2D1RenderTarget),
    {
        let rt_ptr = rt.as_raw() as usize;
        // Translation-invariant local bitmap bounds: (x, y) always renders at (pad, pad)
        // inside the offscreen bitmap so dragging a widget across the screen hits cache
        // with zero DirectWrite re-rasterization or compatible RT reallocation.
        let pad = margin.ceil().max(0.0);
        let req_w = (w + pad * 2.0).ceil().max(1.0);
        let req_h = (h + pad * 2.0).ceil().max(1.0);
        let (mut dpi_x, mut dpi_y) = (96.0f32, 96.0f32);
        rt.GetDpi(&mut dpi_x, &mut dpi_y);
        let req_pw = ((req_w * dpi_x) / 96.0).round().max(1.0) as u32;
        let req_ph = ((req_h * dpi_y) / 96.0).round().max(1.0) as u32;

        let hit = self.key == key
            && self.key != 0
            && self.rt_ptr == rt_ptr
            && self.cache_gen == cache_gen
            && self.pix_w == req_pw
            && self.pix_h == req_ph
            && self.pad.to_bits() == pad.to_bits()
            && self.bmp.is_some();

        if hit {
            if let Some(ref bmp) = self.bmp {
                let dst_x = x - self.pad;
                let dst_y = y - self.pad;
                let dst = D2D_RECT_F {
                    left: dst_x,
                    top: dst_y,
                    right: dst_x + self.aw,
                    bottom: dst_y + self.ah,
                };
                let src = D2D_RECT_F {
                    left: 0.0,
                    top: 0.0,
                    right: self.aw,
                    bottom: self.ah,
                };
                rt.DrawBitmap(bmp, Some(&dst), 1.0, interp, Some(&src));
                return;
            }
        }

        let need_new_compat = self.compat_rt.is_none()
            || self.rt_ptr != rt_ptr
            || self.cache_gen != cache_gen
            || self.pix_w != req_pw
            || self.pix_h != req_ph;

        if need_new_compat {
            self.evict_compat_rt_caches();
            self.bmp = None;
            self.compat_rt = None;
            let sz = D2D_SIZE_F {
                width: req_w,
                height: req_h,
            };
            match rt.CreateCompatibleRenderTarget(
                Some(&sz),
                None,
                None,
                windows::Win32::Graphics::Direct2D::D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE,
            ) {
                Ok(crt) => {
                    self.compat_rt = Some(crt);
                }
                Err(_) => {
                    self.clear();
                    draw_fn(rt);
                    return;
                }
            }
        }

        if let Some(ref crt) = self.compat_rt {
            let crt_rt: &ID2D1RenderTarget = crt;
            crt_rt.BeginDraw();
            let transparent = D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            };
            crt_rt.Clear(Some(&transparent));
            crt_rt.SetTextAntialiasMode(rt.GetTextAntialiasMode());
            crt_rt.SetTransform(&Matrix3x2::translation(pad - x, pad - y));
            draw_fn(crt_rt);
            crt_rt.SetTransform(&Matrix3x2::identity());
            let end_ok = crt_rt.EndDraw(None, None).is_ok();
            if end_ok {
                if let Ok(bmp) = crt.GetBitmap() {
                    let actual = bmp.GetSize();
                    self.key = key;
                    self.rt_ptr = rt_ptr;
                    self.cache_gen = cache_gen;
                    self.pad = pad;
                    self.aw = actual.width;
                    self.ah = actual.height;
                    self.pix_w = req_pw;
                    self.pix_h = req_ph;
                    let dst_x = x - pad;
                    let dst_y = y - pad;
                    let dst = D2D_RECT_F {
                        left: dst_x,
                        top: dst_y,
                        right: dst_x + actual.width,
                        bottom: dst_y + actual.height,
                    };
                    let src = D2D_RECT_F {
                        left: 0.0,
                        top: 0.0,
                        right: actual.width,
                        bottom: actual.height,
                    };
                    rt.DrawBitmap(&bmp, Some(&dst), 1.0, interp, Some(&src));
                    self.bmp = Some(bmp);
                    return;
                }
            }
        }

        self.clear();
        draw_fn(rt);
    }
}

pub struct WidgetFgBmpCache {
    pub cache_gen: u64,
    pub clock: WidgetFgCacheSlot,
    pub clock_sec: [WidgetFgCacheSlot; 2],
    pub apps: WidgetFgCacheSlot,
    pub vitals: WidgetFgCacheSlot,
    pub cc: WidgetFgCacheSlot,
    pub music: WidgetFgCacheSlot,
    pub ext: [WidgetFgCacheSlot; EXT_WIDGET_COUNT],
}

impl Default for WidgetFgBmpCache {
    fn default() -> Self {
        Self {
            cache_gen: 1,
            clock: WidgetFgCacheSlot::default(),
            clock_sec: [WidgetFgCacheSlot::default(), WidgetFgCacheSlot::default()],
            apps: WidgetFgCacheSlot::default(),
            vitals: WidgetFgCacheSlot::default(),
            cc: WidgetFgCacheSlot::default(),
            music: WidgetFgCacheSlot::default(),
            ext: std::array::from_fn(|_| WidgetFgCacheSlot::default()),
        }
    }
}

impl WidgetFgBmpCache {
    pub fn clear(&mut self) {
        self.cache_gen = self.cache_gen.wrapping_add(1).max(1);
        self.clock.clear();
        for s in &mut self.clock_sec {
            s.clear();
        }
        self.apps.clear();
        self.vitals.clear();
        self.cc.clear();
        self.music.clear();
        for slot in &mut self.ext {
            slot.clear();
        }
    }
}

/// Computes the extra bounding margin required by Pen Canvas per-element offsets/scales.
pub fn elem_transforms_pad(transforms: &[ClockElemTransform], s: f32) -> f32 {
    let mut max_off = 0.0f32;
    for tr in transforms {
        if tr.visible {
            let off = (tr.dx.abs().max(tr.dy.abs()) as f32) * s;
            let scale_extra = ((tr.scale_pct as f32 / 100.0) - 1.0).max(0.0) * 48.0 * s;
            max_off = max_off.max(off + scale_extra);
        }
    }
    max_off
}

/// Builds a tight axis-aligned clip rectangle around a widget (respecting Pen Canvas element
/// offsets) so GPU rasterization and glows never span across the full-monitor overlay surface.
pub fn widget_clip_rect_with_transforms(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    base_pad: f32,
    transforms: &[ClockElemTransform],
    s: f32,
) -> D2D_RECT_F {
    let mut x0 = x - base_pad;
    let mut y0 = y - base_pad;
    let mut x1 = x + w + base_pad;
    let mut y1 = y + h + base_pad;
    for tr in transforms {
        if tr.visible && (tr.dx != 0 || tr.dy != 0 || tr.scale_pct != 100) {
            let tx = tr.dx as f32 * s;
            let ty = tr.dy as f32 * s;
            let epad = base_pad * (tr.scale_pct as f32 / 100.0).max(1.0);
            x0 = x0.min(x + tx - epad);
            y0 = y0.min(y + ty - epad);
            x1 = x1.max(x + w + tx + epad);
            y1 = y1.max(y + h + ty + epad);
        }
    }
    D2D_RECT_F {
        left: x0.floor(),
        top: y0.floor(),
        right: x1.ceil(),
        bottom: y1.ceil(),
    }
}

fn widget_viz_has_active_motion(
    fx_viz: Option<&VizSnapshot>,
    live_material_anim: bool,
) -> bool {
    fx_viz
        .map(|v| {
            v.hover_mix > 0.004
                || v.hover_active
                || v.ripples.iter().any(|r| r.active)
                || (live_material_anim && v.phase > 0.0001)
        })
        .unwrap_or(false)
}

pub fn dt_logical_size(cfg: &AppConfig) -> (f32, f32) {
    match cfg.dt_style {
        ClockStyle::Island => (372.0, 74.0),
        ClockStyle::SplitStack => (300.0, 168.0),
        ClockStyle::BauhausGeo => (356.0, 148.0),
        ClockStyle::ArtDecoGilded => (368.0, 148.0),
        ClockStyle::GlassRibbon => (378.0, 114.0),
        ClockStyle::ChronoDial => (372.0, 148.0),
        ClockStyle::OrbitalEclipse => (364.0, 152.0),
        ClockStyle::SunDialHorizon => (372.0, 148.0),
        ClockStyle::FlipMech => (374.0, 132.0),
        ClockStyle::NixieTube => (378.0, 138.0),
        ClockStyle::RetroCasio => (360.0, 132.0),
        ClockStyle::SwissChronometer => (378.0, 152.0),
        ClockStyle::BraunIndustrial => (374.0, 146.0),
        ClockStyle::WaterCausticsClock => (376.0, 142.0),
        ClockStyle::ZenMistClock => (376.0, 138.0),
        ClockStyle::LeatherFieldClock => (378.0, 146.0),
        ClockStyle::WalnutDeskClock => (376.0, 142.0),
        ClockStyle::RainWindowClock => (376.0, 144.0),
        ClockStyle::AbyssalTrenchClock => (376.0, 144.0),
        ClockStyle::GlacierIceClock => (376.0, 142.0),
        ClockStyle::CarbonSteelClock => (378.0, 148.0),
        ClockStyle::GoldenHourClock => (376.0, 144.0),
        ClockStyle::AlpineMistClock => (376.0, 140.0),
        s if s.horology_theme().is_some() => (386.0, 156.0),
        _ => (372.0, 136.0),
    }
}

#[inline]
pub fn resolve_elem_grad_colors(
    tr: Option<&ClockElemTransform>,
    alpha: f32,
    def1: D2D1_COLOR_F,
    def2: D2D1_COLOR_F,
) -> (D2D1_COLOR_F, D2D1_COLOR_F, u16) {
    let a = alpha.clamp(0.0, 1.0);
    if let Some(t) = tr {
        let ang = t.gradient_angle;
        if let Some(c1) = t.color_rgb {
            let (r1, g1, b1) = crate::theme::u32_to_rgb(c1);
            let col1 = rgba_u8(r1, g1, b1, a);
            let col2 = if let Some(c2) = t.color2_rgb {
                let (r2, g2, b2) = crate::theme::u32_to_rgb(c2);
                rgba_u8(r2, g2, b2, a)
            } else {
                let r2 = ((r1 as u16 + 48).min(255)) as u8;
                let g2 = ((g1 as u16 + 48).min(255)) as u8;
                let b2 = ((b1 as u16 + 48).min(255)) as u8;
                rgba_u8(r2, g2, b2, a)
            };
            return (col1, col2, ang);
        } else if let Some(c2) = t.color2_rgb {
            let (r2, g2, b2) = crate::theme::u32_to_rgb(c2);
            return (def1, rgba_u8(r2, g2, b2, a), ang);
        }
    }
    (def1, def2, 135)
}

#[inline]
pub fn resolve_card_plate_colors(
    tr: &ClockElemTransform,
    pal: &ThemePalette,
    base_top_a: f32,
    base_bot_a: f32,
    base_rim_a: f32,
) -> (D2D1_COLOR_F, D2D1_COLOR_F, D2D1_COLOR_F, u16) {
    let has_custom_fill = tr.color_rgb.is_some() || tr.color2_rgb.is_some();
    let eff_top_a = if has_custom_fill {
        base_top_a.max(0.46)
    } else {
        base_top_a
    }
    .clamp(0.0, 0.94);
    let eff_bot_a = if has_custom_fill {
        base_bot_a.max(0.32)
    } else {
        base_bot_a
    }
    .clamp(0.0, 0.90);

    let top_col = match tr.color_rgb {
        Some(c1) => {
            let (r, g, b) = crate::theme::u32_to_rgb(c1);
            rgba_u8(r, g, b, eff_top_a)
        }
        None => pal.glass_top_col(eff_top_a),
    };
    let bot_col = match tr.color2_rgb {
        Some(c2) => {
            let (r, g, b) = crate::theme::u32_to_rgb(c2);
            rgba_u8(r, g, b, eff_bot_a)
        }
        None => match tr.color_rgb {
            Some(c1) => {
                let (r, g, b) = crate::theme::u32_to_rgb(c1);
                rgba_u8(
                    ((r as f32) * 0.62) as u8,
                    ((g as f32) * 0.62) as u8,
                    ((b as f32) * 0.62) as u8,
                    eff_bot_a,
                )
            }
            None => pal.glass_bot_col(eff_bot_a),
        },
    };
    let rim_col = match tr.border_rgb {
        Some(bc) => {
            let (r, g, b) = crate::theme::u32_to_rgb(bc);
            rgba_u8(r, g, b, base_rim_a.max(0.55).clamp(0.0, 1.0))
        }
        None => match tr.color_rgb {
            Some(c1) => {
                let (r, g, b) = crate::theme::u32_to_rgb(c1);
                rgba_u8(
                    (r as u16 + 72).min(255) as u8,
                    (g as u16 + 72).min(255) as u8,
                    (b as u16 + 72).min(255) as u8,
                    base_rim_a.max(0.42).clamp(0.0, 1.0),
                )
            }
            None => pal.rim_col(base_rim_a),
        },
    };
    (top_col, bot_col, rim_col, tr.gradient_angle)
}

#[inline]
pub(crate) fn rim_gradient_stops(
    tr: &ClockElemTransform,
    pal: &ThemePalette,
    rim_c: D2D1_COLOR_F,
    r_base: f32,
) -> [D2D1_GRADIENT_STOP; 3] {
    if tr.border_rgb.is_some() || tr.color_rgb.is_some() {
        let mid_c = D2D1_COLOR_F {
            r: (rim_c.r * 0.72 + 0.28).min(1.0),
            g: (rim_c.g * 0.72 + 0.28).min(1.0),
            b: (rim_c.b * 0.72 + 0.28).min(1.0),
            a: (rim_c.a * 0.55).clamp(0.0, 1.0),
        };
        let end_c = D2D1_COLOR_F {
            r: rim_c.r * 0.74,
            g: rim_c.g * 0.74,
            b: rim_c.b * 0.74,
            a: (rim_c.a * 0.85).clamp(0.0, 1.0),
        };
        [
            D2D1_GRADIENT_STOP { position: 0.0, color: rim_c },
            D2D1_GRADIENT_STOP { position: 0.55, color: mid_c },
            D2D1_GRADIENT_STOP { position: 1.0, color: end_c },
        ]
    } else {
        [
            D2D1_GRADIENT_STOP { position: 0.0, color: rim_c },
            D2D1_GRADIENT_STOP { position: 0.55, color: pal.text_col(r_base * 0.24) },
            D2D1_GRADIENT_STOP { position: 1.0, color: pal.deep_col(r_base * 0.60) },
        ]
    }
}

#[inline]
unsafe fn draw_sun_orb_bar(
    rt: &ID2D1RenderTarget,
    bar_x: f32,
    bar_y: f32,
    bar_w: f32,
    bar_h: f32,
    sec: u32,
    s: f32,
    pal: &ThemePalette,
) {
    let sec_pct = (sec as f32 / 59.0).clamp(0.02, 1.0);
    let fill_w = (bar_w * sec_pct).max(bar_h);
    let r = bar_h * 0.5;
    let active_tr = current_active_elem_tr();
    let track_rr = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F { left: bar_x, top: bar_y, right: bar_x + bar_w, bottom: bar_y + bar_h },
        radiusX: r,
        radiusY: r,
    };
    let track_col = elem_col_rgba(
        active_tr.and_then(|t| t.color_rgb),
        0.18,
        rgba_u8(pal.text_primary.0, pal.text_primary.1, pal.text_primary.2, 0.14),
    );
    if let Ok(track_br) = rt.CreateSolidColorBrush(&track_col, None) {
        rt.FillRoundedRectangle(&track_rr, &track_br);
    }
    let fill_rr = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F { left: bar_x, top: bar_y, right: bar_x + fill_w, bottom: bar_y + bar_h },
        radiusX: r,
        radiusY: r,
    };
    let (c1, c2, ang) = resolve_elem_grad_colors(
        active_tr.as_ref(),
        1.0,
        pal.deep_col(1.0),
        pal.light_col(1.0),
    );
    let bar_stops = [
        D2D1_GRADIENT_STOP { position: 0.0, color: c1 },
        D2D1_GRADIENT_STOP { position: 1.0, color: c2 },
    ];
    let (gp0, gp1) = grad_endpoints_for_rect((bar_x, bar_y, bar_x + fill_w, bar_y + bar_h), ang);
    if let Some(fill_br) = create_linear_grad(rt, gp0, gp1, &bar_stops) {
        rt.FillRoundedRectangle(&fill_rr, &fill_br);
    }
    let orb_pt = Vector2 { X: bar_x + fill_w, Y: bar_y + r };
    let halo_col = D2D1_COLOR_F { a: 0.28, ..c2 };
    if let Ok(halo_br) = rt.CreateSolidColorBrush(&halo_col, None) {
        rt.FillEllipse(&D2D1_ELLIPSE { point: orb_pt, radiusX: 7.0 * s, radiusY: 7.0 * s }, &halo_br);
    }
    if let Ok(g_br) = rt.CreateSolidColorBrush(&c2, None) {
        rt.FillEllipse(&D2D1_ELLIPSE { point: orb_pt, radiusX: 3.5 * s, radiusY: 3.5 * s }, &g_br);
    }
    if let Ok(c_br) = rt.CreateSolidColorBrush(&pal.text_col(1.0), None) {
        rt.FillEllipse(&D2D1_ELLIPSE { point: orb_pt, radiusX: 1.8 * s, radiusY: 1.8 * s }, &c_br);
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ClockElemBox {
    pub visible: bool,
    pub elem_hidden: bool,
    pub base_cx: f32,
    pub base_cy: f32,
    pub cx: f32,
    pub cy: f32,
    pub tr_half_w: f32,
    pub tr_half_h: f32,
    pub rot_deg: f32,
}

#[derive(Clone, Copy, Default)]
pub struct ElemXfGuard {
    pub prev_xf: Option<Matrix3x2>,
    pub hidden_clip: bool,
    pub rect: (f32, f32, f32, f32),
    pub s: f32,
    pub border_width: u8,
    pub border_rgb: Option<u32>,
    pub color2_rgb: Option<u32>,
    pub gradient_angle: u16,
}

#[inline]
pub unsafe fn make_elem_brush(
    rt: &ID2D1RenderTarget,
    color_rgb: Option<u32>,
    alpha: f32,
) -> Option<ID2D1SolidColorBrush> {
    let rgb = color_rgb?;
    let (r, g, b) = crate::theme::u32_to_rgb(rgb);
    rt.CreateSolidColorBrush(&rgba_u8(r, g, b, alpha), None).ok()
}

#[inline]
pub fn elem_col_rgba(
    color_rgb: Option<u32>,
    alpha: f32,
    fallback: windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F,
) -> windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F {
    match color_rgb {
        Some(rgb) => {
            let (r, g, b) = crate::theme::u32_to_rgb(rgb);
            rgba_u8(r, g, b, alpha)
        }
        None => fallback,
    }
}

#[inline]
fn mul_3x2(a: &Matrix3x2, b: &Matrix3x2) -> Matrix3x2 {
    Matrix3x2 {
        M11: a.M11 * b.M11 + a.M12 * b.M21,
        M12: a.M11 * b.M12 + a.M12 * b.M22,
        M21: a.M21 * b.M11 + a.M22 * b.M21,
        M22: a.M21 * b.M12 + a.M22 * b.M22,
        M31: a.M31 * b.M11 + a.M32 * b.M21 + b.M31,
        M32: a.M31 * b.M12 + a.M32 * b.M22 + b.M32,
    }
}

#[inline]
pub unsafe fn begin_elem_xf_slot(
    rt: &ID2D1RenderTarget,
    slot_idx: usize,
    tr: ClockElemTransform,
    rect: (f32, f32, f32, f32),
    s: f32,
    out_boxes: &mut Option<&mut [ClockElemBox]>,
) -> ElemXfGuard {
    let (x0, y0, x1, y1) = rect;
    let base_cx = (x0 + x1) * 0.5;
    let base_cy = (y0 + y1) * 0.5;
    let half_w = ((x1 - x0) * 0.5).max(5.0 * s);
    let half_h = ((y1 - y0) * 0.5).max(5.0 * s);

    let sc = (tr.scale_pct as f32 / 100.0).clamp(0.35, 2.60);
    let cx = base_cx + tr.dx as f32 * s;
    let cy = base_cy + tr.dy as f32 * s;

    if let Some(boxes) = out_boxes.as_deref_mut() {
        if let Some(slot) = boxes.get_mut(slot_idx) {
            *slot = ClockElemBox {
                visible: true,
                elem_hidden: !tr.visible,
                base_cx,
                base_cy,
                cx,
                cy,
                tr_half_w: half_w * sc,
                tr_half_h: half_h * sc,
                rot_deg: tr.rot_deg as f32,
            };
        }
    }

    ACTIVE_ELEM_STACK.with(|c| {
        let (mut arr, len) = c.get();
        arr[len.min(3)] = tr;
        c.set((arr, len + 1));
    });

    if !tr.visible {
        rt.PushAxisAlignedClip(
            &D2D_RECT_F { left: 0.0, top: 0.0, right: 0.0, bottom: 0.0 },
            windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
        );
        return ElemXfGuard {
            prev_xf: None,
            hidden_clip: true,
            rect,
            s,
            border_width: 0,
            border_rgb: None,
            color2_rgb: None,
            gradient_angle: 135,
        };
    }

    let prev_xf = if tr.dx == 0 && tr.dy == 0 && tr.scale_pct == 100 && tr.rot_deg == 0 {
        None
    } else {
        let mut p_xf = Matrix3x2::identity();
        rt.GetTransform(&mut p_xf);

        let rad = (tr.rot_deg as f32).to_radians();
        let (sin_r, cos_r) = rad.sin_cos();
        let m11 = sc * cos_r;
        let m12 = sc * sin_r;
        let m21 = -sc * sin_r;
        let m22 = sc * cos_r;
        let local_xf = Matrix3x2 {
            M11: m11,
            M12: m12,
            M21: m21,
            M22: m22,
            M31: cx - base_cx * m11 - base_cy * m21,
            M32: cy - base_cx * m12 - base_cy * m22,
        };
        let combined = mul_3x2(&local_xf, &p_xf);
        rt.SetTransform(&combined);
        Some(p_xf)
    };

    if tr.shadow_blur > 0 && (tr.border_width > 0 || slot_idx >= 3) {
        let blur = (tr.shadow_blur as f32).clamp(1.0, 24.0) * s;
        let rad = ((y1 - y0).min(x1 - x0) * 0.22).clamp(4.0 * s, 18.0 * s);
        let sh_off = 2.0 * s;
        for (mul, al) in [(0.35, 0.14), (0.75, 0.08)] {
            let ex = blur * mul;
            let s_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: x0 - ex + sh_off * 0.5,
                    top: y0 - ex + sh_off,
                    right: x1 + ex + sh_off * 0.5,
                    bottom: y1 + ex + sh_off,
                },
                radiusX: rad + ex,
                radiusY: rad + ex,
            };
            if let Ok(sb) = rt.CreateSolidColorBrush(&rgba_u8(0, 0, 0, al), None) {
                rt.FillRoundedRectangle(&s_rr, &sb);
            }
        }
        let glow_u32 = tr.glow_rgb.or(tr.color_rgb).unwrap_or(0x00E5FF);
        let (gr, gg, gb) = crate::theme::u32_to_rgb(glow_u32);
        for (mul, al) in [(0.25, 0.22), (0.55, 0.13), (0.95, 0.06)] {
            let ex = blur * mul;
            let g_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: x0 - ex,
                    top: y0 - ex,
                    right: x1 + ex,
                    bottom: y1 + ex,
                },
                radiusX: rad + ex,
                radiusY: rad + ex,
            };
            if let Ok(gb_br) = rt.CreateSolidColorBrush(&rgba_u8(gr, gg, gb, al), None) {
                rt.DrawRoundedRectangle(&g_rr, &gb_br, (2.2 * s).max(1.0), None);
            }
        }
    }

    ElemXfGuard {
        prev_xf,
        hidden_clip: false,
        rect,
        s,
        border_width: tr.border_width,
        border_rgb: tr.border_rgb.or(tr.glow_rgb).or(tr.color_rgb),
        color2_rgb: tr.color2_rgb,
        gradient_angle: tr.gradient_angle,
    }
}

#[inline]
pub unsafe fn end_elem_xf_slot(rt: &ID2D1RenderTarget, g: ElemXfGuard) {
    if !g.hidden_clip && g.border_width > 0 {
        let (x0, y0, x1, y1) = g.rect;
        let bw = (g.border_width as f32 * 0.85 * g.s).max(0.8 * g.s);
        let rad = ((y1 - y0).min(x1 - x0) * 0.22).clamp(4.0 * g.s, 18.0 * g.s);
        let rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F { left: x0, top: y0, right: x1, bottom: y1 },
            radiusX: rad,
            radiusY: rad,
        };
        let c1 = g.border_rgb.unwrap_or(0xFFE8C8);
        let (r1, g1, b1) = crate::theme::u32_to_rgb(c1);
        if let Some(c2) = g.color2_rgb {
            let (r2, g2, b2) = crate::theme::u32_to_rgb(c2);
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: rgba_u8(r1, g1, b1, 0.94) },
                D2D1_GRADIENT_STOP { position: 1.0, color: rgba_u8(r2, g2, b2, 0.94) },
            ];
            let (p0, p1) = grad_endpoints_for_rect(g.rect, g.gradient_angle);
            if let Some(grad_br) = create_linear_grad(rt, p0, p1, &stops) {
                rt.DrawRoundedRectangle(&rr, &grad_br, bw, None);
            }
        } else if let Ok(br) = rt.CreateSolidColorBrush(&rgba_u8(r1, g1, b1, 0.92), None) {
            rt.DrawRoundedRectangle(&rr, &br, bw, None);
        }
    }
    if g.hidden_clip {
        rt.PopAxisAlignedClip();
    }
    if let Some(xf) = g.prev_xf {
        rt.SetTransform(&xf);
    }
    ACTIVE_ELEM_STACK.with(|c| {
        let (arr, len) = c.get();
        c.set((arr, len.saturating_sub(1)));
    });
}

#[inline]
pub fn record_elem_box_slot(
    out_boxes: &mut Option<&mut [ClockElemBox]>,
    slot_idx: usize,
    tr: ClockElemTransform,
    rect: (f32, f32, f32, f32),
    s: f32,
) {
    let (x0, y0, x1, y1) = rect;
    let base_cx = (x0 + x1) * 0.5;
    let base_cy = (y0 + y1) * 0.5;
    let half_w = ((x1 - x0) * 0.5).max(5.0 * s);
    let half_h = ((y1 - y0) * 0.5).max(5.0 * s);
    let sc = (tr.scale_pct as f32 / 100.0).clamp(0.35, 2.60);
    if let Some(boxes) = out_boxes.as_deref_mut() {
        if let Some(slot) = boxes.get_mut(slot_idx) {
            *slot = ClockElemBox {
                visible: true,
                elem_hidden: !tr.visible,
                base_cx,
                base_cy,
                cx: base_cx + tr.dx as f32 * s,
                cy: base_cy + tr.dy as f32 * s,
                tr_half_w: half_w * sc,
                tr_half_h: half_h * sc,
                rot_deg: tr.rot_deg as f32,
            };
        }
    }
}

/// Luxury-grade original Dynamic Island Capsule Music Player (`MusicStyle::DynamicIslandCapsule`):
/// Horizontal capsule (`rx = height / 2 = 37.0`) with frosted glass + 1px top rim highlight,
/// rounded album art squircle on left, minimalist ellipsis-trimmed track/artist & vector transport
/// controls in center, and pulsing vertical equalizer pills wired to live audio analyzer on right.
#[allow(clippy::too_many_arguments)]
pub unsafe fn draw_dynamic_island_capsule_player(
    rt: &ID2D1RenderTarget,
    dw: &IDWriteFactory,
    d2d: Option<&ID2D1Factory>,
    custom_fonts: Option<&IDWriteFontCollection>,
    x: f32,
    y: f32,
    s: f32,
    cfg: &AppConfig,
    media: &MediaSnapshot,
    bands: &[f32; 12],
    cover_bmp: Option<&ID2D1Bitmap>,
    hover: WidgetHitZone,
    pal: &ThemePalette,
    fx_viz: Option<&VizSnapshot>,
    mut out_boxes: Option<&mut [ClockElemBox; 6]>,
    skip_plate_and_fx: bool,
    paint_fx: bool,
) {
    const LBL_NOW_PLAYING: [u16; 11] = [
        'N' as u16, 'O' as u16, 'W' as u16, ' ' as u16, 'P' as u16, 'L' as u16, 'A' as u16,
        'Y' as u16, 'I' as u16, 'N' as u16, 'G' as u16,
    ];
    const LBL_STANDBY: [u16; 7] = [
        'S' as u16, 'T' as u16, 'A' as u16, 'N' as u16, 'D' as u16, 'B' as u16, 'Y' as u16,
    ];

    if cfg.is_music_all_elements_off() {
        return;
    }
    let w = 444.0 * s;
    let h = 74.0 * s;
    let rad = h * 0.5;
    let card_rect = (x, y, x + w, y + h);
    let tr_card = cfg.music_elem_transforms[5];
    let tr_cov = cfg.music_elem_transforms[0];
    let tr_tit = cfg.music_elem_transforms[1];
    let tr_art = cfg.music_elem_transforms[2];
    let tr_ctl = cfg.music_elem_transforms[3];
    let tr_viz = cfg.music_elem_transforms[4];

    {
        let mut slice_opt = out_boxes.as_deref_mut().map(|b| &mut b[..]);
        record_elem_box_slot(&mut slice_opt, 5, tr_card, card_rect, s);
    }

    let card_hovered = matches!(
        hover,
        WidgetHitZone::MusicCard
            | WidgetHitZone::MusicPrev
            | WidgetHitZone::MusicPlayPause
            | WidgetHitZone::MusicNext
    );

    if !skip_plate_and_fx && cfg.music_show_plate {
        let mut nb: Option<&mut [ClockElemBox]> = None;
        let g_card = begin_elem_xf_slot(rt, 5, tr_card, card_rect, s, &mut nb);
        let custom_bg = if tr_card.color_rgb.is_some() || tr_card.color2_rgb.is_some() {
            let ga = (cfg.music_glass_alpha as f32 / 255.0).clamp(0.16, 0.94);
            let (c1, c2, _) = resolve_elem_grad_colors(Some(&tr_card), ga.max(0.68), pal.glass_top_col(0.86), pal.glass_bot_col(0.92));
            Some((c1, c2))
        } else {
            None
        };
        let custom_rim = tr_card.border_rgb.map(|rgb| {
            let (rr, gg, bb) = crate::theme::u32_to_rgb(rgb);
            rgba_u8(rr, gg, bb, 0.95)
        });
        crate::dock_themes::draw_luxury_glass_capsule(
            rt,
            d2d,
            D2D_RECT_F {
                left: card_rect.0,
                top: card_rect.1,
                right: card_rect.2,
                bottom: card_rect.3,
            },
            Some(rad),
            pal,
            cfg.music_glass_alpha,
            cfg.music_rim_alpha,
            s,
            card_hovered,
            custom_bg,
            custom_rim,
        );
        if paint_fx {
            paint_widget_elemental_fx(
                rt,
                d2d,
                x,
                y,
                x + w,
                y + h,
                (x, y, w, h),
                rad,
                s,
                cfg.music_hover_fx,
                84,
                pal,
                !cfg.music_match_wallpaper && !cfg.music_use_custom_color && tr_card.color_rgb.is_none(),
                fx_viz,
            );
        }
        end_elem_xf_slot(rt, g_card);
    }

    // Left: Rounded Album Art Squircle (52x52 concentric inside left capsule dome)
    if cfg.music_show_cover {
        let cov_box = (x + 11.0 * s, y + 11.0 * s, x + 63.0 * s, y + 63.0 * s);
        let mut slice_opt = out_boxes.as_deref_mut().map(|b| &mut b[..]);
        let g_cov = begin_elem_xf_slot(rt, 0, tr_cov, cov_box, s, &mut slice_opt);
        if tr_cov.visible {
            let cov_rad = 18.0 * s;
            let cov_rr = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: cov_box.0,
                    top: cov_box.1,
                    right: cov_box.2,
                    bottom: cov_box.3,
                },
                radiusX: cov_rad,
                radiusY: cov_rad,
            };
            // Soft ambient album-art glow halo behind the squircle
            let halo_cx = (cov_box.0 + cov_box.2) * 0.5;
            let halo_cy = (cov_box.1 + cov_box.3) * 0.5;
            let halo_a = if media.is_playing { 0.24 } else if card_hovered { 0.18 } else { 0.11 };
            crate::dock_themes::with_cached_solid_brush(rt, pal.accent_col(halo_a), |br| {
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: Vector2 { X: halo_cx, Y: halo_cy },
                        radiusX: 30.5 * s,
                        radiusY: 30.5 * s,
                    },
                    br,
                );
            });
            crate::dock_themes::with_cached_solid_brush(rt, pal.glass_bot_col(0.95), |br| {
                rt.FillRoundedRectangle(&cov_rr, br);
            });
            if let Some(bmp) = cover_bmp {
                if !crate::dock_themes::draw_cached_rounded_bitmap(rt, bmp, &cov_rr) {
                    rt.DrawBitmap(bmp, Some(&cov_rr.rect), 1.0, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, None);
                }
            } else {
                // Procedural Chameleon squircle artwork when no bitmap is attached
                let ccx = (cov_box.0 + cov_box.2) * 0.5;
                let ccy = (cov_box.1 + cov_box.3) * 0.5;
                crate::dock_themes::with_cached_solid_brush(rt, pal.deep_col(0.55), |br| {
                    rt.FillRoundedRectangle(&cov_rr, br);
                });
                crate::dock_themes::with_cached_solid_brush(rt, pal.accent_col(0.28), |br| {
                    rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: ccx, Y: ccy }, radiusX: 16.5 * s, radiusY: 16.5 * s }, br);
                });
                crate::dock_themes::with_cached_solid_brush(rt, pal.light_col(0.88), |br| {
                    rt.DrawEllipse(&D2D1_ELLIPSE { point: Vector2 { X: ccx, Y: ccy }, radiusX: 11.5 * s, radiusY: 11.5 * s }, br, 1.4 * s, None);
                    rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: ccx, Y: ccy }, radiusX: 4.5 * s, radiusY: 4.5 * s }, br);
                });
            }
            let squircle_rim = elem_col_rgba(tr_cov.border_rgb.or(tr_cov.color_rgb), 0.72, rgba_u8(255, 255, 255, 0.24));
            crate::dock_themes::with_cached_solid_brush(rt, squircle_rim, |br| {
                rt.DrawRoundedRectangle(&cov_rr, br, 1.0 * s, None);
            });
        }
        end_elem_xf_slot(rt, g_cov);
    }

    // Center-Left: Minimalist Track Title & Artist Subtitle (ellipsis-trimmed, zero allocation)
    let txt_left = if cfg.music_show_cover { x + 75.0 * s } else { x + 24.0 * s };
    let txt_right = if cfg.music_show_controls {
        x + 234.0 * s
    } else if cfg.music_show_viz {
        x + 336.0 * s
    } else {
        x + w - 24.0 * s
    };
    let fs = (cfg.music_font_scale_pct.clamp(70, 140) as f32) / 100.0;
    let shadow_col = Some(rgba_u8(0, 0, 0, 0.56));
    let tit_top = if cfg.music_show_badge { y + 24.0 * s } else { y + 18.0 * s };
    let tit_bot = tit_top + 21.0 * s;
    let art_top = tit_bot - 1.0 * s;
    let art_bot = art_top + 18.0 * s;
    let title_disp = if media.title.trim().is_empty() {
        "Ready to Play"
    } else {
        media.title.as_str()
    };
    let artist_disp = if media.artist.trim().is_empty() {
        if media.is_playing { "Live System Audio" } else { "System Audio" }
    } else {
        media.artist.as_str()
    };

    let show_tit = cfg.music_show_title && tr_tit.visible;
    let show_bdg = cfg.music_show_badge;
    if show_tit || show_bdg {
        let tit_box = (txt_left, if show_bdg { y + 11.0 * s } else { tit_top }, txt_right, tit_bot);
        let mut slice_opt = out_boxes.as_deref_mut().map(|b| &mut b[..]);
        let mut tr_tit_eff = tr_tit;
        tr_tit_eff.visible = true;
        let g_tit = begin_elem_xf_slot(rt, 1, tr_tit_eff, tit_box, s, &mut slice_opt);
        let t_fnt = if !cfg.music_elem_fonts[1].is_empty() { &cfg.music_elem_fonts[1] } else { &cfg.music_font_title };
        let t_fs = fs * (tr_tit.font_scale_pct as f32 / 100.0).clamp(0.55, 1.85);
        if show_bdg {
            let dot_col = if media.is_playing { pal.light_col(0.98) } else { pal.muted_col(0.55) };
            crate::dock_themes::with_cached_solid_brush(rt, dot_col, |br| {
                rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: txt_left + 3.0 * s, Y: y + 17.0 * s }, radiusX: 2.3 * s, radiusY: 2.3 * s }, br);
            });
            let b_lbl = if media.is_playing { &LBL_NOW_PLAYING[..] } else { &LBL_STANDBY[..] };
            crate::dock_themes::draw_cached_u16_text(
                rt,
                dw,
                custom_fonts,
                2,
                t_fnt,
                6.2 * PT_TO_PX * s * t_fs,
                true,
                false,
                D2D_RECT_F {
                    left: txt_left + 9.0 * s,
                    top: y + 11.0 * s,
                    right: txt_right,
                    bottom: y + 23.0 * s,
                },
                elem_col_rgba(tr_tit.color_rgb, 0.92, pal.accent_col(0.92)),
                shadow_col,
                0.6 * s,
                b_lbl,
            );
        }
        if show_tit {
            let title_col = elem_col_rgba(tr_tit.color_rgb, 1.0, pal.text_col(0.98));
            crate::dock_themes::draw_cached_ellipsis_text(
                rt,
                dw,
                custom_fonts,
                0,
                t_fnt,
                11.2 * PT_TO_PX * s * t_fs,
                true,
                title_disp,
                D2D_RECT_F {
                    left: txt_left,
                    top: tit_top,
                    right: txt_right,
                    bottom: tit_bot,
                },
                title_col,
                shadow_col,
                0.85 * s,
            );
        }
        end_elem_xf_slot(rt, g_tit);
    }

    if cfg.music_show_artist {
        let art_box = (txt_left, art_top, txt_right, art_bot);
        let mut slice_opt = out_boxes.as_deref_mut().map(|b| &mut b[..]);
        let g_art = begin_elem_xf_slot(rt, 2, tr_art, art_box, s, &mut slice_opt);
        if tr_art.visible {
            let a_fnt = if !cfg.music_elem_fonts[2].is_empty() { &cfg.music_elem_fonts[2] } else { &cfg.music_font_artist };
            let a_fs = fs * (tr_art.font_scale_pct as f32 / 100.0).clamp(0.55, 1.85);
            let art_col = elem_col_rgba(tr_art.color_rgb, 0.90, pal.muted_col(0.88));
            crate::dock_themes::draw_cached_ellipsis_text(
                rt,
                dw,
                custom_fonts,
                1,
                a_fnt,
                8.8 * PT_TO_PX * s * a_fs,
                false,
                artist_disp,
                D2D_RECT_F {
                    left: txt_left,
                    top: art_top,
                    right: txt_right,
                    bottom: art_bot,
                },
                art_col,
                shadow_col,
                0.7 * s,
            );
        }
        end_elem_xf_slot(rt, g_art);
    }

    // Center-Right: Playback Control Glyphs (Prev, Play/Pause, Next)
    if cfg.music_show_controls {
        let ctl_box = (x + 236.0 * s, y + 18.0 * s, x + 340.0 * s, y + 56.0 * s);
        let mut slice_opt = out_boxes.as_deref_mut().map(|b| &mut b[..]);
        let g_ctl = begin_elem_xf_slot(rt, 3, tr_ctl, ctl_box, s, &mut slice_opt);
        if tr_ctl.visible {
            let glyph_col = elem_col_rgba(tr_ctl.color_rgb, 0.96, pal.text_col(0.95));
            let cy = y + 37.0 * s;

            // Prev button at (252, 37)
            let prv_x = x + 252.0 * s;
            let prv_hov = hover == WidgetHitZone::MusicPrev;
            if prv_hov {
                crate::dock_themes::with_cached_solid_brush(rt, pal.text_col(0.16), |br| {
                    rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: prv_x, Y: cy }, radiusX: 13.5 * s, radiusY: 13.5 * s }, br);
                });
            }
            crate::dock_themes::with_cached_solid_brush(rt, glyph_col, |br| {
                let bar = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: prv_x - 5.2 * s, top: cy - 4.8 * s, right: prv_x - 3.3 * s, bottom: cy + 4.8 * s },
                    radiusX: 0.9 * s,
                    radiusY: 0.9 * s,
                };
                rt.FillRoundedRectangle(&bar, br);
            });
            crate::dock_themes::draw_cached_triangle(
                rt,
                d2d,
                0,
                Vector2 { X: prv_x - 2.4 * s, Y: cy },
                Vector2 { X: prv_x + 4.8 * s, Y: cy - 4.8 * s },
                Vector2 { X: prv_x + 4.8 * s, Y: cy + 4.8 * s },
                glyph_col,
            );

            // Center Play/Pause disc at (288, 37)
            let ply_x = x + 288.0 * s;
            let ply_hov = hover == WidgetHitZone::MusicPlayPause;
            let disc_col = elem_col_rgba(
                tr_ctl.color_rgb,
                0.96,
                if ply_hov { pal.text_col(0.96) } else { pal.light_col(0.92) },
            );
            let disc_rim = elem_col_rgba(tr_ctl.border_rgb.or(tr_ctl.color_rgb), 0.72, rgba_u8(255, 255, 255, 0.34));
            if ply_hov {
                crate::dock_themes::with_cached_solid_brush(rt, pal.light_col(0.24), |br| {
                    rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: ply_x, Y: cy }, radiusX: 20.5 * s, radiusY: 20.5 * s }, br);
                });
            }
            crate::dock_themes::with_cached_solid_brush(rt, disc_col, |br| {
                rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: ply_x, Y: cy }, radiusX: 16.5 * s, radiusY: 16.5 * s }, br);
            });
            crate::dock_themes::with_cached_solid_brush(rt, disc_rim, |br| {
                rt.DrawEllipse(&D2D1_ELLIPSE { point: Vector2 { X: ply_x, Y: cy }, radiusX: 16.5 * s, radiusY: 16.5 * s }, br, 0.9 * s, None);
            });
            let ink_col = rgba_u8(12, 14, 18, 0.98);
            if media.is_playing {
                crate::dock_themes::with_cached_solid_brush(rt, ink_col, |br| {
                    for dx in [-3.4 * s, 1.2 * s] {
                        let b = D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F { left: ply_x + dx, top: cy - 5.4 * s, right: ply_x + dx + 2.4 * s, bottom: cy + 5.4 * s },
                            radiusX: 1.1 * s,
                            radiusY: 1.1 * s,
                        };
                        rt.FillRoundedRectangle(&b, br);
                    }
                });
            } else {
                crate::dock_themes::draw_cached_triangle(
                    rt,
                    d2d,
                    1,
                    Vector2 { X: ply_x - 3.6 * s, Y: cy - 5.6 * s },
                    Vector2 { X: ply_x + 5.8 * s, Y: cy },
                    Vector2 { X: ply_x - 3.6 * s, Y: cy + 5.6 * s },
                    ink_col,
                );
            }

            // Next button at (324, 37)
            let nxt_x = x + 324.0 * s;
            let nxt_hov = hover == WidgetHitZone::MusicNext;
            if nxt_hov {
                crate::dock_themes::with_cached_solid_brush(rt, pal.text_col(0.16), |br| {
                    rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: nxt_x, Y: cy }, radiusX: 13.5 * s, radiusY: 13.5 * s }, br);
                });
            }
            crate::dock_themes::draw_cached_triangle(
                rt,
                d2d,
                2,
                Vector2 { X: nxt_x - 4.8 * s, Y: cy - 4.8 * s },
                Vector2 { X: nxt_x + 2.4 * s, Y: cy },
                Vector2 { X: nxt_x - 4.8 * s, Y: cy + 4.8 * s },
                glyph_col,
            );
            crate::dock_themes::with_cached_solid_brush(rt, glyph_col, |br| {
                let bar = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F { left: nxt_x + 3.3 * s, top: cy - 4.8 * s, right: nxt_x + 5.2 * s, bottom: cy + 4.8 * s },
                    radiusX: 0.9 * s,
                    radiusY: 0.9 * s,
                };
                rt.FillRoundedRectangle(&bar, br);
            });
        }
        end_elem_xf_slot(rt, g_ctl);
    }

    // Right: Real-Time Pulsing Vertical Equalizer Waveform Pills (zero-alloc)
    if cfg.music_show_viz {
        let eq_box = (x + 348.0 * s, y + 18.0 * s, x + 422.0 * s, y + 56.0 * s);
        let mut slice_opt = out_boxes.as_deref_mut().map(|b| &mut b[..]);
        let g_viz = begin_elem_xf_slot(rt, 4, tr_viz, eq_box, s, &mut slice_opt);
        if tr_viz.visible {
            let c1_ov = tr_viz.color_rgb.map(|rgb| {
                let (r, g, b) = crate::theme::u32_to_rgb(rgb);
                rgba_u8(r, g, b, 0.98)
            });
            let c2_ov = tr_viz.color2_rgb.map(|rgb| {
                let (r, g, b) = crate::theme::u32_to_rgb(rgb);
                rgba_u8(r, g, b, 0.90)
            });
            crate::dock_themes::draw_pill_equalizer_waveform(
                rt,
                D2D_RECT_F {
                    left: eq_box.0,
                    top: eq_box.1,
                    right: eq_box.2,
                    bottom: eq_box.3,
                },
                bands,
                media.is_playing,
                pal,
                c1_ov,
                c2_ov,
                s,
            );
        }
        end_elem_xf_slot(rt, g_viz);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WidgetHitZone {
    None,
    ClockCard,
    AppSlot(usize),
    AppAddTile,
    AppsBar,
    VitalsCpu,
    VitalsGpu,
    VitalsRam,
    VitalsTemp,
    VitalsPower,
    VitalsSleep,
    VitalsShutdown,
    VitalsBar,
    MusicCard,
    MusicPrev,
    MusicPlayPause,
    MusicNext,
    CcBar,
    CcTile(usize, bool),
    CcScrollUp,
    CcScrollDown,
    CcScrollTrack,
    CcBrightSlider,
    CcVolSlider,
    CcMuteBtn,
    ExtCard(ExtWidgetId),
    ExtBtn(ExtWidgetId, u8),
    CustomSkin(crate::config::RainmeterSkinId),
    CustomSkinMediaBtn(crate::config::RainmeterSkinId, u8),
    CtxButton(usize),
    CtxBg,
}

pub struct LocalTimeInfo {
    pub year: i32,
    pub month_name: &'static str,
    pub day: u32,
    pub weekday_name: &'static str,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

pub fn chrono_local() -> LocalTimeInfo {
    let st: SYSTEMTIME = unsafe { GetLocalTime() };
    let months = [
        "January", "February", "March", "April", "May", "June",
        "July", "August", "September", "October", "November", "December",
    ];
    let days = [
        "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
    ];
    let m_idx = (st.wMonth as usize).saturating_sub(1).min(11);
    let d_idx = (st.wDayOfWeek as usize).min(6);

    LocalTimeInfo {
        year: st.wYear as i32,
        month_name: months[m_idx],
        day: st.wDay as u32,
        weekday_name: days[d_idx],
        hour: st.wHour as u32,
        minute: st.wMinute as u32,
        second: st.wSecond as u32,
    }
}
