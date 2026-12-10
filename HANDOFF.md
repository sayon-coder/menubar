# AutumnBar — Handoff / Continuation Plan

Last updated: 2026-12-11
Status: **Legacy wallpaper playback, desktop-widget products, Studio, updater, smart rules, Horology renderer, old app-list persistence, dormant watchdog update staging, the old Taskbar Styler renderer and TAP DLL build have been removed. `taskbar_styler.rs` is a 52-line inert compatibility shell; `legacy_restore.rs` preserves cleanup/recovery for old TAP/taskbar states. Current Windows desktop-wallpaper sampling remains only for translucent bar surfaces. Windows MSVC CI run `48643367835` passed `cargo check --locked --all-targets` and all 101 unit tests after correcting the shared WindowsApps path check and removing the stale TAP-log diagnostic. This commit removes the final 52-line TaskbarStyler compatibility shell and its dead controller/TAP/pill timer paths; a fresh Windows CI run is required. Interactive Windows smoke testing remains outstanding. Interactive Windows smoke testing remains outstanding.**

---

## 1. Target product

**AutumnBar** — a single `.exe` that shows only the macOS-style top menu bar and leaves
the normal Windows taskbar untouched.

| Surface | Behaviour |
|---|---|
| Menu bar | Existing engine, unchanged rendering, menus and popovers |
| Windows taskbar | Stays visible at the bottom (no hiding, no styling overlays) |
| Dock | Present in code, permanently invisible / click-through |
| Settings | New native "Menu Bar" window replaces the 1.9 MB Studio UI |
| Removed products | Wallpaper, live wallpapers, desktop-widget UI, Rainmeter skins, updater, smart rules, onboarding |
| Tray | Kept — Quit + open settings; Start-with-Windows handled in the new UI |

---

## 2. Progress at a glance

| Step | Scope | State |
|---|---|---|
| 1 | Menu-bar-only runtime | ✅ Done (implemented via `menu_bar_only`, see §3) |
| 2 | New `src/menu_bar_ui.rs` + wiring | ✅ Done (single-page panel, not tabbed — see §3) |
| 3 | Bar menu cleanup | ✅ Done — removed dock-only menu entries and their dead handlers |
| 4 | Delete products + wire-out | 🟡 Legacy products, taskbar styler/TAP renderer, compatibility shell and dead controller paths removed; old-install recovery retained |
| 5 | Repo / asset cleanup | 🟡 Partial — README/showcase assets, duplicate utilities, installer scripts, unused fonts and TAP C++ source/build stage removed; privacy disclosure updated |
| 6 | Verify | 🟡 Windows MSVC compile passed on `728fc25`; 110 tests passed / 2 failed due dock slots still being built in menu-bar-only mode; fresh run pending |

GitHub changes are committed snapshots. No uncommitted local working-tree state is required to continue in a new session.

---

## 3. What is already implemented

### Step 1 — Menu-bar-only runtime ✅

`src/config.rs`

- `mac_dock_enabled: true`, `menu_bar_only: true` (defaults, ~line 7498)
- `dock_bar_enabled: true`, `clean_top_bar_enabled: true`
- `clean_top_bar_edge: CleanTopBarEdge::Top`, `clean_top_bar_style: CleanTopBarStyle::FullWidth`
- `top_bar_height_px: 30`, `top_bar_opacity_pct: 55`
- New `AppConfig::apply_menu_bar_edition()` (~line 7606) forces
  `menu_bar_only / mac_dock_enabled / dock_bar_enabled / clean_top_bar_enabled = true`,
  `onboarding_done = true`, and disables widgets, wallpaper, update checks and smart rules.
  Called at startup (`src/main.rs:861`) and on settings reset (`src/main.rs:3533`).

`src/main.rs` — `evaluate_mode_and_apply()` (~line 4012), macOS branch (~4029–4074):

- No `hider.hide()`, `peek_hide()` or `settle_hidden()` calls remain.
- Keeps `styler.hide_overlays()` + `styler.deactivate_tap_for_dock()` so nothing is painted
  over the native taskbar.
- Only `TaskbarHider::apply_dock_work_area(&dock_reserves)` resizes the work area so the
  30 px strip is reserved and the taskbar stays put.

`menu_bar_only` is honoured at every dock entry point:
`mac_dock.rs:2591`, `mac_dock.rs:2673`, `mac_dock.rs:4269`, `main.rs:2044`, `main.rs:2420`.

> Note: the dock widget groups and `mac_dock_pinned` were **not** zeroed in config defaults
> (they still read `default_dock_pinned()` / `DockAppWidgetConfig::default()`). It does not
> matter at runtime because `menu_bar_only` disables the whole dock, but it is a loose end if
> configs are ever inspected or the flag is flipped.

### Step 2 — Settings window ✅ (shape differs from plan)

`src/menu_bar_ui.rs` — 606 lines, `MenuBarUi`, class `AutumnMenuBarSettingsWnd`,
DWM dark title bar, live-apply (`AppConfig` mutated in place → `save_config` →
`evaluate_mode_and_apply` + `mac_dock.sync`).

Layout is **one page with five groups**, not a tab control:

