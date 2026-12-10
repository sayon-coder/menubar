# AutumnBar — Engineering Handoff

Last updated: 2026-12-10

## Product target

**AutumnBar** is a focused Windows application that displays the existing macOS-style top menu bar. The native Windows taskbar stays visible and is not hidden or restyled by the menu-bar edition.

Work is isolated on `autumnbar/extraction-continuation`. The original `main` branch has not been modified.

## Current status

| Area | State |
|---|---|
| Menu-bar-only runtime | Implemented |
| Native Menu Bar Settings window | Implemented and wired |
| Tray menu | Reduced to Settings, Start with Windows, Quit |
| Empty-space menu | Pruned of dock-only and widget actions |
| Legacy Studio settings controller | Removed |
| Wallpaper and smart-rules runtime | Removed |
| Background updater | Removed |
| Onboarding flow | Removed |
| Legacy assets and screenshots | Removed |
| Packaging scripts / installer | Reworked for AutumnBar |
| Build and tests | Windows MSVC CI passed on commit `fc0bdb5`; latest packaging-script syntax validation and `cargo check` passed on `8c75591`; latest full test run is being checked |
| On-device runtime smoke test | Still required |

## Runtime and settings

The existing top-bar renderer and menu/popover implementation are retained. `menu_bar_only` prevents the dock surface from becoming part of the product. The normal taskbar remains visible; the runtime reserves the top-bar work-area strip.

The new native settings window is in `src/menu_bar_ui.rs`. It contains five groups:

- **Appearance:** style, theme, position, height, opacity and colour controls.
- **Menu Bar Items:** app menu, Control Center, hidden tray, sound, Wi-Fi, battery, search and clock.
- **Behaviour:** desktop-only/fullscreen visibility rules, secondary monitors and clock format.
- **Quick Settings Sections:** visibility toggles for the supported sections.
- **System:** Start with Windows, start minimized, config folder, reset and quit.

The tray menu contains only Start with Windows, Menu Bar Settings and Quit. Normal startup no longer opens onboarding.

## Removed components

The following were disconnected from `src/main.rs` and deleted:

- `src/settings_ui.rs` — the old ~1.89 MB Studio settings controller.
- `src/updater.rs` — the background update engine.
- `src/video_wallpaper.rs`, `src/smart_rules.rs`, and the eight `src/live_wallpaper_*.rs` modules.
- Wallpaper/smart-rule runtime messages, timers, hooks, status diagnostics and audio-reactive wallpaper paths.
- `package_msix.py` — machine-specific legacy MSIX packager.
- `README.md` — removed at the user's request.
- Live-scene assets, screenshots, starter video and starter-video builder.

The old wallpaper tint control was also removed from the Menu Bar Settings window.

## Deliberately retained compatibility and shared code

Some large files remain because they still contain code used by the bar or preserve existing user configuration:

- `src/mac_dock.rs`: the filename is historical; it still contains the top-bar renderer, popovers, tray UI and shared menu handling. The module cannot be deleted as a whole.
- `src/desktop_widgets.rs`, `src/widgets_extra.rs`, `src/widgets_phase2.rs`, `src/system_media.rs`: shared system snapshots and actions currently support Control Center, media, audio visualization and related popovers. In Menu Bar Edition, all persisted custom desktop skins are forced off. The desktop-widget renderer skips Direct2D, DirectWrite, WIC and DirectComposition initialisation when no desktop widget/skin is enabled; it remains as the shared media/system snapshot provider. Separating that provider into a smaller dedicated module is a later refactor.
- `src/horology_widgets.rs`: retained because `src/widgets_extra.rs` still has two compiled renderer call sites into it. It is not safe to delete until those legacy drawing branches are removed or feature-gated.
- `src/taskbar_styler.rs`, `src/taskbar_hide.rs`, `src/watchdog.rs`: retained for safe Explorer/taskbar cleanup and emergency work-area recovery. The watchdog's staged portable-update subsystem was removed.
- `src/soundscapes.rs`: reduced to the `SoundscapeTrack` enum and serialization helpers only, so older `config.ini` values can still be read. Playback and audio engine code are gone.
- Legacy wallpaper, Studio, update and widget fields remain in `src/config.rs` where needed for config-file compatibility or shared configuration serialization. They should only be removed after a dedicated migration/compatibility audit.

The desktop-widget-only embedded fonts (nine font files) and three legacy launcher PNGs have been removed from `assets/`; their compile-time payload references are now empty. The existing optional external `@Resources/Fonts` loading path is retained, and the renderer falls back to system fonts. The menu bar itself does not depend on those removed files.

The unused direct `windows-collections` / `windows-future` declarations and `ApplicationModel` / `Services_Store` features were removed from `Cargo.toml`; the Windows crate may still bring some Windows support crates in transitively. The Store updater itself has already been removed.

Other old theme/suite/Rainmeter/horology modules have not yet been proven entirely unused. Do not delete them solely by filename; trace their callers and assets first.

## Build and packaging

- `build.ps1` locates MSVC using `vswhere`, with Visual Studio 2022 fallbacks. It fails with a clear error if the XAML tap DLL needs rebuilding but the MSVC C++ tools are unavailable.
- `package.ps1` creates an AutumnBar portable ZIP and optionally invokes Inno Setup.
- `installer/AutumnDeck.iss` is now an AutumnBar per-user installer. The legacy executable filenames (`AutumnDeck.exe`, `AutumnWatchdog.exe`) remain for compatibility with existing paths and recovery helpers.
- `PRIVACY.md` describes the menu-bar edition and its local Windows integrations.
- `.github/workflows/windows-ci.yml` validates PowerShell syntax, then runs `cargo check --all-targets` and `cargo test --all-targets` on Windows MSVC.

## Verification record

The first extraction CI run exposed compile errors; they were fixed. A later run passed `cargo check --all-targets`. The first post-extraction test run had six dock-only failures plus one contradictory boot-settle assertion. The six tests were removed because their dock expectations no longer describe this menu-bar-only build, and the contradictory assertion was removed. Commit `fc0bdb5` then passed Windows MSVC `cargo check --all-targets` and `cargo test --all-targets`.

The menu-bar edition now also has a regression test proving that legacy persisted custom desktop skins are disabled. The latest branch-head workflow is expanded to validate PowerShell syntax, build release artifacts with MSVC, create the portable ZIP, run `cargo check --all-targets` and run `cargo test --all-targets`; verify that full run before signing off.

## Remaining work

1. Confirm full CI success at the latest branch head, including the new PowerShell parser step.
2. Perform a manual smoke test on Windows: top bar and native taskbar visibility, menus/popovers, Control Center, Wi-Fi/Bluetooth, battery, media, clock/date, settings live-apply, startup toggle, quit, sleep/resume and Explorer restart recovery.
3. Continue a dependency-driven audit of remaining legacy theme/suite/Rainmeter/horology code and assets. Remove only code with no active menu-bar or compatibility callers.
4. Review `src/config.rs` for obsolete persisted fields and reduce it only with a deliberate backward-compatible migration.
5. Consider the historical `AutumnDeck.exe` binary name for a later coordinated rename. Do not rename only one of the build, watchdog, installer or recovery paths.

Keep each cleanup slice buildable and testable. Do not merge this branch into `main` until CI and the manual runtime smoke test are complete.
