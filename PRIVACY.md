# Privacy Policy — AutumnBar

**Effective date:** December 11, 2026  
**Project:** AutumnBar (Windows menu-bar edition)  
**Repository:** https://github.com/sayon-coder/menubar

## 1. Data collection and network activity

AutumnBar does not include telemetry, analytics, advertising trackers, or an application-managed HTTP client. The current menu-bar runtime does not automatically send configuration, diagnostic information, window information, audio levels, or device identifiers to the maintainer or to third parties.

Some settings and support actions may open a web page in the user's default browser after the user explicitly selects the related link. Once the browser opens the external site, that site handles the connection under its own privacy policy. The application does not silently contact those sites in the background.

## 2. Local Windows capabilities

AutumnBar uses Windows APIs locally to draw and manage the top menu bar, read the current foreground-window and system-tray state needed for display, and provide the enabled Quick Settings controls for supported system features such as Wi-Fi, Bluetooth, audio and battery status. These operations are performed through the local Windows session; they are not application telemetry.

Start with Windows is optional. When enabled, the application writes its launch command to the current user's Windows Run registry key. Turning the option off removes that application startup entry.

## 3. Local storage

Configuration and preferences are stored locally in `%APPDATA%\AutumnDeck\config.ini`. Portable mode stores configuration in the `Data` directory beside the application. The `AutumnDeck` directory name is retained for compatibility with existing settings.

User-requested support-bundle exports are written to the local Diagnostics folder. A support bundle can contain application diagnostics, selected configuration values and system details. It is not uploaded by AutumnBar; the user decides whether to share the exported file.

## 4. Audio, media and personal content

Media controls interact with Windows' system media sessions. Any audio-level information used by an enabled visualizer is processed locally for display and is not transmitted by the application. AutumnBar does not provide the removed live-wallpaper, weather-widget, desktop-widget, or cloud-update features.

## 5. Contact

For questions or to report a privacy issue, use the GitHub repository's issue tracker: https://github.com/sayon-coder/menubar/issues
