# AutumnBar — Handoff / Continuation Plan

Last updated: 2026-12-10
Status: **Steps 1–3 complete; Step 4 partially complete (tray menu pruned; legacy modules remain wired); Step 5 not started. Windows `cargo check --all-targets` passed on the branch; the updated test run is in progress.**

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
| 3 | Bar menu cleanup | ✅ Done — the empty-bar context menu is now menu-bar-only |
| 4 | Delete products + wire-out | 🟡 Partial — tray menu is now Menu Bar Settings + Quit; legacy modules still have live references |
| 5 | Repo / asset cleanup | ❌ Not started |
| 6 | Verify | 🟡 Windows MSVC `cargo check --all-targets` passed; `cargo test --all-targets` is being checked by CI |

The original main-branch snapshot was the baseline; the Step 3 cleanup is committed on the working branch named above.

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

### Step 3 — completed ✅

- Bar menu label is `Bar`: `dock_themes.rs` `(CleanTopBarItem::MenuStudio, "Bar", 44.0)`.
- Clicking it routes to `MacDockAction::OpenSettingsDock`.
- The empty-bar context menu is pruned to the remaining menu-bar controls (see §4).
- `Menu Bar Position & Style` exposes Auto, Full-Width, Floating and Split Glass Islands; the
  Split Islands item writes `CleanTopBarStyle::SplitIslands` just like the settings window.

---

## 4. Remaining work

### Step 3 — completed ✅

`src/mac_dock.rs` — `show_empty_dock_menu` is now menu-bar-only. It retains only:

- Task Manager, Show Desktop, File Explorer
- `Menu Bar Position & Style` submenu
- `Top Bar: Desktop Only (Hide in Apps)`
- `Menu Bar Settings...`

Removed from this menu: dock icon sizing, Dock Position, Auto-Hide Behavior, widget customization/reset,
dock spacers, Windows taskbar pin syncing, and Windows Taskbar Settings. The matching unreachable
command arms and command IDs used only by this menu were also removed. Shared dock helpers and
other context menus were left intact.

### Step 4 — Delete products and wire them out

Files to delete:

```
src/settings_ui.rs          (1.89 MB)
src/video_wallpaper.rs      (229 KB)
src/live_wallpaper_shaders.rs
src/live_wallpaper_shaders_ext.rs
src/live_wallpaper_shaders_ext2.rs
src/live_wallpaper_bakers_hd.rs
src/live_wallpaper_atlases.rs
src/live_wallpaper_stellarium.rs
src/live_wallpaper_geo_earth.rs
src/updater.rs
src/smart_rules.rs
```

> The plan says "live_wallpaper_* (5)" but there are **eight** such modules in the tree.
> Check each one's dependants before deleting.

Remove from `src/main.rs` (current reference counts):

- `state.settings` — 66 refs; `SettingsCommand`, `handle_settings_command`, `sync_studio_live`
- `state.wallpaper` — 61 refs; wallpaper pause/timers/WM_APP_WP_STATE_CHANGED
- `updater::` — 10 refs; tray + `WM_APP_UPDATE_STATE`, `register_store_app_restart`
- `smart_rules::` — 15 refs
- `video_wallpaper::` — 4 refs
- onboarding — 29 refs (now redirected to `menu_bar_ui`, so mostly deletable)
- `WM_APP_PALETTE_UPDATED` handlers

Tray menu cleanup — partial ✅

`src/main.rs` `show_tray_menu` now exposes only `Menu Bar Settings...` and
`Quit AutumnBar`. The old taskbar mode, pill style, widget, wallpaper, game-mode,
onboarding and diagnostics actions were removed from this tray surface, along with
their tray-only command IDs and helper. Start-with-Windows remains in
`src/menu_bar_ui.rs` settings; it is not a tray-menu item.

This does **not** complete the product wire-out below: `SettingsController`,
wallpaper, updater, smart-rules and desktop-widget services still have references
in `main.rs` and supporting modules. Do not delete their source files until those
call sites, timers, messages, shutdown paths and tests have been removed or replaced.

Keep compiling but inert (referenced by `config.rs` / `desktop_widgets.rs`):
`desktop_widgets.rs`, `soundscapes.rs`, `suites.rs`, `rainmeter_*`, `widgets_*`,
`horology_*`. Set all desktop-widget defaults to off. Full removal is a later refactor.

### Step 5 — Repo cleanup

- Delete `assets/live_scenes/`, `assets/screenshots/` (8.8 MB), `Autumn_Sanctuary_Starter.mp4`,
  `build_starter_video.cpp` if present.
- Trim packaging references (`package.ps1`, `package_msix.py`, `build.ps1`, `installer/`).
- Rewrite `README.md` for AutumnBar.
- `.gitignore`: drop wallpaper/live-scene leftovers, keep `/target/`, `*.exe`, etc.

### Step 6 — Verify

1. `cargo check` — currently green (2 dead-code warnings).
2. `cargo test` — **builds and runs**; 214 pass / 8 fail. See §7.
3. Runtime: bar at top, taskbar at bottom, popovers / clock / menus working,
   settings applying live, tray quit, startup toggle.

---

## 5. User build / runtime requirement

The end user should **not** install Rust, Cargo, Visual Studio Build Tools, the Windows SDK,
Inno Setup or .NET just to run AutumnBar. The intended delivery is one standalone
`AutumnDeck.exe`; Windows CI builds it using the MSVC Rust toolchain and uploads it as
the `AutumnBar-Windows-x64` workflow artifact. The release workflow sets
`-C target-feature=+crt-static` to statically link the supported MSVC C runtime.

The main executable can also act as its own recovery watchdog when no sibling
`AutumnWatchdog.exe` exists: it relaunches itself using the `--watchdog` argument.
The menu-bar-only build does not require the old `AutumnXamlTap.dll` taskbar-style injection
component for its intended no-taskbar-modification path. Only `AutumnDeck.exe` should be
placed in the user's Startup folder after a successful runtime smoke test.

## 6. Toolchain notes (this machine)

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

## 8. Test updates

The eight baseline failures listed in the original handoff were tied to retired dock geometry
and the legacy Studio UI. Those eight obsolete tests have been removed from
`src/mac_dock.rs` and `src/settings_ui.rs`; no production feature code was removed as part
of that test cleanup.

A Windows MSVC GitHub Actions workflow now runs:

1. `cargo check --all-targets`
2. `cargo test --all-targets`

The first run of `cargo check --all-targets` passed. The latest PR-head test run completed with **213 passed and 1 failed**:
`settings_ui::tests::phase3_wallpaper_studio_toggles_static_image_and_thumb_cache` failed at
`src/settings_ui.rs:34946` because the decoded BMP thumbnail was not uploaded into
`D2D WallpaperThumbCache`. This is a remaining test failure; investigate it before Step 6
can be marked complete.

Manual runtime verification remains required: top bar position, unmodified Windows taskbar,
Control Center actions, clock/calendar, settings live-apply, tray Quit and startup toggle.

---

## 7. Suggested working order

1. Step 3 is complete; retain the menu-only context menu and verify the four style options.
2. Continue Step 4 in dependency-aware slices: remove wallpaper call sites and timers first,
   then updater, smart rules and legacy `SettingsController`/Studio wiring. Keep the native
   `MenuBarUi`, Control Center, clock/calendar, tray and media services working.
3. Step 5 assets / packaging / README only after no remaining module references depend on them.
4. Step 6 confirm the Windows MSVC check + test workflow and perform a manual desktop smoke run.

Keep the app compiling after every slice.
