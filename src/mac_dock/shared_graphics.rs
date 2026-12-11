use super::*;

pub(super) struct SharedGraphicsContext {
    pub(super) d2d: Option<ID2D1Factory>,
    pub(super) dw: Option<IDWriteFactory>,
    pub(super) wic: Option<IWICImagingFactory>,
    pub(super) dc_rt: Option<ID2D1DCRenderTarget>,
    pub(super) solid_brush: Option<ID2D1SolidColorBrush>,
    pub(super) tf_tip: Option<IDWriteTextFormat>,
    pub(super) tf_top_bold: Option<IDWriteTextFormat>,
    pub(super) tf_top_reg: Option<IDWriteTextFormat>,
    pub(super) tf_pop_left: Option<IDWriteTextFormat>,
    pub(super) tf_left: Option<IDWriteTextFormat>,
    pub(super) tf_left_key: (u8, u16),
    pub(super) tf_clock: Option<IDWriteTextFormat>,
    pub(super) tf_clock_key: (u8, u8, u16),
    pub(super) tf_clock_fit: Option<IDWriteTextFormat>,
    pub(super) tf_clock_fit_key: (u8, u8, u16),
    pub(super) tf_input: Option<IDWriteTextFormat>,
    pub(super) tf_input_sub: Option<IDWriteTextFormat>,
    pub(super) tf_mono: Option<IDWriteTextFormat>,
    pub(super) tf_tray: Option<IDWriteTextFormat>,
    pub(super) tf_tray_key: (u16, u16),
    pub(super) liquid_ctx: LiquidBackdropContext,
}

impl SharedGraphicsContext {
    pub(super) fn new() -> Self {
        Self {
            d2d: None,
            dw: None,
            wic: None,
            dc_rt: None,
            solid_brush: None,
            tf_tip: None,
            tf_top_bold: None,
            tf_top_reg: None,
            tf_pop_left: None,
            tf_left: None,
            tf_left_key: (0, 0),
            tf_clock: None,
            tf_clock_key: (0, 0, 0),
            tf_clock_fit: None,
            tf_clock_fit_key: (0, 0, 0),
            tf_input: None,
            tf_input_sub: None,
            tf_mono: None,
            tf_tray: None,
            tf_tray_key: (0, 0),
            liquid_ctx: LiquidBackdropContext::new(),
        }
    }