| Group | Controls |
|---|---|
| Appearance | style, theme (`TaskbarTheme::ALL` labels), position, height px, opacity %, Apply, background/text colour (`ChooseColorW`), reset colours |
| Menu Bar Items | app menu, CC, hidden tray, sound, Wi-Fi, battery, search, clock, native Windows Quick Settings |
| Behaviour | desktop-only hide, fullscreen-game hide, secondary monitors, 24 h, seconds, date, wallpaper tint |
| Quick Settings Sections | all nine `qs_show_*` toggles |
| System | Start with Windows, start minimized, open config folder, reset, quit |

Wiring in `src/main.rs`:

- `mod menu_bar_ui;` (line 20), `use menu_bar_ui::{MenuBarUi, MenuBarUiCommand};` (92)
- `AppState.menu_bar_ui` (247), constructed at 874, class registered at 838
- Window-proc dispatch at 1391–1398, `handle_menu_bar_ui_command` at 3515
- `WM_APP_OPEN_SETTINGS` = `WM_APP + 13` (105), handled at 1655
- `--settings` CLI flag (747, 1102), tray entries (4378–4386)
- `MacDockAction::OpenSettingsDock` → `menu_bar_ui.open()` (3550)
- `IDM_DOCK_SETTINGS` in all dock menus already routes to `OpenSettingsDock`

### Step 3 — Bar menu label routing ✅

- Bar menu label already renamed: `dock_themes.rs:12101` `(CleanTopBarItem::MenuStudio, "Bar", 44.0)`.
- `CleanTopBarItem::MenuStudio` click → `MacDockAction::OpenSettingsDock` (`mac_dock.rs:7190`).

---

## 4. Remaining work

### Step 3 — Bar menu cleanup ✅ complete

`src/mac_dock.rs::show_empty_dock_menu` now contains only:

- Task Manager, Show Desktop and File Explorer.
- The existing Menu Bar Position & Style submenu.
- Top Bar: Desktop Only (Hide in Apps).
- Menu Bar Settings...

Removed from that menu: dock icon sizing, Dock Position, Auto-Hide Behavior, widget customization, Reset All Widgets, Add Dock Spacer, Sync Pins from Windows Taskbar and Windows Taskbar Settings. Removed the corresponding now-unreachable command handlers for dock positioning/hide modes, spacer/pin sync and dock exit.

The underlying dock engine and its broader dock-related helpers remain in the source tree pending Step 4 dependency removal. The system tray has also been narrowed to Menu Bar Settings, Start with Windows and Quit. The legacy Ctrl+Alt+T taskbar-toggle registration and `--toggle` / `--hide` IPC routes have been removed; `--show` / `--restore` recovery support remains. The new Menu Bar settings panel no longer exposes desktop-wallpaper tint, and `apply_menu_bar_edition()` explicitly disables that wallpaper-dependent option. Later Windows MSVC CI runs `48603476469`, `48605402298`, `48607286883`, `48608033316` and `48608568230` passed all-target checking and test-binary compilation for successive cleanup stages; full tests and a manual Windows runtime check have not yet been executed.

### Step 4 — Legacy product runtime removal (partial) ✅

**Horology renderer removal (current commit; Windows CI pending).** `HorologyTheme`, `HorologyBezelFinish`, `HorologyDialFinish` and `HorologyPartConfig` with its defaults and CSV parsing/serialization now live in `src/horology_config.rs`. The obsolete Direct2D `HorologyPartConfig::resolve` path, `ResolvedHorologyPalette`, GPU/bitmap caches and watch-dial rendering APIs were not carried over. `config.rs`, `widget_config.rs` and `theme.rs` now use `crate::horology_config`. `main.rs` no longer initializes the Horology renderer module or evicts its render-target cache. `src/horology_pbr.rs` is deleted.


**Dormant renderer removal (current commit; Windows CI pending).** Deleted `widget_primitives.rs`, `widgets_extra.rs`, `widgets_phase2.rs`, `horology_widgets.rs` and all four Rainmeter renderer files (`rainmeter_skins.rs` plus its three nested renderer files). The matching top-level module declarations and `widget_primitives::evict_tf_cache()` calls are removed from `main.rs`. `theme.rs` now uses `widget_config::ExtWidgetTheme` directly. `horology_pbr.rs` no longer calls the deleted Rainmeter cache hooks. The active top-bar engine (`mac_dock.rs`, `dock_themes.rs`, `taskbar_styler.rs`, `system_media.rs`) had no direct imports from these removed drawing/rendering modules.


**Extended desktop-widget preference schema removal (this commit; Windows CI pending).** Deleted the now-unreferenced `src/widget_config.rs` module and removed its `main.rs` module declaration. `AppConfig.ext_widgets`, notes and world-clock fields/defaults, extended-widget theme catalogue, `WidgetCanvasTarget::Ext`, `CanvasStylePreset`, and the unused Canvas editor/Horology-target helper methods have been removed. `theme.rs::for_ext_widget_theme` was also dead and is deleted. `config.rs` no longer parses or serializes `ext_widget_*`, `ext_elem_*`, `ext_elem_font_*`, `ext_horology_*`, notes or world-clock keys. Existing INI files remain loadable: the parser ignores these obsolete unknown keys, while the six-slot music/Control Center transform migration remains covered. A regression assertion confirms removed legacy keys are not written back to disk. Dock-specific `w_clock` / `w_tray` / `w_hud` / `w_util` and other shared renderer configuration is deliberately retained for the next dock/top-bar separation pass.

