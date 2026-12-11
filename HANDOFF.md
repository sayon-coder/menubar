# AutumnBar — Continuation Handoff

Last updated: 2026-12-11
Repository: https://github.com/sayon-coder/menubar  
Default branch: `main`  
Checkpoint before this commit: `4e0752a26c5d4d4f4b37eb4bf35fcdb77ad92b21`

## Product target

**AutumnBar** is a single lightweight Windows application that provides the macOS-style top menu bar only.

Required behaviour:
- Keep the existing top bar, clock, active-app label, menu interactions, popovers and Quick Settings.
- Keep Wi-Fi, Bluetooth, audio, battery, brightness and media integration where already supported.
- Keep the native Windows taskbar visible and functional at the bottom. The top bar may reserve its own work-area strip.
- Keep the small native Menu Bar settings window, live-apply, system-tray controls, Start-with-Windows and clean Quit.
- Do not bring back wallpaper, desktop widgets, Rainmeter, onboarding, Studio, updater, smart rules or bottom-dock products.
- The user explicitly requested that `README.md` be deleted. Do not recreate it.

## Verified state at checkpoint

- The original oversized AutumnDeck source tree has been reduced to **33 tracked files, approximately 2.84 MiB** (sum of tracked Git blob sizes; not the release executable size or installed size).
- `README.md` and `assets/screenshots/` are absent.
- Removed legacy wallpaper playback and wallpaper shaders, old Studio/settings UI, updater, smart rules, desktop-widget/Horology/Rainmeter/suite renderers, old TaskbarStyler renderer and TAP DLL build.
- `src/menu_bar_ui.rs` is the active lightweight native settings window.
- `src/menu_bar_palette.rs` separates the menu-bar visualizer/palette path from the former taskbar styling engine.
- Unused old native-taskbar appearance INI fields have been removed: `tb_viz_opacity`, `tb_viz_mirror`, `tb_show_backdrop`, `tb_show_rim`, `tb_custom_bg_rgb` and `tb_custom_tray_bg_rgb`. Old INI keys are ignored.
- Removed startup generation of the obsolete `Themes/Taskbar_Live_Themes` and `Themes/Taskbar_Music_Themes` folders. Removed the visualizer-mirror value from all 62 theme preset tuples.
- Removed the dead onboarding command, first-run onboarding popup routing and persisted `onboarding_done` setting. Explicit `--settings`, normal launch and minimized launch remain.
- Removed the unused portable `.autumn` setup import/export helpers, native setup dialogs and their test. Normal `config.ini` persistence, atomic save, backup and recovery remain.
- Removed the DWM live-thumbnail popup window/class, DWM thumbnail registration/painting, thumbnail input handlers, hover-dwell state and popup-only timer cadence. Grouped running-app clicks now activate/toggle their windows directly. Removed `dock_hover_preview` and `dock_thumb_delay_ms` from `AppConfig`; old INI keys are ignored.
- Removed unused per-app dock custom-icon override config and the retired Studio font discovery/catalog code; native system icons and the custom Menu Bar UI remain.

### CI

