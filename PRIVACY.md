# AutumnBar Privacy Notice

**Effective date:** December 10, 2026  
**Project:** AutumnBar  
**Repository:** https://github.com/sayon-coder/menubar

## Data collection

AutumnBar does not include analytics, advertising, telemetry upload, or an automatic update checker. It does not send configuration, window titles, device identifiers, or usage history to the project maintainer.

## Local Windows integration

The menu bar uses Windows APIs locally to display system information and interact with Windows features selected by the user. Depending on enabled menu-bar items, this can include the clock, battery state, Wi-Fi/connectivity state, notification-area icons, media session controls, and Windows Quick Settings.

The application monitors display/work-area and foreground-window state so it can position the top bar and apply the selected desktop-only or fullscreen visibility rules. The normal Windows taskbar is intended to remain visible. A small watchdog helper is included solely to attempt taskbar/work-area recovery if the main process exits unexpectedly.

No credentials are collected. The application does not upload the contents of windows or files.

## Local storage

Settings and application state are stored on the device. The default configuration location remains %APPDATA%\AutumnDeck\ for compatibility with existing installations. Portable mode stores configuration under the application's Data\ directory.

Local status and diagnostic files may be written to the application data directory or the Windows temporary directory to support troubleshooting. They are not uploaded automatically.

## Network access

The menu-bar edition does not perform automatic release checks or download updates in the background. Any network activity required by Windows itself (for example, the operating system's Wi-Fi or connectivity status) is outside AutumnBar's control.

## Permissions

AutumnBar is designed to run as the current Windows user. Certain Windows integrations can be affected by system policy, Windows version, or application permissions. The installer does not require administrator privileges by default.

## Contact

For questions or bug reports, open an issue in the project repository:
https://github.com/sayon-coder/menubar/issues