**Suite Gallery removal (current commit; Windows CI pending).** The `suites` module and its 279 KB renderer/preset catalogue are removed from `main.rs` and the repository. Suite preview-file generation is no longer called during config initialization. The suite palette fallback is removed from `theme.rs`, and suite-only config tests were deleted; the general taskbar/edge-hover defaults test remains. The legacy `AppConfig.active_suite` string and its INI read/write path remain intentionally inert for backwards-compatible parsing; no active menu-bar path reads it.



- Windows MSVC run `48608033316` passed `cargo check --locked --all-targets` and `cargo test --locked --no-run` for the overlay-removal/helper-extraction commit `4172c41`. This workflow compiles test binaries but does not execute the full test suite.
- Windows MSVC run `48608568230` passed the follow-up cleanup commit `dc3143a` after removing obsolete installed-app enumeration/icon-cache classes, the overlay bitmap-cache wrapper and overlay-only clip/ambient/sun-orb helpers. Both all-target checking and test-binary compilation succeeded.

**CI follow-up (run `48606546107`, failed; corrected).** The schema split initially missed `encode_search_query` and broke the legacy `ExtWidgetTheme`/`ExtWidgetConfig` paths. Commit `ed1d135` made the encoder crate-visible and restored type compatibility exports. The duplicate test attribute was removed in `cc29a93`. Windows MSVC run `48607286883` passed all-target checking and test-binary compilation for `cc29a93`.

Removed from `src/main.rs` and the repository:

- The old Studio controller and updater (previous commit): `src/settings_ui.rs`, `src/updater.rs`.
- Animated wallpaper runtime: `src/video_wallpaper.rs` and all seven `src/live_wallpaper_*.rs` modules.
- Smart-rule runtime: `src/smart_rules.rs`.
- Ambient soundscape playback engine: `src/soundscapes.rs`.
- Bundled wallpaper media: `assets/live_scenes/` and `assets/Autumn_Sanctuary_Starter.mp4`.

The runtime no longer constructs or owns wallpaper, smart-rule or soundscape engines; it no longer registers wallpaper worker messages/timers, updates wallpaper playback during window/game events, syncs wallpaper shader audio, or tears down Media Foundation playback. The menu-bar visualizer now considers only retained taskbar/dock/widget audio paths.

`SoundscapeTrack`, wallpaper playback settings/path/cache helpers and smart-rule preferences have now been removed from `AppConfig`. Their old INI keys are intentionally ignored and are not re-serialized. `secondary_dock_edge` remains because multi-monitor top-bar geometry still consumes it. `theme::ensure_wallpaper_palette_for_config` remains only as a sampler for the current Windows desktop wallpaper; it is not an animated wallpaper engine.

Remaining dependency work:

- `src/desktop_widgets.rs` has been deleted. The overlay had already been detached from `main.rs`; the shared helpers still needed by the menu bar, Quick Settings, clock/media rendering, suite previews and Rainmeter renderers now live in `src/widget_primitives.rs`.
- `widget_primitives.rs` retains DirectWrite font/text-format support, foreground-cache primitives, transform/layout helpers, Dynamic Island media rendering, `WidgetHitZone`, `LocalTimeInfo` and `chrono_local`. App launching/icon decoding remains separately owned by `src/bar_render_support.rs`.
- All remaining consumers (`widgets_extra.rs`, `widgets_phase2.rs`, `suites.rs`, `horology_widgets.rs`, the three Rainmeter renderer modules and `main.rs`) import from `widget_primitives.rs`; no active source module should reference `desktop_widgets`.
- The old desktop overlay renderer and its module-local tests are removed. A follow-up trim deleted unused Start Menu app enumeration/icon-cache classes, the obsolete overlay bitmap-cache wrapper, and overlay-only clip/ambient/sun-orb helpers from `widget_primitives.rs`. The retained helper module should stay limited to APIs imported by active menu-bar, media, clock and skin-renderer consumers.
- `src/mac_dock.rs` remains the host for top-bar rendering, menu popovers and dock internals; keep it until unused bottom-dock code can be isolated safely.
- Complete in this commit: inert wallpaper/soundscape/smart-rule fields, serialized enum/catalogues, custom wallpaper path/cache helpers and their portable-mode migration. Legacy config keys are ignored; Windows wallpaper palette/backdrop sampling remains active.
- Review `src/theme.rs`, `src/dock_themes.rs`, `src/suites.rs`, `src/rainmeter_*`, `src/widgets_*` and `src/horology_*` after widget extraction.

`AutumnWatchdog.exe` remains required for crash/recovery and taskbar restoration. Do not remove it as part of wallpaper cleanup.

### Step 5 — Repo cleanup

Completed:
- `README.md` removed as explicitly requested; do not recreate unless asked.
- `assets/screenshots/` and its 12 showcase/demo files removed.
- Duplicate taskbar icon outputs and obsolete icon/video generation utilities removed.
- Legacy `package.ps1`, `package_msix.py` and `installer/AutumnDeck.iss` removed; source build remains `build.ps1` + `build.rs`.
- Obsolete `generate_screenshots.py` ignore entry removed.
- Wallpaper live-scene images/masks and starter MP4 removed with their playback engines.