    pub(super) fn ensure_graphics(&mut self) -> bool {
        unsafe {
            if self.d2d.is_none() {
                self.d2d = D2D1CreateFactory::<ID2D1Factory>(
                    D2D1_FACTORY_TYPE_SINGLE_THREADED,
                    None,
                )
                .ok();
            }
            if self.dw.is_none() {
                self.dw = DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_SHARED).ok();
            }
            if self.wic.is_none() {
                self.wic =
                    CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok();
            }
            if self.tf_tip.is_none() {
                if let Some(ref dw) = self.dw {
                    if let Ok(tf) = dw.CreateTextFormat(
                        w!("Segoe UI Variable Text"),
                        None,
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        12.0,
                        w!("en-US"),
                    ) {
                        let _ = tf.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                        let _ = tf.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                        self.tf_tip = Some(tf);
                    }
                    if let Ok(tfl) = dw.CreateTextFormat(
                        w!("Segoe UI Variable Text"),
                        None,
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        12.0,
                        w!("en-US"),
                    ) {
                        let _ = tfl.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                        let _ = tfl.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                        let _ = tfl.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                        self.tf_left = Some(tfl);
                    }
                    if let Ok(tfm) = dw.CreateTextFormat(
                        w!("Consolas"),
                        None,
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        11.5,
                        w!("en-US"),
                    ) {
                        let _ = tfm.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                        let _ = tfm.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                        let _ = tfm.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                        self.tf_mono = Some(tfm);
                    }
                    if let Ok(tfb) = dw.CreateTextFormat(
                        w!("Segoe UI Variable Text"),
                        None,
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        12.5,
                        w!("en-US"),
                    ) {
                        let _ = tfb.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                        let _ = tfb.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                        let _ = tfb.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                        self.tf_top_bold = Some(tfb);
                    }
                    if let Ok(tfr) = dw.CreateTextFormat(
                        w!("Segoe UI Variable Text"),
                        None,
                        DWRITE_FONT_WEIGHT_REGULAR,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        12.5,
                        w!("en-US"),
                    ) {
                        let _ = tfr.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                        let _ = tfr.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                        let _ = tfr.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                        self.tf_top_reg = Some(tfr);
                    }
                    if let Ok(tfp) = dw.CreateTextFormat(
                        w!("Segoe UI Variable Text"),
                        None,
                        DWRITE_FONT_WEIGHT_SEMI_BOLD,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        12.0,
                        w!("en-US"),
                    ) {
                        let _ = tfp.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                        let _ = tfp.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                        let _ = tfp.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                        self.tf_pop_left = Some(tfp);
                    }
                }
            }
            if self.dc_rt.is_none() {
                if let Some(ref d2d) = self.d2d {
                    let props = D2D1_RENDER_TARGET_PROPERTIES {
                        r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                        },
                        dpiX: 96.0,
                        dpiY: 96.0,
                        usage: D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE,
                        ..Default::default()
                    };
                    self.dc_rt = d2d.CreateDCRenderTarget(&props).ok();
                }
            }
            self.d2d.is_some() && self.dc_rt.is_some()
        }
    }

    pub(super) fn ensure_label_text_format(&mut self, cfg: &AppConfig, u: f32) {
        let size_px = cfg.w_apps.label_font_size_px.clamp(10, 20);
        let dpi_q100 = (u.clamp(0.75, 3.0) * 100.0).round() as u16;
        let key = (size_px, dpi_q100);
        let clock_key = (
            cfg.mac_dock_icon_size.clamp(24, 96),
            cfg.w_clock.font_scale_pct.clamp(75, 135),
            dpi_q100,
        );
        let labels_ready = self.tf_left.is_some() && self.tf_tip.is_some() && self.tf_left_key == key;
        let clock_ready = self.tf_clock.is_some() && self.tf_clock_key == clock_key;
        if labels_ready && clock_ready {
            return;
        }
        let Some(ref dw) = self.dw else {
            return;
        };
        let dpi_f = dpi_q100 as f32 / 100.0;
        let eff_px = (size_px as f32 * dpi_f).clamp(10.0, 52.0);
        let mono_px = (11.5 * dpi_f).clamp(10.0, 32.0);
        let clock_px = dock_clock_font_px(cfg, dpi_f);
        let top_px = (12.5 * dpi_f).clamp(10.5, 34.0);
        unsafe {
            if !labels_ready {
                if let Ok(tft) = dw.CreateTextFormat(
                    w!("Segoe UI Variable Text"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    eff_px,
                    w!("en-US"),
                ) {
                    let _ = tft.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                    let _ = tft.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tft.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_tip = Some(tft);
                }
                if let Ok(tfl) = dw.CreateTextFormat(
                    w!("Segoe UI Variable Text"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    eff_px,
                    w!("en-US"),
                ) {
                    let _ = tfl.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                    let _ = tfl.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tfl.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_left = Some(tfl);
                }
                if let Ok(tfm) = dw.CreateTextFormat(
                    w!("Consolas"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    mono_px,
                    w!("en-US"),
                ) {
                    let _ = tfm.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                    let _ = tfm.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tfm.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_mono = Some(tfm);
                }
                if let Ok(tfb) = dw.CreateTextFormat(
                    w!("Segoe UI Variable Text"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    top_px,
                    w!("en-US"),
                ) {
                    let _ = tfb.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                    let _ = tfb.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tfb.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_top_bold = Some(tfb);
                }
                if let Ok(tfr) = dw.CreateTextFormat(
                    w!("Segoe UI Variable Text"),
                    None,
                    DWRITE_FONT_WEIGHT_REGULAR,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    top_px,
                    w!("en-US"),
                ) {
                    let _ = tfr.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                    let _ = tfr.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tfr.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_top_reg = Some(tfr);
                }
                if let Ok(tfp) = dw.CreateTextFormat(
                    w!("Segoe UI Variable Text"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    (12.0 * dpi_f).clamp(10.0, 32.0),
                    w!("en-US"),
                ) {
                    let _ = tfp.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                    let _ = tfp.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tfp.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_pop_left = Some(tfp);
                }
                self.tf_left_key = key;
            }
            if !clock_ready {
                if let Ok(tfc) = dw.CreateTextFormat(
                    w!("Segoe UI Variable Text"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    clock_px,
                    w!("en-US"),
                ) {
                    let _ = tfc.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                    let _ = tfc.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tfc.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_clock = Some(tfc);
                }
                let input_px = (clock_px * 0.88).clamp(8.5, 28.0);
                if let Ok(tfi) = dw.CreateTextFormat(
                    w!("Segoe UI Variable Text"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    input_px,
                    w!("en-US"),
                ) {
                    let _ = tfi.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                    let _ = tfi.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tfi.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_input = Some(tfi);
                }
                let input_sub_px = (clock_px * 0.72).clamp(7.5, 22.0);
                if let Ok(tfis) = dw.CreateTextFormat(
                    w!("Segoe UI Variable Text"),
                    None,
                    DWRITE_FONT_WEIGHT_REGULAR,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    input_sub_px,
                    w!("en-US"),
                ) {
                    let _ = tfis.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                    let _ = tfis.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                    let _ = tfis.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                    self.tf_input_sub = Some(tfis);
                }
                self.tf_clock_key = clock_key;
            }
        }
    }

    pub(super) fn ensure_tray_text_format(
        &mut self,
        slot_w: f32,
        slot_h: f32,
        vis_count: usize,
        is_vertical: bool,
        u: f32,
    ) {
        let Some(ref dw) = self.dw else {
            return;
        };
        let col_w = if is_vertical {
            slot_w
        } else {
            slot_w / (vis_count.max(1) as f32)
        };
        let max_w_px = (col_w - 4.0 * u).max(10.0) / 2.35;
        let max_h_px = if is_vertical {
            (slot_h / (vis_count.max(1) as f32)) * 0.40
        } else {
            slot_h * 0.26
        };
        let tray_px = max_w_px.min(max_h_px).clamp(8.5 * u, 13.5 * u);
        let key = ((tray_px * 10.0).round() as u16, (u * 100.0).round() as u16);
        if self.tf_tray.is_some() && self.tf_tray_key == key {
            return;
        }
        unsafe {
            if let Ok(tf) = dw.CreateTextFormat(
                w!("Segoe UI"),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                tray_px,
                w!("en-US"),
            ) {
                let _ = tf.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
                let _ = tf.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = tf.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                self.tf_tray = Some(tf);
                self.tf_tray_key = key;
            }
        }
    }

    pub(super) fn ensure_pane_backdrop(
        &mut self,
        monitor_rect: RECT,
        backdrop: &mut MonitorBackdropCache,
        cfg: &AppConfig,
    ) {
        if !cfg.tb_theme.uses_clean_dock_architecture() && !cfg.is_clean_top_bar_active() {
            return;
        }
        let Some(ref rt) = self.dc_rt else {
            return;
        };
        let mon_w = (monitor_rect.right - monitor_rect.left).max(64) as u32;
        let mon_h = (monitor_rect.bottom - monitor_rect.top).max(64) as u32;
        let bw = (mon_w / 3).clamp(320, 640);
        let bh = (mon_h / 3).clamp(180, 360);
        let now = Instant::now();
        let need_check = backdrop.size != (bw, bh)
            || backdrop
                .checked_at
                .map(|t| now.duration_since(t) >= Duration::from_secs(4))
                .unwrap_or(true);
        if !need_check {
            return;
        }
        backdrop.checked_at = Some(now);
        let Some((key, mtime)) = crate::theme::active_wallpaper_image_key_and_mtime(cfg) else {
            backdrop.bitmap = None;
            backdrop.key.clear();
            backdrop.mtime = 0;
            return;
        };
        if backdrop.key == key
            && backdrop.mtime == mtime
            && backdrop.size == (bw, bh)
        {
            return;
        }
        // Cache key unconditionally so an undecodable/video wallpaper never loops on the UI thread
        backdrop.key = key.clone();
        backdrop.mtime = mtime;
        backdrop.size = (bw, bh);
        if let Some(bgra) = crate::theme::decode_blurred_wallpaper_bgra(&key, bw, bh, 8) {
            let props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
            };
            let bmp = unsafe {
                rt.CreateBitmap(
                    D2D_SIZE_U {
                        width: bw,
                        height: bh,
                    },
                    Some(bgra.as_ptr() as *const c_void),
                    bw * 4,
                    &props,
                )
                .ok()
            };
            backdrop.bitmap = bmp;
        } else {
            backdrop.bitmap = None;
        }
    }


    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn paint_top_bar_surface(
            &self,
            top_bar: &TopBarPane,
            context: &TopBarPaintContext<'_>,
            cw: i32,
            ch: i32,
            info: &CleanTopBarRenderInfo<'_>,
            cfg: &AppConfig,
            pal: &ThemePalette,
            u: f32,
            live_hw_blur: bool,
        ) -> bool {
            let Some(ref rt) = self.dc_rt else {
                return false;
            };
            let rc = RECT {
                left: 0,
                top: 0,
                right: cw,
                bottom: ch,
            };
            if rt.BindDC(top_bar.surface.mem_dc, &rc).is_err() {
                return false;
            }
            rt.BeginDraw();
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            rt.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
    
            let allow_sw_top_backdrop = !live_hw_blur
                && matches!(
                    cfg.surface_mode,
                    crate::config::SurfaceMode::Blur | crate::config::SurfaceMode::Acrylic
                );
            let backdrop_ctx = if allow_sw_top_backdrop {
                context.backdrop_bitmap.map(|bmp| DockBackdropCtx {
                    bmp: bmp.clone(),
                    bmp_w: context.backdrop_size.0.max(1) as f32,
                    bmp_h: context.backdrop_size.1.max(1) as f32,
                    mon_left: context.monitor_rect.left as f32,
                    mon_top: context.monitor_rect.top as f32,
                    mon_w: (context.monitor_rect.right - context.monitor_rect.left).max(1) as f32,
                    mon_h: (context.monitor_rect.bottom - context.monitor_rect.top).max(1) as f32,
                    canvas_left: top_bar.win_rect.left as f32,
                    canvas_top: top_bar.win_rect.top as f32,
                })
            } else {
                None
            };
            let _guard = bind_active_dock_backdrop_full(backdrop_ctx, live_hw_blur, cfg.tint_alpha, 100);
    
            let br_opt = self
                .solid_brush
                .clone()
                .or_else(|| rt.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None).ok());
            if let (Some(br), Some(tf_b), Some(tf_r)) = (
                br_opt,
                self.tf_top_bold.as_ref().or(self.tf_tip.as_ref()),
                self.tf_top_reg.as_ref().or(self.tf_tip.as_ref()),
            ) {
                draw_clean_top_bar(
                    rt,
                    self.d2d.as_ref(),
                    &br,
                    tf_b,
                    tf_r,
                    top_bar.bar_local,
                    &top_bar.slots,
                    info,
                    cfg,
                    pal,
                    u,
                );
            }
            rt.EndDraw(None, None).is_ok()
        }
}

