# AutumnBar — Handoff / Continuation Plan

Last updated: 2026-12-10
Status: **Steps 1–3 complete; Step 4 partially complete.** The legacy Studio settings controller and updater have been removed from `main.rs` and their source modules deleted. CI run `48593426317` caught three missed references (`settings_vis` and two old `sync_status_only` calls); these have been fixed in the current commit. Recheck Windows MSVC CI before continuing. The historical executed baseline was 214 passed / 8 failed before Studio removal.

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
| 4 | Delete products + wire-out | 🟡 Studio and updater modules removed; wallpaper, smart-rules and widget dependency removal pending |
| 5 | Repo / asset cleanup | 🟡 Partial — README, showcase assets, duplicate icon/build utilities and legacy installer scripts removed |
| 6 | Verify | 🟡 Pre-edit `cargo check` green; test baseline 214 pass / 8 fail; post-edit verification pending |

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

The underlying dock engine and its broader dock-related helpers remain in the source tree pending Step 4 dependency removal. The system tray has also been narrowed to Menu Bar Settings, Start with Windows and Quit. The legacy Ctrl+Alt+T taskbar-toggle registration and `--toggle` / `--hide` IPC routes have been removed; `--show` / `--restore` recovery support remains. The new Menu Bar settings panel no longer exposes desktop-wallpaper tint, and `apply_menu_bar_edition()` explicitly disables that wallpaper-dependent option. No runtime or test claim is made from these source-only edits: run `cargo +stable-msvc check` and `cargo +stable-msvc test` on Windows before treating them as verified.

### Step 4 — Studio and updater removal complete; wallpaper/widgets remain

Studio and updater are now unwired from the `main.rs` startup, event loop, timers, tray and shutdown paths. The counts below are the pre-refactor audit baseline; they are included to explain why the remaining wallpaper/widget products need staged removal:

- `state.wallpaper`: 61 references across 13 functions; wallpaper config/types are also referenced 141 times in `src/config.rs`.
- `state.settings`: 71 references across 13 functions before this refactor; all 59 field references plus the Studio controller import, constructor, window-proc branch and dispatcher have now been removed from `main.rs`. `src/settings_ui.rs` is deleted.
- `state.widgets`: 111 references across 13 functions.
- `state.updater`: 7 state-field references plus 10 `updater::` references before this refactor; all runtime references have now been removed. `src/updater.rs` is deleted.
- `smart_rules::`: 15 references; smart-rule config/types also appear 54 times in `src/config.rs`.
- `state.soundscape`: 4 references.

`AutumnWatchdog.exe` is not dead weight: `main.rs` launches it as a crash/recovery and taskbar-restore helper. Keep it until that recovery path is deliberately redesigned.

The starter wallpaper MP4 and live-scene assets remain referenced by the wallpaper implementation. The legacy `package.ps1`, `package_msix.py` and `installer/AutumnDeck.iss` files have since been deleted; `build.ps1` + `build.rs` remain as the source-build path. Remove the wallpaper assets only after the wallpaper modules and their references are unwired. The large modules must be refactored in dependency-safe slices; do not delete them based only on their size.

### Step 4 — Delete products and wire them out

Files still to delete:

```
src/video_wallpaper.rs      (229 KB)
src/live_wallpaper_shaders.rs
src/live_wallpaper_shaders_ext.rs
src/live_wallpaper_shaders_ext2.rs
src/live_wallpaper_bakers_hd.rs
src/live_wallpaper_atlases.rs
src/live_wallpaper_stellarium.rs
src/live_wallpaper_geo_earth.rs
src/smart_rules.rs
```

> The repository currently contains seven `live_wallpaper_*` modules plus `video_wallpaper.rs` (eight wallpaper-related modules total). Trace each module's dependants before deleting.

Remove from `src/main.rs` (current reference counts):

- `state.settings` — 66 refs; `SettingsCommand`, `handle_settings_command`, `sync_studio_live`
- `state.wallpaper` — 61 refs; wallpaper pause/timers/WM_APP_WP_STATE_CHANGED
- `updater::` — 10 refs; tray + `WM_APP_UPDATE_STATE`, `register_store_app_restart`
- `smart_rules::` — 15 refs
- `video_wallpaper::` — 4 refs
- onboarding — 29 refs (now redirected to `menu_bar_ui`, so mostly deletable)
- `WM_APP_PALETTE_UPDATED` handlers