Still pending:
- Completed: deleted all nine unreferenced files under `assets/fonts/` (1,736,808 bytes). Retained `assets/icons/App_Gemini.png`, `App_Wispr_Flow.png` and `App_settings_2.png` because `bar_render_support.rs` embeds/loads them; retained the application icon and both `.rc` files for native executable resources.
- Rewrote `PRIVACY.md` for the current AutumnBar menu-bar runtime. The source audit found no HTTP/network client calls; user-initiated support/product links open in the browser.
- Remaining: continue the shared dock/top-bar renderer separation and audit obsolete configuration/build identity. No other bundled font files remain.

### Step 6 — Verify

- Windows MSVC CI runs `48594026073`, `48596769287`, `48597454120`, `48603476469`, `48605402298`, `48607286883`, `48608033316` and `48608568230` passed `cargo check --locked --all-targets` and `cargo test --locked --no-run` for successive runtime-detachment, icon-helper extraction, widget-config schema, desktop-overlay deletion and dead-helper cleanup commits. The latest verified code commit is `dc3143a`.
- CI currently compiles test binaries without executing the full test suite. Historical pre-refactor result was 214 passed / 8 failed; two failures belonged to the deleted Studio module and six dock-layout failures remain historical until tests are rerun.
- Manual runtime smoke test remains outstanding: top bar rendering, native Windows taskbar untouched, menus/popovers/clock, settings live apply, tray quit and Start-with-Windows.


---

## 5. Toolchain notes (this machine)

- `cargo 1.100.1`, Rustup home `C:\Users\USER\.rustup`.
- Default toolchain is **`stable-x86_64-pc-windows-gnu`**; `stable-x86_64-pc-windows-msvc`
  is also installed. `~/.cargo/bin` is **not on PATH** — prepend it:
  `$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"`
- `cargo check` passes on **both** toolchains.
- `cargo test` must be run with **`cargo +stable-msvc test`**. The GNU default fails at build
  time with `dlltool.exe: program not found`. The MSVC toolchain works and does not need the
  full VC Tools workload for `test` — only `check`/`test`, no installer packaging.
- `build.rs` links `assets/AutumnDeck.res` / `assets/AutumnWatchdog.res` when present and
  silently skips them when absent (so `*.res` being git-ignored is not fatal).

---

## 7. Historical test baseline (before Studio/updater removal)

`cargo +stable-msvc test` previously reported **214 passed, 8 failed** before the Studio/updater removal. Two failures belonged to the deleted `settings_ui` module; six pre-existing `mac_dock` layout tests remain listed below. This is historical data, not a result for the current commit. The Windows CI currently compiles test binaries but does not execute them.

| Test | Assertion | Cause |
|---|---|---|
| `mac_dock::tests::clean_top_bar_config_pure_dock_and_smart_edge_swap` | `left: FullWidth / right: Auto` | default style is now `FullWidth` per plan |
| `mac_dock::tests::bottom_stacked_top_bar_stacks_below_bottom_dock_and_combines_work_area_reserve` | `left: 1 / right: 2` | dock layout no longer produces the expected reserve |
| `mac_dock::tests::high_stability_secondary_dock_edge_work_area_and_stress_layout` | `left: 0 / right: 2` | dock slot count is 0 under `menu_bar_only` |
| `mac_dock::tests::dock_96px_250mag_keeps_tray_clock_crisp_and_scales_hovered_apps_cleanly` | `left: 0 / right: 1` | same — no dock slots built |
| `mac_dock::tests::max_icon_size_96_keeps_all_tray_slots_centered_scaled_and_non_overlapping` | `96px chevron width must scale up (got 42.49)` | slot widths no longer scale without pinned apps / dock layout |
| `mac_dock::tests::windows11_full_bar_center_vs_left_and_split_tray_right_pinning` | centering assertion | same |

The two `settings_ui` test rows are omitted because their entire test module has been deleted. Re-run the suite before treating the remaining six known dock-layout failures as current.

---

## 6. Suggested working order

1. Run Windows MSVC CI for the Horology data-only schema extraction and renderer deletion.
2. Inspect `mac_dock.rs` and `dock_themes.rs` to separate active top-bar/popover functionality from invisible bottom-dock and dock-only theme logic.
3. Audit remaining fonts/icons and keep only assets loaded or embedded by the menu bar and tray.
4. Run `cargo test --locked` and complete a manual Windows runtime smoke test for top bar, native taskbar, Quick Settings, Wi-Fi/Bluetooth, battery, clock, media controls, settings and tray quit.

Keep the app compiling after every slice.

## 8. Repository snapshot after cleanup (2026-12-11)

- Current tracked files after the font cleanup: 35.
- Current tracked content: 3.48 MiB (3,646,270 bytes; GitHub tree blob-size sum, not checkout size or release binary size).
- Original baseline tree: 93 files / 21.20 MiB (22,229,712 bytes). Current tree: 35 files / 3.48 MiB (3,646,270 bytes).
- Compared with baseline commit `97659ba`, 58 tracked files totalling 18,583,442 bytes (~17.72 MiB) have been removed. The font cleanup deleted 9 unreferenced bundled font files totalling 1,736,808 bytes; native resource scripts and three embedded menu-bar icon PNGs remain.
- `README.md`, `assets/screenshots/`, `assets/live_scenes/`, `assets/fonts/` and starter wallpaper media are intentionally absent. Do not recreate a README unless explicitly requested.
- `AutumnWatchdog.exe` remains needed for crash/recovery and taskbar restoration.

## 9. Build verification automation

