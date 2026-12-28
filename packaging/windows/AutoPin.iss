; Per-user setup, no administrator prompt. Cut down from thinkvision-control's; built by scripts/make-windows-setup.ps1.
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#define AppName "AutoPin"
#define AppExe "autopin.exe"

[Setup]
AppId={{B2D1A5C7-3F0E-4B8E-9A64-7C1E5D20F9A3}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\{#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.26100
WizardStyle=modern dynamic
SetupIconFile=..\..\crates\autopin-app\assets\autopin.ico
UninstallDisplayIcon={app}\{#AppExe}
CloseApplications=force
RestartApplications=no
OutputDir=..\..\build
OutputBaseFilename=AutoPin-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes

[Tasks]
Name: startmenuicon; Description: "Create a Start menu shortcut"
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\build\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: startmenuicon
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "Launch {#AppName}"; Flags: nowait postinstall skipifsilent; Check: not AppWasRunning
Filename: "{app}\{#AppExe}"; Parameters: "--startup"; Flags: nowait; Check: AppWasRunning

[Code]
const
  EventsWindowClass = 'AutoPin.Events';
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  RunValue = 'AutoPin';
  WM_ENDSESSION = $0016;
  ENDSESSION_CLOSEAPP = 1;

var
  WasRunning: Boolean;

function IsAppRunning(): Boolean;
begin
  Result := FindWindowByClassName(EventsWindowClass) <> 0;
end;

function InitializeSetup(): Boolean;
begin
  WasRunning := IsAppRunning();
  Result := True;
end;

function AppWasRunning(): Boolean;
begin
  Result := WasRunning;
end;

procedure CloseRunningApp();
var
  I: Integer;
begin
  if not IsAppRunning() then
    Exit;
  PostMessage(FindWindowByClassName(EventsWindowClass), WM_ENDSESSION, 1, ENDSESSION_CLOSEAPP);
  for I := 1 to 50 do
  begin
    if not IsAppRunning() then
      Exit;
    Sleep(100);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Entry: String;
begin
  if CurUninstallStep = usUninstall then
    CloseRunningApp();
  if (CurUninstallStep = usPostUninstall) and RegQueryStringValue(HKCU, RunKey, RunValue, Entry)
     and (Pos(Lowercase(ExpandConstant('{app}\{#AppExe}')), Lowercase(Entry)) > 0) then
    RegDeleteValue(HKCU, RunKey, RunValue);
  // A silent uninstall keeps the settings.
  if (CurUninstallStep = usPostUninstall) and DirExists(ExpandConstant('{userappdata}\{#AppName}'))
     and not UninstallSilent()
     and (MsgBox('Also delete your AutoPin settings (displays and exceptions)?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES) then
    DelTree(ExpandConstant('{userappdata}\{#AppName}'), True, True, True);
end;