Tray menu cleanup (`main.rs` ~4156 `show_tray_menu`, ~4362–4390 handler):
keep Open settings / Start with Windows / Quit; drop video-wallpaper, game-mode,
onboarding, export-logs entries or retarget them.

Keep compiling but inert (referenced by `config.rs` / `desktop_widgets.rs`):
`desktop_widgets.rs`, `soundscapes.rs`, `suites.rs`, `rainmeter_*`, `widgets_*`,
`horology_*`. Set all desktop-widget defaults to off. Full removal is a later refactor.

### Step 5 — Repo cleanup

Completed in the current pass:
- Delete `README.md` as explicitly requested.
- Delete `assets/screenshots/` (12 showcase/demo assets).
- Delete duplicate taskbar icon outputs and their generation utilities.
- Delete the legacy `package.ps1`, `package_msix.py` and `installer/AutumnDeck.iss` scripts; these describe the old multi-product AutumnDeck setup/MSIX distribution and package the wallpaper media. The source build path remains `build.ps1` + `build.rs`.
- Remove the obsolete `generate_screenshots.py` ignore entry.

Still pending:
- Remove `assets/live_scenes/` and `assets/Autumn_Sanctuary_Starter.mp4 together with the wallpaper modules after all dependants are unwired.
- Review icon/font assets after desktop-widget and legacy Studio modules are removed.
- Keep `PRIVACY.md` for now; it needs a factual AutumnBar rewrite after the remaining weather/network-facing widget features are removed or documented.


### Step 6 — Verify

1. Previous Windows MSVC CI run `48591052582` passed `cargo check --locked --all-targets` and compiled all test binaries with `cargo test --locked --no-run` before Studio removal.
2. CI must be rerun for this commit. The full `cargo test` suite has not been executed after the refactor; see §7.
3. Runtime: bar at top, taskbar at bottom, popovers / clock / menus working,
   settings applying live, tray quit, startup toggle.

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

1. Run fresh Windows MSVC CI for this commit and record its actual result; then run the full test suite when ready to reconcile the six known dock-layout failures.
2. Step 4 remaining work: remove wallpaper and smart-rules functionality in dependency-safe slices, followed by desktop widgets/Rainmeter/theme assets. Refactor `main.rs` state, messages, timers, diagnostics and shutdown references before deleting modules; run `cargo check` after each slice.
3. Finish Step 5 (wallpaper-only assets, packaging/build tooling and `.gitignore`) after confirming which artifacts are needed for the standalone distribution.
4. Step 6: full tests and a manual smoke run on Windows — bar at top, native taskbar at bottom, menus/popovers/clock, settings live-apply, tray quit and Start-with-Windows.

Keep the app compiling after every slice.

## 8. Repository snapshot after cleanup (2026-12-10)

- Tracked files: 76.
- Tracked content size: approximately 12.23 MiB (GitHub tree blob-size sum; not a checkout size or release binary size).
- Compared with the original baseline tree, 17 tracked files totalling 9,401,268 bytes (~8.97 MiB) have been removed: README/showcase media, duplicate taskbar icon outputs and obsolete asset-generation utilities.
- Largest remaining tracked source files: `src/settings_ui.rs` (1.89 MB), `src/mac_dock.rs` (1.10 MB), `src/desktop_widgets.rs` (833 KB), `src/dock_themes.rs` (701 KB), `src/config.rs` (560 KB) and `src/taskbar_styler.rs` (448 KB).
- `README.md` and `assets/screenshots/` are intentionally absent. Do not recreate a README unless explicitly requested.
- `assets/live_scenes/` and `assets/Autumn_Sanctuary_Starter.mp4` remain only because the wallpaper implementation/packaging still references that product path. Remove them with the wallpaper feature and packaging edits, not separately.
- The context-menu, tray-menu, legacy installer and taskbar-hotkey changes passed Windows MSVC CI run `48591052582` (`cargo check --locked --all-targets` and `cargo test --locked --no-run`). The Studio/updater refactor in this commit requires a fresh CI run; runtime smoke testing remains outstanding.

## 9. Build verification automation

Added `.github/workflows/autumnbar-ci.yml` to compile on `windows-latest` with the stable MSVC Rust toolchain for pushes to `main`, pull requests, and manual dispatch. It runs `cargo check --locked --all-targets` and `cargo test --locked --no-run`. The workflow deliberately compiles test binaries without executing the known 214-pass / 8-fail legacy test baseline; once those tests are reconciled, add a full `cargo test --locked` gate.