Added `.github/workflows/autumnbar-ci.yml` to compile on `windows-latest` with the stable MSVC Rust toolchain for pushes to `main`, pull requests, and manual dispatch. It runs `cargo check --locked --all-targets` and `cargo test --locked --no-run`. The workflow deliberately compiles test binaries without executing the known 214-pass / 8-fail legacy test baseline; once those tests are reconciled, add a full `cargo test --locked` gate.

### Latest config-schema cleanup — in this commit

- `src/widget_config.rs` deleted (all symbols were unused outside the legacy preference/configuration path).
- `src/config.rs` reduced by removing extended desktop widget preferences, per-widget Canvas target helpers, notes and world-clock persistence.
- Legacy INI keys are ignored without breaking parse; serialization no longer re-emits these removed keys.
- `src/theme.rs` extended-widget preview palette helper and `main.rs` module declaration removed.
- Verification: CI for parent commit `e9eee2e` passed (`48611589987`). CI for this cleanup commit will be triggered by the push; full test execution remains a separate requirement.

### CI repair note

The initial Windows CI run for this commit (`48613923249`) exposed one missing closing brace in `parse_config_body`: deleting the obsolete notes/world-clock parser branch had also removed the close for the final `custom_skin_*` fallback branch. This follow-up restores the missing delimiter; Windows CI is required to confirm the repair.

### Latest Rainmeter preference cleanup — this commit

- Deleted the `RainmeterCategory`, `RainmeterSkinId`, `RainmeterPackId` and `RainmeterSkinConfig` catalogue/configuration types (38 skin entries and 11 packs).
- Removed `AppConfig.custom_skins`, its defaults, dead custom-skin helper methods, and the `custom_skin_*` INI reader/writer. Legacy keys are ignored on load.
- Removed `active_suite` and `widgets_enabled` fields plus their INI persistence. The old active-suite diagnostic label was removed.
- Simplified the display-change gate in `main.rs`: only the active `game_mode_pause` behavior remains; the deleted desktop-widget/Rainmeter overlay flags no longer gate it.
- No menu-bar renderer or shared dock/bar configuration was intentionally removed in this slice.
- Windows CI for preceding parser fix `e1f1e4b` passed all-target `cargo check` and test-binary compilation. CI for this commit is pending; full unit-test execution and interactive runtime smoke testing are still outstanding.

### Desktop-widget preference schema cleanup — this commit

- Removed 148 inactive `AppConfig` fields and defaults, including desktop clock/music catalogues, old App Launcher/Vitals/Control Center overlay styling, Studio theme settings and per-element transforms/fonts.
- Removed the old Clock/Music/Canvas type catalogues, dead App/Clock/Music palette helpers, and tests that only exercised removed desktop widgets.
- Preserved menu-bar settings: `widgets_24h`, secondary-display support, top-bar wallpaper palette matching, the `apps` pinned-shortcut vector, Quick Settings, shared `w_*` presentation options and Taskbar Music Visualizer themes.
- `any_match_wallpaper()` now refers only to the active top-bar wallpaper palette preference. Legacy `dynamic_accent_enabled` migrates only to that top-bar preference.
- Removed desktop Clock/Music theme-file generation and legacy Canvas slot migration. Legacy overlay INI keys are ignored and are not re-emitted; a regression test checks that menu-bar clock and app-pin settings still round-trip.
- Windows MSVC CI passed on the immediate parent repair commit `38f81db`: `cargo check --locked --all-targets` and `cargo test --locked --no-run` both succeeded. The Horology-deletion commit itself still requires its own CI run. Full `cargo test --locked` execution and a manual runtime smoke test remain pending.

### CI repair — stale `viz_eco_fps` references

- Windows CI for `66d818e` failed because the removed legacy `viz_eco_fps` compatibility field was still written in `AppConfig::set_anim_fps` and asserted in the FPS/config export tests.
- The field was not part of the active animation model: `anim_fps`, `anim_frame_ms`, `dock_anim_fps` and `effective_anim_fps` provide the actual runtime behavior. Removed only the orphaned write and old-field assertions; all frame-rate cadence, clamping, INI `anim_fps` round-trip and legacy unknown-key handling remain tested.
- The old `viz_eco_fps=1` INI test fixture remains deliberately, confirming that this removed legacy key is harmless and ignored.
- Follow-up Windows CI is pending for this repair commit.

### Horology preference catalogue removal — this commit

- Deleted `src/horology_config.rs`, the remaining data-only catalogue of 10 Horology themes and per-part bezel/dial preferences. The desktop widgets that consumed this schema were already removed; no active renderer or menu-bar surface referenced it.
- Removed `mod horology_config;` from `main.rs` and the dead `ThemePalette::for_horology` adapter from `theme.rs`.
- Kept the distinct `TaskbarTheme::SwissHorologyDock`, `SkeletonHorologyCalibre` and shared `realistic_pbr` taskbar theme materials; those still feed the visible menu-bar/taskbar theme system and are not the removed per-widget Horology catalogue.
- The preceding FPS-compatibility repair `38f81db` passed Windows MSVC CI. The Horology deletion commit `90dba50` is being validated separately by Windows CI run `48618512959`.

### Windows CI confirmation — `38f81db`

- The `viz_eco_fps` follow-up fix passed Windows MSVC CI run `48618271094`.
- Successful steps: `cargo check --locked --all-targets` and `cargo test --locked --no-run` (test binaries compiled; tests were not executed).
- The subsequent handoff-only documentation commit `8367bac` records the successful FPS-repair CI result; the Horology source change remains `90dba50` and is independently covered by CI run `48618512959`.

