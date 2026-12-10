; AutumnBar per-user installer.
; The native Windows taskbar remains visible. The watchdog provides emergency
; taskbar/work-area recovery if the menu bar process exits unexpectedly.

#define MyAppName "AutumnBar"
#define MyAppVersion "2.2.1"
#define MyAppPublisher "sayon-coder"
#define MyAppExeName "AutumnDeck.exe"

[Setup]
AppId={{C3A9E27D-6B41-48F5-9E12-7D3A5B1F804A}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppComments="macOS-style top menu bar for Windows"
DefaultDirName={localappdata}\Programs\AutumnBar
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
AllowNoIcons=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19041
OutputDir=..\dist
OutputBaseFilename=AutumnBar-Setup-{#MyAppVersion}
SetupIconFile=..\assets\AutumnDeck.ico
UninstallDisplayIcon={app}\AutumnDeck.exe
UninstallDisplayName={#MyAppName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern dynamic
CloseApplications=no
RestartIfNeededByRun=no
VersionInfoVersion=2.2.1.0
VersionInfoProductName={#MyAppName}
VersionInfoDescription={#MyAppName} Setup

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "autostart"; Description: "Start {#MyAppName} when Windows starts"; GroupDescription: "Startup options:"
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "..\AutumnDeck.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\AutumnWatchdog.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\AutumnXamlTap.dll"; DestDir: "{app}"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "..\assets\AutumnDeck.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\AutumnDeck.ico"
Name: "{group}\{#MyAppName} Settings"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--settings"; IconFilename: "{app}\AutumnDeck.ico"
Name: "{group}\Restore Windows taskbar"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--restore"; IconFilename: "{app}\AutumnDeck.ico"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\AutumnDeck.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "AutumnDeck"; ValueData: """{app}\{#MyAppExeName}"" --minimized"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--repair-acl"; Flags: runhidden waituntilterminated
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName} now"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--uninstall-cleanup"; RunOnceId: "AutumnBarCleanup"; Flags: runhidden waituntilterminated

[UninstallDelete]
Type: files; Name: "{app}\AutumnXamlTap.old.dll"
Type: files; Name: "{app}\AutumnDeck.old.exe"
Type: files; Name: "{app}\AutumnWatchdog.old.exe"

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ExePath: String;
  TapDll: String;
  OldDll: String;
  ResultCode: Integer;
begin
  Result := '';
  ExePath := ExpandConstant('{app}\{#MyAppExeName}');
  if FileExists(ExePath) then
  begin
    Exec(ExePath, '--quit', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    Sleep(700);
  end;

  TapDll := ExpandConstant('{app}\AutumnXamlTap.dll');
  OldDll := ExpandConstant('{app}\AutumnXamlTap.old.dll');
  if FileExists(TapDll) then
  begin
    DeleteFile(OldDll);
    RenameFile(TapDll, OldDll);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  AppDataDir: String;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    AppDataDir := ExpandConstant('{userappdata}\AutumnDeck');
    if DirExists(AppDataDir) and (not UninstallSilent) then
    begin
      if MsgBox(
        'Remove the saved AutumnBar settings and configuration?' + #13#10 + #13#10 +
        'Folder: ' + AppDataDir + #13#10 +
        '(Choose No to keep your settings for a later reinstall.)',
        mbConfirmation,
        MB_YESNO or MB_DEFBUTTON2
      ) = IDYES then
      begin
        DelTree(AppDataDir, True, True, True);
      end;
    end;
  end;
end;