Latest verified Windows MSVC workflow:
- Commit: `a37cbc321c2f49a2ff99aabbe48081f25b7ed4bf`
- Workflow run: [48799149435](https://github.com/sayon-coder/menubar/actions/runs/48799149435)
- `cargo check --locked --all-targets`: passed
- `cargo test --locked`: passed — 96 tests, 0 failed

The per-monitor backdrop migration, render-call fix, and final top-bar module dock-pane lookup removal are verified by Windows CI. This state-bundling refactor requires a fresh CI run.

## Licensing constraints — preserve unless rights are cleared

- The root `LICENSE` is the GNU GPL version 3 text and is byte-for-byte identical to the upstream `Shreyas123g/AutumnDeck` license file. The current Rust package and substantial retained implementation are derived from that GPL-3.0 codebase.
- Do **not** delete `LICENSE`, remove inherited copyright notices, or substitute MIT/proprietary terms as a cleanup shortcut. Removing the file does not relicense the inherited code. GPLv3 requires license/notices to accompany conveyed copies and modified versions; a different license requires permission from the relevant copyright holders or a clean-room replacement of the inherited code.
- Upstream source: https://github.com/Shreyas123g/AutumnDeck. GPLv3 text: https://www.gnu.org/licenses/gpl-3.0.en.html. Any future relicensing request requires an explicit rights/provenance review first.

## Active architecture — do not delete blindly

| File | Purpose / preservation rule |
|---|---|
| `src/main.rs` | Win32 message loop, lifecycle, tray, system hooks, top-bar timers, work-area reservation and recovery coordination. Native taskbar mode/auto-hide scheduling has been removed. |
| `src/mac_dock.rs` | **Shared legacy engine.** Hosts the active top bar and Quick Settings, but still contains the old bottom dock, pinned-app model, drag/drop, hover/slot logic and dock menus. The DWM thumbnail-preview subsystem has been removed. Extract top-bar paths before deleting this file. |
| `src/dock_themes.rs` | Contains active top-bar acrylic/theme/layout/popover helpers mixed with large bottom-dock art/material/rendering code. Keep the top-bar paths. |
| `src/menu_bar_ui.rs` | Active native settings UI. Keep. |
| `src/menu_bar_palette.rs` | Active top-bar palette/visualizer. Keep. |
| `src/system_media.rs` | Active Windows media, audio, Wi-Fi, Bluetooth and device/Quick Settings integration. Keep. |
| `src/taskbar_hide.rs` | Retained only for native taskbar detection, work-area reservation/refit and emergency restore. Legacy hide, settle, edge-peek, re-hide and monitor-geometry cache paths have been removed. |
| `src/legacy_restore.rs` and `src/watchdog.rs` | Recovery for damaged legacy shell/taskbar states and abnormal exit. Keep unless the recovery architecture is deliberately replaced. |
| `src/config.rs` | Still contains extensive old bottom-dock/taskbar schema, defaults and INI support. Trim incrementally; preserve active top-bar settings and legacy config migration. |
| `src/glass_menu.rs`, `src/liquid_backdrop.rs`, `src/dcomp_surface.rs`, `src/bar_render_support.rs` | Shared native glass, composition, Direct2D and menu-bar rendering infrastructure. Audit call sites before pruning. |
| `src/theme.rs` | Current desktop wallpaper sampling/profile support used to tint translucent bar surfaces. This is not the old video/live-wallpaper product; retain only as long as the menu bar uses Match Wallpaper. |
| `src/diagnostics.rs` | Startup/recovery diagnostics and support log export. Audit obsolete product-specific entries. |

### Critical invariants

1. Never hide `Shell_TrayWnd` in the AutumnBar runtime. Keep the normal Windows taskbar available.
2. Preserve `TaskbarHider::apply_dock_work_area` (or a replacement) for the top bar's reserved strip.
3. Preserve emergency restoration of taskbar state left damaged by older installs or abnormal exits.
4. Keep `AutumnWatchdog.exe` until its recovery function is replaced and tested.
5. Preserve the existing per-user data path under `%APPDATA%\\AutumnDeck` for upgrade compatibility. Do not rename or migrate it casually.
6. Do not delete shared theme functions/types merely because the bottom dock is disabled. The top bar uses part of the current theme/rendering engine.

## Progress in this continuation

- Bundled the extracted menu-bar pane collection and its Control Center popover into `TopBarState` in `src/mac_dock/top_bar_pane.rs`. `MacDockEngine` now owns a single top-bar state object instead of separate `top_bar_panes` and `top_popover` fields; internal render, input, lifecycle and test references use that object. Rendering and input logic are unchanged. Requires fresh Windows MSVC CI.
- Moved `MonitorBackdropCache` out of `DockMonitorPane` into a neutral `MacDockEngine.monitor_backdrops` collection keyed by monitor bounds. Monitor reconciliation preserves one shared cache per enabled display; dock painting, top-bar painting and Control Center popover software-blur fallback borrow that cache. Cache ownership no longer flows through dock panes. Verified by Windows CI after the render-call fix in commit `f1752c477375508db16cd1957adad6b47d47df38` and the top-bar collection guard in commit `a37cbc321c2f49a2ff99aabbe48081f25b7ed4bf`.
- Fixed the compile regression from the shared backdrop move: `render_pane` now receives the matching per-monitor `MonitorBackdropCache` from `tick_pane`, and passes it to the surface renderer. The three E0425 errors in CI run [48792339709](https://github.com/sayon-coder/menubar/actions/runs/48792339709) are resolved; follow-up run [48798839259](https://github.com/sayon-coder/menubar/actions/runs/48798839259) passed both compile and tests.
- Removed the last direct dock-pane collection check from `src/mac_dock/top_bar_pane.rs`. `render_top_bar_at_index` now validates the two collections it actually indexes (`top_bar_panes` and `monitor_backdrops`) instead of checking `self.panes`. The extracted top-bar module no longer reads or references `DockMonitorPane` storage directly; verified by Windows CI run [48799149435](https://github.com/sayon-coder/menubar/actions/runs/48799149435).
- The independent `MacDockEngine.top_bar_panes` collection now passes Windows MSVC all-target compilation and the full `cargo test --locked` suite: commit `971aaf81757263f8568e0332784dff547cead733`, run [48790990189](https://github.com/sayon-coder/menubar/actions/runs/48790990189), 96 tests passed, 0 failed. The direct-construction test fallback preserves dock-only operation when no top-bar state exists yet. This replaces the earlier failed run documented below.
- Added defensive handling when a dock monitor exists without a corresponding top-bar state: work-area reserve preview falls back to that monitor's rect/DPI; normal and clock-only tick paths still update dock panes with `top_bar_shown=false` rather than skipping them. This corrects the six unit-test regressions triggered by direct pane construction while preserving the production invariant that monitor reconciliation creates one top-bar pane per enabled monitor. Fresh Windows CI is required.
- Fixed all callers of the new `tick_pane(..., top_bar_shown, ...)` signature after Windows CI identified the clock-only runtime path and 11 dock-focused test calls that had not been migrated. The clock-only path now zips the dock and topbar collections to supply actual visibility; dock-only tests explicitly pass `false`. This follow-up requires fresh Windows MSVC CI.
- Separated top-bar window ownership from `DockMonitorPane` into `MacDockEngine.top_bar_panes`. Monitor reconciliation reuses top-bar state by monitor bounds (with the existing primary-monitor geometry fallback), updates each pane's monitor identity, and explicitly destroys top-bar windows for removed displays. Tick, work-area, topmost, input-language, mouse, pointer, click and context-menu paths now pair the independent top-bar list with the dock monitor's shared wallpaper cache by monitor order. Rendering temporarily takes the paired records out of their vectors to preserve Rust's mutable-borrow guarantees. This collection split requires fresh Windows MSVC CI.
- Made the dock monitor's DPI calculation independent of the top bar: `DockMonitorPane::update_dpi` now reads only its own dock HWND and no longer falls back to `TopBarPane.hwnd`. Top-bar-only work-area calculations now use `TopBarPane.dpi_u`, refreshed after its HWND is ensured. This removes the remaining DPI ownership back-reference from the dock pane. Requires a fresh Windows MSVC CI run.
- Made `TopBarPane::ensure_window` self-contained: it now creates the HWND from the monitor bounds already stored on `TopBarPane`, rather than accepting another rectangle from the dock pane. Both normal tick and initial work-area reservation paths set monitor identity before ensuring the window. This change requires a fresh Windows MSVC CI run.
- Moved monitor geometry and primary-monitor identity into `TopBarPane`. The top-bar tick no longer accepts a temporary `TopBarMonitorContext`; it receives the top-bar pane plus the shared monitor backdrop cache directly. Monitor metadata updates mark the bar dirty only when its display identity or bounds actually change. Added regression coverage for monitor identity updates and no-op repeats. The wallpaper cache remains shared intentionally with the legacy dock. This change requires a fresh Windows MSVC CI run.
- Moved DPI ownership into `TopBarPane`. It now samples `GetDpiForWindow` from its own HWND and stores a clamped scale (1.0–2.5); `TopBarMonitorContext` no longer borrows the dormant dock HWND or `DockMonitorPane.dpi_u`. Added regression coverage for 96/120/144/192/384 DPI scaling. The per-monitor wallpaper backdrop cache remains shared intentionally. This change requires a fresh Windows MSVC CI run.
- Decoupled the top-bar tick/layout method from `DockMonitorPane`: it now receives `TopBarPane` and an explicit `TopBarMonitorContext` containing the monitor rectangle, primary-monitor flag and shared backdrop cache. The first context-split build needed a missing import in `mac_dock.rs`; that was fixed, and commit `20f38ad35471070cf5d765920880de93c837ee62` passed Windows all-target compile and the full test suite in run [48783262453](https://github.com/sayon-coder/menubar/actions/runs/48783262453).
- Windows CI run [48782540960](https://github.com/sayon-coder/menubar/actions/runs/48782540960) passed on commit `edb6bf1a6a61d94271f7efa3528c7d7b2e9c4811`: all-target compile and full unit-test suite passed. `render_top_bar_pane` now receives `TopBarPane`, monitor rectangle, DPI scale and `MonitorBackdropCache` directly. The five callers pass only those required fields.
- Replaced `tick_top_bar_pane(&mut DockMonitorPane, ...)` with `TopBarPane` plus `TopBarMonitorContext`. The context passes monitor geometry, primary-monitor status, the same DPI source HWND (dock HWND when present, otherwise top-bar HWND), mutable DPI scale and the shared backdrop cache. This removes the full dock pane type from top-bar tick and render methods. Requires fresh Windows MSVC CI.
- Windows CI run [48782029251](https://github.com/sayon-coder/menubar/actions/runs/48782029251) passed on commit `2964a1bed14cdc82a1b7ce2fe6dad363f5d5d3ca`: all-target compile and full unit-test suite passed. The extracted `MonitorBackdropCache` is shared by the dock, top bar and popover fallback; the updater no longer accepts `DockMonitorPane`.
- Decoupled `render_top_bar_pane` from `DockMonitorPane`. It now receives `TopBarPane`, monitor rectangle, DPI scale and the extracted cache directly. The five tick/input call sites pass those specific fields; the Direct2D paint path, hardware acrylic sync, layer update and show/resize behaviour are unchanged. Requires fresh Windows MSVC CI.
- Windows CI run [48781458143](https://github.com/sayon-coder/menubar/actions/runs/48781458143) passed on commit `9520cc023b7748d020893bbd2a0fe624b4c56d2e`: all-target compile and full unit-test suite both succeeded. The top-bar occlusion policy now receives only `TopBarPane` and a monitor rectangle, not `DockMonitorPane`; fullscreen/game pause, active-window overlap, title-bar intrusion and cursor hover rules remain unchanged.
- Extracted the wallpaper/blur bitmap cache into a dedicated `MonitorBackdropCache` type. Its updater now takes a monitor rectangle and cache rather than `DockMonitorPane`; the bottom dock, top bar and popover fallback continue sharing the same per-monitor bitmap/cache and four-second refresh policy. Cache reset/eviction and the multi-theme top-bar paint regression fixture are updated. Requires fresh Windows MSVC CI.
- Windows CI run [48781187812](https://github.com/sayon-coder/menubar/actions/runs/48781187812) passed on commit `18fca96f7feb7bab33f1b2cc34c6bf6b667c93d6`: all-target compile and full unit-test suite both succeeded after importing `TopBarPaintContext` into the parent module's multi-theme regression fixture.
- Narrowed `should_hide_top_bar_for_apps` so it receives only `TopBarPane` and the monitor rectangle instead of `DockMonitorPane`. The fullscreen policy, active-window overlap checks, title-bar intrusion test and cursor-hover exception are unchanged. Requires fresh Windows CI.
- Decoupled `paint_top_bar_surface` from the mixed `DockMonitorPane`: it now accepts the isolated `TopBarPane` plus `TopBarPaintContext` (monitor rectangle and cached backdrop bitmap/size). The normal application target compiled; the first all-target check exposed a missing parent-module import used by the multi-theme paint regression test. Added the explicit import in this follow-up; full Windows CI is still required.
- Added `TopBarPaintContext` and decoupled the Direct2D top-bar paint routine from `DockMonitorPane`. The renderer now accepts only `TopBarPane` plus a read-only snapshot of monitor geometry and the existing backdrop bitmap/size. Runtime painting and the multi-theme paint regression fixture both use the new boundary; backdrop cache ownership and visible rendering behaviour remain unchanged. This is the first concrete seam for moving top-bar monitor state out of the dock pane. Requires fresh Windows MSVC CI.
- Restored `src/mac_dock.rs` and `src/mac_dock/top_bar_pane.rs` to their exact last successful source versions after the top-bar clock-formatter move caused Windows compiler errors. The rollback commit `32f6c596ec22a3ae14d4f963d0dd841cd7bec151` now passes both Windows `cargo check --locked --all-targets` and the full `cargo test --locked` suite in run [48779772476](https://github.com/sayon-coder/menubar/actions/runs/48779772476). Only this handoff checkpoint was changed after the source restore.
- Reviewed the request to remove the root `LICENSE`. It was not removed: its contents are byte-for-byte identical to the upstream AutumnDeck GPLv3 license, and the retained project code is derived from that upstream codebase. Deleting the notice would not change the inherited licensing obligations. Revisit only after written relicensing permission or replacement of all GPL-derived code with a properly provenance-audited clean-room implementation.

- Reverted the clock-formatter module move after the resulting Windows CI runs failed with missing-method errors for the existing top-bar engine methods. Restored `src/mac_dock.rs` and `src/mac_dock/top_bar_pane.rs` to the last verified source checkpoint; `format_top_bar_clock()` stays in `mac_dock.rs`. The larger top-bar extraction remains intact. Re-run Windows CI before further refactoring.

- Extracted the complete `TopBarPane` state and lifecycle implementation from `src/mac_dock.rs` into `src/mac_dock/top_bar_pane.rs`. The module now owns the top-bar HWND, ShellHook registration, Direct2D surface, acrylic backdrop, geometry, slots, hover/press state, hit testing, mouse-leave tracking and destruction. The shared `MacDockEngine` still owns per-monitor coordination and top-bar rendering/input action dispatch; this is a module boundary, not yet a standalone engine. No rendering or interaction behaviour was intentionally changed. Requires fresh Windows CI.
- Moved the top-bar Direct2D paint routine into the `top_bar_pane.rs` module as an inherent `MacDockEngine` extension. It continues to use the shared Direct2D target, text formats and brush owned by the engine, while keeping the bar's draw routine beside its dedicated pane state. This is source separation only; drawing order, backdrop binding and slot rendering are unchanged. Requires fresh Windows CI.
- Moved the top-bar per-monitor tick/layout and top-bar popover lifecycle/render methods into `top_bar_pane.rs` as a second `MacDockEngine` extension. The dock-only `open_or_toggle_dock_popover` method stays in `mac_dock.rs`. The top-bar tick still consumes the engine's shared media/network/battery snapshots and delegates the same D2D draw path; WndProc/action call sites are unchanged. First CI exposed four calls to the moved renderer from the parent module; its visibility is corrected to `pub(super)` here. Fresh CI required.
- Moved the dedicated top-bar hit-test, cursor, mouse-move/leave, left-button, wheel and right-button handlers plus the Control Center/Wi-Fi popover key/character handlers into `top_bar_pane.rs`. The former bottom-dock handlers remain in `mac_dock.rs`. The top-bar WndProc dispatch method still calls the same handler names; this is a module move, not a behavioural change. The unused screen-coordinate parameters on the top-bar wheel handler were renamed with leading underscores. Requires fresh Windows CI.
- Moved `TopBarPopoverState` and its HWND/surface/backdrop lifecycle, layout, pointer tracking, hover, brightness/volume drag and cleanup methods into `top_bar_pane.rs`. The parent engine still owns the popover's actions and D2D rendering decisions, but its state is now grouped beside the top-bar pane state. Fields and methods are exposed only to the parent module where needed. Requires fresh Windows CI.
- Moved `pane_idx_for_top_hwnd` and `should_hide_top_bar_for_apps` into the dedicated module. The HWND lookup is used only by top-bar handlers; the occlusion policy is unchanged (fullscreen pause, shell exclusions, monitor overlap, desktop-only visibility and title-bar avoidance). Neither helper has a bottom-dock caller. Requires fresh Windows CI.
- Moved top-bar popover close/refresh/deactivation callbacks and top-bar HWND ownership lookup into `top_bar_pane.rs`. `owns_hwnd` in the shared engine still combines top-bar and dock ownership, while dock HWND detection remains in `mac_dock.rs`. Main-window call sites retain the same public method names. Requires fresh Windows CI.
- Moved `is_control_center_popover_open()` into `top_bar_pane.rs`. The main loop still reads the same state through the same method name when enabling media/audio integrations for an open Control Center; no media polling or device state was moved.
- Verified base before this extraction: commit `613c06d4e75d19adcbf6edc24bf10996209e7fca`, Windows run [48766246322](https://github.com/sayon-coder/menubar/actions/runs/48766246322), with all-target compile and the full test suite passing.

- Menu Bar Edition now resolves only the foreground window when refreshing the active-app label. It no longer polls the Recycle Bin, enumerates every visible top-level window, constructs a full `WinEntry` inventory, or retains dock flashing state. A new foreground-only resolver preserves the existing shell/AUMID and ApplicationFrameHost child-resolution rules; the shared title formatter keeps identical menu-bar label formatting. Battery status polling remains because the top bar displays it. Added a regression test for the title formatter. This performance change requires fresh Windows CI.
- Menu Bar Edition no longer creates dormant bottom-dock monitor HWNDs in `reconcile_monitors`. The primary `TopBarPane` now owns ShellHook registration, and the dedicated top-bar WndProc dispatches those messages to the existing active-window/app-title refresh path. Dock mode retains its original ShellHook registration on the dock HWND. `DockMonitorPane::update_dpi` falls back to the top-bar HWND when the dock HWND is absent; top-bar windows are ensured before top-bar geometry and work-area reservations so per-monitor DPI remains correct. This removes one unused HWND per display from the menu-bar-only product without removing active-app detection. Requires fresh Windows CI.
- CI test follow-up: updated the Wi-Fi popover click regression test to call the newly separated `handle_top_bar_lbutton_up` method instead of the now dock-only `handle_lbutton_up`. This preserves the actual popover test coverage and aligns its call with the new WndProc path.
- Split the active top-bar input methods from dock input methods inside `MacDockEngine`. Top-bar/popover hit-testing, cursor selection, mouse move/leave, left-button down/up, mouse wheel and right-button-up now have dedicated `handle_top_bar_*` methods. The former `handle_*` methods retain only bottom-dock fallback logic. The dedicated WndProc now calls only the top-bar methods; dock middle-click, pin-drop and press-cancel paths are no longer dispatched to menu-bar windows.
- Added separate HWND classification for top-bar/popover windows versus bottom-dock windows. `global_wnd_proc` now sends top-bar and popover messages through `handle_top_bar_window_message`; shell-hook and dock-only dispatch remains on the old dock HWND path. The top-bar path deliberately excludes dock-only pin-drop handling from its normal routing, while preserving the prior ignored-drop result if such a message arrives. This is the first WndProc-level separation; the engine message methods are still shared pending the next extraction.
- CI follow-up: restored the popover's local X coordinate after `GetCursorPos`. The screen-point helper now owns hover mapping only; brightness/volume drag calculations still receive the same local X as before. The prior compile failure was limited to the two missing `lx` references in those slider branches.
- Moved Control Center/clock popover pointer-state transitions onto `TopBarPopoverState`: mouse-leave registration, screen-to-popover hover hit-testing, leave/drag reset, press hit-testing and separate brightness/volume drag release. The engine retains the actual brightness/volume changes, rendering and Quick Settings actions, but no longer directly mutates the popover's hover/drag pointer fields in these handlers. This refactor requires Windows CI.
- Moved top-bar pointer-state transitions onto `TopBarPane`: tracking `WM_MOUSELEAVE`, mapping screen cursor coordinates into top-bar slots, clearing hover/press state, setting a pressed item, and snapshotting clicked/pressed items on release. The shared engine now calls these methods instead of mutating the top bar's pointer fields. Rendering calls and action dispatch order are unchanged. This follow-up requires Windows CI.
- Removed the remaining portable shortcut resolver call sites after the persisted bottom-dock pin schema and portable shortcut localization were deleted. Shell launch/icon resolution now consumes the supplied path directly; no portable pin path translation remains.
- Extracted the top menu bar's per-monitor state into a dedicated `TopBarPane` struct nested within the existing shared monitor pane. The state owns its HWND, DIB surface, acrylic backdrop, geometry, item slots, hover/press state and redraw signature. Its window creation, hide, hit-test and cleanup methods now live on `TopBarPane` rather than on the mixed `DockMonitorPane`. Rendering and input behaviour remain unchanged. Next step is to move top-bar input/render lifecycle out of the shared dock engine.
- Latest verified Windows CI before this structural refactor: commit `516431773d2ee691b8aecce9c8c0f34c3dc6949e`, run [48761770965](https://github.com/sayon-coder/menubar/actions/runs/48761770965). This state extraction requires a fresh Windows CI run.

- Removed the legacy `dock_pin_count`/`dock_pin_N_*` config.ini schema, parser state and serializer output. Those keys are now ignored; subsequent settings saves no longer re-emit them.
- Follow-up: removed the remaining four callers of the deleted portable shortcut-path resolver. The native shell launch/icon helpers and dormant dock shortcut/admin paths now consume the path directly; portable pin localization is no longer part of the product.
- Removed portable shortcut-path resolution, `.lnk` copying into `Data\\Shortcuts`, pin path localization during migration/load/save, and the dock-only portable shortcut test. Portable mode itself, its data-directory selection, ordinary settings migration and diagnostics/theme copying remain intact.
- The dormant engine's `AppConfig.mac_dock_pinned` vector remains in memory only (default empty) because bottom-dock renderer/event methods still compile against it. Removing that final field requires the top-bar-only engine extraction stage.
- Removed the three dormant bottom-dock “Sync Pins from Windows Taskbar” context-menu entries and their command handlers. Removed Windows Taskband Favorites parsing, fallback shortcut-folder enumeration and default pin inheritance; fresh AutumnBar profiles now start with an empty legacy dock pin list. Existing manually saved dock-pin INI values remain parseable and portable path localization remains available until the dock schema and handlers are removed together.
- The first Taskband cleanup commit left one menu label and two switch arms behind after deleting the reader; this follow-up removes every remaining occurrence. The previous compile failure was three E0425 missing-symbol errors, not a failure in top-bar code.
- Removed the Taskband-specific COM/PIDL/Shell imports used only by that discovery code. This does not affect top-bar Quick Settings or Explorer preference monitoring already removed.
- Removed the Explorer registry preference watcher and `WM_APP_EXPLORER_PREF_CHANGED` route. Removed `dock_sync_win_pins` from `AppConfig`, defaulting and serialization; its legacy INI key is accepted only as a migration marker and forces the next config save to drop it. Removed automatic Windows Taskband pin import/overwrite at config load and from the main runtime watcher. The dormant bottom-dock manual pin list and portable shortcut localization remain untouched in this slice.
- Removed the 14 remaining assignments to the retired sync toggle from the dormant dock menus. Legacy saved dock pin entries are still loaded/saved because the bottom-dock renderer is not yet extracted.
- Latest verified CI before this slice: commit `511d328f1dbe81c072a1d7bda913c4db9622299f`, run [48745280106](https://github.com/sayon-coder/menubar/actions/runs/48745280106). This pin-sync cleanup requires a fresh Windows CI run.

- Removed the obsolete per-instance native taskbar mode controller from `src/main.rs`, including hide/peek scheduling and taskbar re-hide hooks. The native taskbar mode config was already removed; taskbar stays visible.
- Corrected the WinEvent hook initializer to four hooks after removing the old taskbar-only hook. Corrected two legacy-config tests to match actual key-line prefixes so `mode=` no longer falsely matches `pill_mode=`.
- Trimmed `src/taskbar_hide.rs`: removed legacy secondary-taskbar management, visibility geometry caches, hide/settle, edge-peek, topmost-peek, show/hide event re-hide and unused cache APIs. Preserved monitor enumeration, taskbar visibility checks, work-area snapshot/restore/reservation/refit, uncloak and emergency restoration. The small `TaskbarHider` instance remains only as a Drop recovery guard; it does not hide the taskbar.
- The helper trim passes Windows CI: commit `4cb7437ddb40d96a2d1f397af7ddce044590c184`, run [48744979547](https://github.com/sayon-coder/menubar/actions/runs/48744979547). Removed four remaining import-only Win32 symbols used exclusively by the retired hide/peek controller.

- Removed `TaskbarMode` and the persisted native taskbar mode field. Legacy `mode=...` and `mac_dock_hide=...` keys are ignored; neither setting is serialized.
- Removed native taskbar mode scheduling, edge-peek handling, hide-settle timers and the stray-taskbar re-hide watchdog from `src/main.rs`. WinEvents now only schedule dock refreshes.
- `evaluate_mode_and_apply()` now handles only menu-bar synchronization and monitor work-area reserves; it contains no native-taskbar hide branch. The per-instance hider remains for shutdown recovery compatibility.
- The status snapshot is fixed to visible/non-peek. Work-area reservation, resume refresh, tray-overflow recovery and emergency taskbar restoration remain.
- Latest verified CI before this slice: commit `0dea726eb12dbe88e0090adeeac09abb1edd5f25`, run [48724335457](https://github.com/sayon-coder/menubar/actions/runs/48724335457). This controller cleanup requires its own Windows CI run.
- The first CI attempt for controller removal exposed an array-length mismatch in `AppState.hooks`: the struct contains four hooks after removing the taskbar-only hook, but its initializer still requested five. The initializer is corrected in this commit; rerun Windows CI before proceeding.
- The corrected initializer passed `cargo check --locked --all-targets`. Its first full test run had 94 passes and two false-negative assertions because they searched for `mode=` anywhere in serialized keys, also matching `pill_mode=`. Both assertions now verify actual key-line prefixes rather than arbitrary substrings; rerun the complete test suite.

- Removed `MacDockHideMode` and the `mac_dock_hide` setting entirely. Bottom-dock auto-hide, hover-reveal and stealth-hide no longer affect the menu-bar engine. The top bar no longer inherits visibility from the bottom dock; active-window avoidance remains. Legacy `mac_dock_hide` keys are ignored and legacy `mode=...` values are coerced to `always`.
- `AppConfig::apply_menu_bar_edition()` enables the menu-bar-only engine. The native-taskbar mode controller has since been removed from `src/main.rs`; the remaining per-instance hider is retained only for emergency restoration and work-area compatibility.
- The dormant bottom-dock pane path uses fixed always-visible semantics, with fullscreen-game pause preserved. The actual bottom-dock extraction is not complete.
- Latest verified CI before this slice: commit `4f181bbf51c822866ecbd0f4c33c52d851f76295`, run [48720424579](https://github.com/sayon-coder/menubar/actions/runs/48720424579). This change requires its own Windows CI run.

- Removed the obsolete bottom-dock running-app indicator-dot toggle, its config default/reset/INI persistence and its single rendering path. Legacy `mac_dock_dots` values are ignored. The top menu bar's status glyphs and Quick Settings are unaffected.
- Removed five empty no-op `if` blocks left behind in `src/main.rs` by earlier feature removal. Four were empty `mac_dock_enabled` branches; the fifth was an empty `was_hidden` branch. This changes no runtime behaviour and removes misleading dead control-flow scaffolding.
- Audited the three remaining `assets/icons/*.png` files. They were only referenced by hard-coded Gemini, Wispr Flow and Windows Settings dock-icon overrides; those overrides and their PNG decoder helpers are now removed from `src/bar_render_support.rs`. Native Windows Shell icon extraction remains, including the Settings executable fallback. The three PNG files are removed from the repository, eliminating embedded copies from the binary.
- Removed selectable legacy bottom-dock hover/click animation modes from `AppConfig`, their enum types and alternative rendering branches. The existing ClassicWave magnification and SpringBounce click feedback remain as fixed defaults. Legacy INI keys are no longer serialized; explicit legacy `off` values migrate to the supported magnification/bounce toggles so a previous disabled setting does not unexpectedly become animated. The remaining ambient bar animation preset is preserved.
- The preceding per-monitor dock-edge cleanup is in commit `48b8671410e7c83a1f7522daee60fbaa205aa596`; its Windows compile check passed and unit tests were still running when this continuation began.

- Removed the per-monitor secondary dock-edge override from `AppConfig`, its INI parser/serializer and its UI-independent engine path. Legacy `secondary_dock_edge` keys are ignored; every monitor now uses the shared configured edge. Secondary monitor panes borrow the shared config rather than cloning the full `AppConfig`. The corresponding regression test now verifies shared-edge behaviour and borrowing.
- Current CI before this slice: commit `12b3a0d2fa1469d6dab1c9c9d040d5ad2a846c11`, run [48652061482](https://github.com/sayon-coder/menubar/actions/runs/48652061482), with both all-target compile check and full test suite passing. This new slice requires its own CI run.

- Removed the remaining bottom-dock per-app custom file-icon override UI, INI-independent render path, async decode field/helper and native file picker. The existing Windows shell/PE icon extraction remains, as do the menu bar's native status glyphs and Quick Settings colour customization; this only removes user-selected image-file overrides for bottom-dock app icons.
- The prior Windows CI failure on commit `17ebd6d5a912c789329a5f907d1f44fc6527fcc4` was caused by these stale custom-icon call sites (`get_dock_custom_icon`, `set_dock_custom_icon`, `clear_dock_custom_icon`). Fresh CI is required before this slice is considered verified.

- Removed the unused DirectWrite system/embedded font discovery and categorization subsystem from `src/theme.rs`. It belonged to the removed Studio font picker and had no remaining callers. The active wallpaper palette sampling and menu-bar palette resolver are preserved.
- Removed unused per-app bottom-dock custom icon override state, INI parsing and serialization from `AppConfig`. Legacy `dock_custom_icon_*` keys are now ignored rather than retained and re-emitted. This does not affect Windows tray icons or the menu bar's own glyphs.
- Last verified Windows CI before the thumbnail/config/font cleanup: commit `673a91e70a35640279155f2a80f34f194f679848`, run `48649007341`; `cargo check --locked --all-targets` passed and `cargo test --locked` passed **98 tests, 0 failed**. The thumbnail-removal commit exposed stale timer/hover call sites in its first Windows CI run. This commit removes those references and restores the ambient-animation timer input; fresh CI required.

## Remaining work — recommended order

1. **Finish the top-bar/monitor boundary.** `TopBarPane` now lives in `MacDockEngine.top_bar_panes`, separate from `DockMonitorPane`. It owns its HWND, monitor geometry, primary-display identity, DPI, item slots, hover/press state and top-bar input lifecycle. The remaining shared dependency is `MonitorBackdropCache`, which is still stored on each `DockMonitorPane` and paired by index for top-bar painting and popover fallback. Move that cache into a neutral per-monitor context so top-bar rendering no longer needs a dock pane. Preserve monitor-reconciliation ordering, cache invalidation, display changes, sleep/resume, DPI and work-area reservations.
2. **Finish the top-bar-only engine extraction.** The top-bar paint, tick/layout, popover lifecycle/rendering, dedicated mouse/key handlers, HWND lookup and occlusion policy are in `src/mac_dock/top_bar_pane.rs`. The shared `MacDockEngine` still coordinates monitor reconciliation and dispatches system/media actions; bottom-dock HWND detection, slot construction, drag/drop, pin handling, context menus and dock animation remain in `src/mac_dock.rs`. Remove those dormant bottom-dock paths only after all top-bar call sites are independent.
3. **Trim `src/dock_themes.rs`.** Retain menu-bar palette, acrylic tint, top-bar geometry/rendering and popover layout/drawing. Remove bottom-dock-only art, shelf/card renderers and animation after references are severed.
4. **Finish configuration trimming.** The old portable pin import/export, thumbnail preview, per-monitor dock-edge override, bottom-dock custom-icon override, running-indicator toggle, selectable hover/click animation modes, auto-hide modes, Explorer pin sync and Taskband discovery have been removed. The in-memory legacy dock-pin vector remains only because dormant dock handlers still compile against it. Keep top-bar theme, position, height, opacity, item visibility, clock format, Quick Settings sections, multi-monitor and startup preferences.
5. **Reduce `AppConfig` and simplify runtime support.** Remove the remaining dock-only in-memory state after engine extraction. Keep work-area reservation, emergency taskbar restoration, watchdog and clean shutdown. The native taskbar hide/peek controller has been removed; the small `TaskbarHider` recovery/work-area helper remains.
6. **Rebrand and build.** Cargo/bin, build script, resource files, mutex/window class and main icon still use AutumnDeck / AutumnWatchdog names. Rebrand product metadata to AutumnBar after the engine architecture is stable; preserve the existing data directory for upgrade compatibility. Keep current resource files until replacement branding assets are ready.
7. **Final verification.** Every Rust change must pass Windows MSVC CI (`cargo check --locked --all-targets` and the full `cargo test --locked` suite). Then perform interactive Windows smoke tests for top-bar rendering, native taskbar remaining visible, every popover/Quick Settings path, settings live-apply, multiple monitors/DPI, sleep/resume, Start-with-Windows and clean recovery.

### Licensing constraint

The root `LICENSE` remains the upstream GPLv3 license because the retained code is derived from that project. Deleting the file would not change the obligations attached to the code and would remove required license information. A different license requires written relicensing permission or replacement of all GPL-derived code with an independently implemented, provenance-audited clean-room version.


## Build and local verification

The CI workflow is `.github/workflows/autumnbar-ci.yml` and uses `stable-x86_64-pc-windows-msvc`.

On the user's Windows machine, if Cargo is not on PATH:
```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
```

Verification:
```powershell
cargo +stable-x86_64-pc-windows-msvc check --locked --all-targets
cargo +stable-x86_64-pc-windows-msvc test --locked
.\build.ps1
```

Current `build.ps1` still emits `AutumnDeck.exe` and `AutumnWatchdog.exe`; the branding/build cleanup is not finished. It builds release binaries offline and copies them to the repository root. Build script/resource assumptions must be checked when rebranding.

## Current branch/session instructions

- Always re-fetch the `main` branch head before making a GitHub tree/commit update, and use that exact SHA as `parent_sha` plus `expected_sha`.
- Keep this file updated in the same commit as meaningful implementation changes.
- Continue from this handoff; do not re-ask the user for the project goal or repeat already completed cleanup.
- Do not claim runtime verification from CI alone. The final Windows desktop smoke test must be performed on the user's machine after the release build is ready.