### Legacy playback preference-schema cleanup — this commit

- Removed the unused live-wallpaper theme catalogue, wallpaper FPS/gallery types, custom wallpaper file path/cache/repair helpers, and playback-only `AppConfig` fields.
- Removed soundscape and smart-rule preference enums/fields/defaults/INI parser+writer entries; retained `secondary_dock_edge` because multi-monitor top-bar geometry still consumes it.
- Old wallpaper/soundscape/smart-rule INI keys are ignored during load and are no longer written back. A regression test checks this while preserving secondary dock-edge parsing.
- Removed wallpaper-cache directory migration and setup-import wallpaper fallback logic/tests; portable mode continues to migrate Themes, Diagnostics, Shortcuts and pill-cache data.
- Preserved Windows desktop wallpaper sampling and blurred backdrop generation for translucent bar surfaces. Removed obsolete guards for animated wallpaper playback, which no longer exists.
- Initial Windows CI run `48624540603` exposed three stale refactor references: a duplicate `secondary_dock_edge` field, an obsolete live-wallpaper backdrop test, and a diagnostics test fixture that still set the removed `wallpaper_path`. These are corrected in the follow-up commit. CI must be rerun; the workflow compiles all targets and test binaries but does not run the full test suite. Interactive Windows smoke testing remains outstanding.


### CI correction — follow-up to `d054237`

- Removed the accidentally duplicated `secondary_dock_edge` field while retaining its original declaration and parser/writer support.
- Deleted the now-invalid bottom-dock test that asserted animated-wallpaper cache eviction; the removed runtime no longer has an animated wallpaper mode.
- Removed a diagnostics export test fixture that assigned the deleted custom wallpaper path. The path-sanitization test now uses a generic sample-file path.
- The failed check run was `48624540603`; it stopped at `cargo check --locked --all-targets`, so the test-binary build step was skipped. New Windows CI is required before proceeding.


### Windows CI confirmation — wallpaper/soundscape preference cleanup

- Run `48625098351` passed on source commit `7e6304ec859d5d147a4b9790b568ff053ff9ce4d`.
- Successful steps: `cargo check --locked --all-targets` and `cargo test --locked --no-run` on Windows MSVC.
- The following commit `61e1ecb` only removes unreferenced font assets and updates `PRIVACY.md` / `HANDOFF.md`; no Rust source changed after the successful build.
- CI does not execute unit tests. The historical 214-pass / 8-fail baseline and the removed bottom-dock-only expectations still need a full test reconciliation before enabling `cargo test --locked` as a required gate.

### Legacy launcher and Store/update configuration cleanup — this commit

- Removed `AppConfig.apps` and `default_apps`; these only served legacy `app_count` / `app_N_*` INI parsing, portable localization and serialization. The active bar launcher pins remain `mac_dock_pinned`.
- Old `app_count`, `app_N_*` and `app1_*` keys are ignored. Updated regression tests verify that `dock_pin_count` and `dock_pin_N_*` still load and round-trip.
- Removed inactive Store-rating fields, their first-run startup write gate, and obsolete auto-update preference fields/INI persistence. The updater runtime/UI and the watchdog's orphaned portable-update staging path have now both been removed.
- Removed unreferenced Store rating/product/update URLs, developer tip URLs, generic shell/browser helpers and their tests. Preserved MSIX package identity and Windows startup-registration helpers because Start with Windows still depends on them.
- `dock_custom_icons` and their helpers remain because active launcher icon customization still consumes them.
- Fresh Windows MSVC CI is required for this source change. The workflow compiles all targets and the test binary but does not execute unit tests. Manual Windows runtime verification remains outstanding.

### CI repair — missing `dock_custom_icon_*` parser delimiter

- Windows CI run `48628480049` for commit `6d7a30e` failed at `cargo check --locked --all-targets` with an unclosed delimiter in `parse_config_body`, immediately after the `dock_custom_icon_*` INI fallback branch.
- The app-list/Store preference cleanup removed a closing brace for that `else if` branch. Restored the missing brace only; no parser behavior, config fields or serialized keys were changed.
- This repair requires a fresh Windows MSVC CI run. The test-binary compilation step was skipped by the failed run. Full test execution and runtime smoke testing remain outstanding.
### CI test execution upgrade — current work

- Windows MSVC run `48631656260` passed both `cargo check --locked --all-targets` and `cargo test --locked --no-run` on commit `3ff1654` after repairing the parser delimiter.
- The workflow step is being changed from test-binary compilation only to `cargo test --locked`, so the next push will expose the actual remaining runtime-independent test failures instead of hiding them behind `--no-run`.
- Expected historical debt: six `mac_dock` tests asserting bottom-dock geometry that is disabled by `menu_bar_only`. Reconcile them against current AutumnBar behavior; do not restore bottom-dock defaults solely to satisfy obsolete tests.

### Latest test-contract update and engine guard

- The six obsolete dock-oriented tests were replaced with menu-bar-only tests covering top-bar defaults/popovers, top/bottom work-area reserves, multi-monitor reserves, high-DPI top-bar slot bounds and suppression of persisted legacy dock preferences. The diagnostics redaction test fixture was corrected to include the path it asserts is redacted.
- Windows MSVC CI on commit `728fc25` compiled all targets and ran 112 tests: **110 passed, 2 failed**. Both failures were real: `MacDockEngine::rebuild_slots()` still built pinned/running-app and other bottom-dock slots even when `menu_bar_only` was true.
- This commit adds an early `menu_bar_only` return after foreground-app discovery. It clears dock slots, slot keys, group order and per-pane dock animation maps, while retaining the foreground-app title and monitor panes required by the top bar. It does not disable the shared engine or top-bar popovers.
- Fresh Windows MSVC `cargo check --locked --all-targets` and `cargo test --locked` are required to verify this guard.

### Legacy dock test fixture mode

- The CI run for `4f263b9` confirmed the new menu-bar-only guard is active, but six tests that intentionally exercise legacy bottom-dock layouts were still constructing `AppConfig::default()` without opting out of the new AutumnBar default.
- These six fixtures now explicitly set `menu_bar_only = false` before testing legacy bottom-dock behavior. This preserves both coverage tracks: AutumnBar tests verify no bottom-dock slots are built, while legacy renderer tests continue testing the prior dock geometry independently.
- No production behavior was changed in this test-fixture correction. Fresh Windows MSVC CI is pending.
### Fixture syntax correction

- Windows CI run `48634252615` did not reach tests: `cargo check --locked --all-targets` reported two missing semicolons in the newly edited `artisan_dock_parity...` and `clean_minimal_bottom_dock...` test setup lines.
- The two `apply_taskbar_theme_preset(th);` statements are corrected. This was a syntax-only test-fixture correction; production code and the `menu_bar_only` engine guard are unchanged.
### Taskbar Styler runtime isolation — implementation in this commit

- AutumnBar now constructs `TaskbarStyler::new_menu_bar_mode()` rather than the legacy constructor. The new constructor creates no taskbar glass/blur HWNDs, no D2D render target/factory, no UIA worker thread and no `Local\\AutumnTaskbarTapCfg` shared-memory mapping.
- It retains only an inert compatibility object so older controller branches can safely call styler methods while the menu-bar edition is selected. The old taskbar styling APIs are guarded and return without touching Explorer/taskbar state.
- `main.rs` no longer registers old taskbar overlay window classes. The old `--repair-acl` CLI entry remains as a compatibility no-op.
- A one-time legacy surface/TAP detach runs at startup to clean up any Explorer state left by an older AutumnDeck installation; Explorer is restarted only when that detach explicitly reports it is required.
- The heavyweight taskbar-styler renderer is now source-deleted (replaced by the inert 52-line compatibility façade), while `legacy_restore.rs` intentionally retains only the recovery operations required to clean old installs. The separate TAP C++ DLL sources/build stage are tracked in the latest cleanup commits below.
### TaskbarStyler no-resource constructor regression test

- Added `menu_bar_mode_constructor_allocates_no_taskbar_resources` to `src/taskbar_styler.rs`.
- It asserts the AutumnBar constructor creates no glass/blur HWNDs, no shared-memory TAP map/view, no secondary overlay states, no D2D factory/render target, and reports no taskbar TAP connection or visualizer energy.
- Verified runtime-isolation commit `67b99a1` with Windows MSVC CI run `48634918947`: `cargo check --locked --all-targets` succeeded; `cargo test --locked` passed 112 AutumnDeck tests and 1 watchdog test. This new regression test requires one additional CI run.
### Remove heavyweight PBR renderer from the menu-bar build

- Removed `src/realistic_pbr.rs` (approximately 99 KB of CPU texture baking, Direct2D PBR surfaces, bevels and interactive surface physics).
- Removed the PBR material branch from `draw_dock_shelf_and_art_with_ripple`; the legacy bottom-dock renderer now uses its existing generic shelf/art rendering path instead of allocating PBR material textures. This path is not used by the AutumnBar top menu bar.
- Removed `DockArtLayer::pbr_material`, the now-unused `ThemePalette::for_pbr_material` bridge and all PBR cache eviction calls from the controller, dock engine and legacy taskbar styler.
- Kept `ThemePalette::for_realistic_theme` and its string-keyed palette definitions because `dock_themes.rs::dock_palette` still uses those colors for theme palette presentation. This does not require the PBR bitmap/Direct2D renderer.
- The top menu bar renderer and Control Center/clock popover code were not modified by this PBR removal.
- Windows CI is required to verify compilation/tests after this extraction. Manual top-bar, theme and popover smoke tests remain required on the user's Windows PC.
### Extract menu-bar palette resolver from taskbar styler

- Moved the theme palette resolver and its elemental accent palette table into `src/menu_bar_palette.rs` as `effective_menu_bar_palette`.
- `src/mac_dock.rs` now imports the menu-bar palette module directly; palette resolution no longer depends on the taskbar overlay module.
- The extracted module keeps wallpaper-matched palette and custom accent behavior. The old taskbar-styler visualizer and overlay drawing code remain separate and are not copied into the new module.
- This is a preparatory refactor for deleting `taskbar_styler.rs`; fresh Windows CI is required.
### Remove legacy bottom-dock FFT visualizer state

- Removed `MacDockEngine::dock_viz`, its 12-band audio copy, per-frame hover physics and the bottom-dock `draw_taskbar_viz_in_rect_themed` rendering call.
- `sync_audio_bands` still updates the top/menu-bar tray animation state; the independent popover/media surfaces remain. Only the old bottom-dock VU/particle/ripple visualizer was removed.
- The top-bar palette functions are now in `menu_bar_palette.rs`, so `mac_dock.rs` no longer needs any `VizSnapshot`/`TaskbarStyler` types for this renderer.
- Fresh Windows CI is required before treating the cleanup as verified.

### Watchdog portable-update helper removal — current commit

- Removed `strip_zone_identifier`, `replace_file_with_old_fallback`, `apply_staged_portable_files` and `run_apply_portable_update` from `src/watchdog.rs`.
- Removed the obsolete `--apply-portable-update` CLI branch and its only unit test. The main `--watchdog` path, parent-process wait, clean-exit event handling, legacy taskbar/TAP recovery and work-area recovery are retained.
- The removed update code had copied `AutumnDeck.exe`, `AutumnWatchdog.exe`, `AutumnXamlTap.dll`, `AutumnDeck.ico`, README and starter wallpaper assets into a portable install. The corresponding updater runtime and UI were already deleted, so no supported caller remained.
- Current commit needs fresh Windows MSVC CI. Previous successful run `48637239293` was on parent `c408242`.
### Remove old Taskbar Styler renderer and isolate legacy recovery — current commit

- Replaced the 453 KB `src/taskbar_styler.rs` renderer with a small inert compatibility façade. It creates no taskbar glass/blur windows, UI Automation worker, Direct2D render target, TAP bridge/shared-memory mapping or visualizer state. Its methods return inert values and do not modify Explorer or the native taskbar.
- Removed the old Direct2D taskbar pill/overlay renderer, UIA pill measurement, TAP injection bridge, taskbar glass/blur drawing, overlay visualizer physics/rendering, TAP DLL staging/ACL helpers and the old renderer's test suite. The active menu-bar renderer and `menu_bar_palette.rs` remain separate and unchanged.
- Extracted old-version recovery functions from `watchdog.rs` into `src/legacy_restore.rs`, shared by the main app and watchdog. This retains cleanup of old shared TAP state, detach messages for previously injected TAP windows, taskbar surface/DWM restoration, native taskbar visibility and work-area restoration, plus a last-resort Explorer restart.
- Main app and watchdog now call the shared recovery module. The watchdog still waits for the main process and repairs taskbar/work-area state after an unclean exit. Do not remove `AutumnWatchdog.exe`.
- Removed obsolete lifecycle TAP status fields and support-bundle TAP DLL/ACL/staging diagnostics. Support-bundle file reveal now uses `std::fs::canonicalize`.
- Deleted `tap/AutumnXamlTap.cpp` and `tap/AutumnGuard.cpp`, and removed the TAP DLL compiler stage from `build.ps1`. No new TAP DLL is built or injected; legacy-detach logic remains only to clean older installs.
- The current commit's Windows MSVC CI is pending. Previous full-suite CI run `48640993237` passed on `9b4ee9a`; run `48642892317` was triggered for parent `1a57b22`. After the current run succeeds, remove dead controller branches that still call the no-op façade, then audit `taskbar_hide.rs` for the minimal work-area/recovery API needed by the top bar.

### CI correction after taskbar renderer extraction

- Windows CI run `48642892317` confirmed `cargo check --locked --all-targets` passes. `cargo test --locked` ran 101 tests: 100 passed and `tests::watchdog_skips_explorer_com_in_msix_and_windowsapps` failed because the new shared `is_packaged_windowsapps_path` helper matched two literal backslashes instead of normal Windows path separators.
- Corrected the helper to detect the `windowsapps` path segment case-insensitively. The main test already exercises a normal WindowsApps path and should now pass.
- Removed the remaining `[TapDiagLogTail]` diagnostic section that looked for the obsolete `%TEMP%\\autumn_tap_diag.log` emitted by the retired TAP renderer.
- Fresh Windows MSVC CI for this corrective commit is required before treating the extraction as verified.
### Remove the final TaskbarStyler compatibility layer — current commit

- Removed `TaskbarStyler` from `AppState`, startup construction, imports and `main.rs`; deleted `src/taskbar_styler.rs` rather than retaining a no-op façade.
- Removed dead `WM_APP_PILLS_READY` / `WM_APP_TAP_READY` handlers, five-second taskbar pill sync timer, three pill remeasure timers, UIA tray-pill reorder/location tracking and associated helper functions.
- Removed old overlay/glass window hit-test/paint handling, obsolete bottom taskbar overlay/VU visualizer tick state and no-op styling calls from mode evaluation, display/preferences changes, edge peek and shutdown. The active bar renderer (`mac_dock.rs` + `menu_bar_palette.rs`) and its live VU meter remain.
- Simplified boot settling to check only the native Windows taskbar. `update_viz_timer` schedules animation only for the top bar's live tray VU meter; elemental menu-bar effects continue to use `TaskbarVizStyle` through `menu_bar_palette.rs`.
- Preserved `TaskbarHider` for required top-bar work-area reservation and restoration of native taskbar state left damaged by older installs or an abnormal exit. Preserved `legacy_restore.rs` and `AutumnWatchdog.exe` for recovery.
- Previous Windows MSVC CI run `48643367835` passed `cargo check --locked --all-targets` and 101 unit tests on parent `bdc99af`. This controller cleanup requires a fresh Windows CI run and manual Windows runtime testing.
