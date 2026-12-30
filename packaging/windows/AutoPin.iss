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
; One setup at a time. The app looks for it too (crates/updater).
SetupMutex={#AppName}.Setup
OutputDir=..\..\build
OutputBaseFilename=AutoPin-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes

[Tasks]
Name: startmenuicon; Description: "Create a Start menu shortcut"
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\build\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
; Last: Inno Setup doesn't put replaced files back, so whatever fails must fail before this one.
Source: "..\..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; An update leaves these alone: it would bring back one that the user deleted, and remove them if it failed.
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: startmenuicon; Check: MakesShortcuts
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon; Check: MakesShortcuts

[Run]
Filename: "{app}\{#AppExe}"; Description: "Launch {#AppName}"; Flags: nowait postinstall skipifsilent; Check: not AppWasRunning
; When it was running, StartOrGoBack below starts it.

[UninstallDelete]
Type: files; Name: "{app}\previous.exe"
Type: files; Name: "{app}\failed.exe"
Type: filesandordirs; Name: "{localappdata}\{#AppName}\update"

[Code]
const
  EventsWindowClass = 'AutoPin.Events';
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  RunValue = 'AutoPin';
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{B2D1A5C7-3F0E-4B8E-9A64-7C1E5D20F9A3}_is1';
  WM_ENDSESSION = $0016;
  ENDSESSION_CLOSEAPP = 1;

var
  // An update of a copy that is already here.
  Updating: Boolean;
  // It was running, or it closed itself to be updated (/UPDATE=1, crates/updater).
  WasRunning: Boolean;
  // This setup made previous.exe, from the version that it replaces.
  Kept: Boolean;
  // The new version didn't say that it runs.
  DidNotRun: Boolean;
  // Another setup was at work when this one began. This one then ends at SetupMutex, which comes after InitializeSetup.
  OtherSetup: Boolean;
  Installed: Boolean;
  OldName, OldVersion: String;

function IsAppRunning(): Boolean;
begin
  Result := FindWindowByClassName(EventsWindowClass) <> 0;
end;

function IsUpdate(): Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

function InitializeSetup(): Boolean;
begin
  Updating := IsUpdate() and RegKeyExists(HKCU, UninstallKey);
  OtherSetup := CheckForMutexes('{#AppName}.Setup');
  WasRunning := IsAppRunning() or IsUpdate();
  Result := True;
end;

function MakesShortcuts(): Boolean;
begin
  Result := not Updating;
end;

function AppWasRunning(): Boolean;
begin
  Result := WasRunning;
end;

function AppFile(): String;
begin
  try
    Result := ExpandConstant('{app}\{#AppExe}');
  except
    // The setup failed before it knew its folder.
    RegQueryStringValue(HKCU, UninstallKey, 'InstallLocation', Result);
    Result := AddBackslash(Result) + '{#AppExe}';
  end;
end;

function PreviousFile(): String;
begin
  Result := ExtractFilePath(AppFile()) + 'previous.exe';
end;

// Not pins.json: AutoPin still changes that while it closes.
function SettingsFile(): String;
begin
  Result := ExpandConstant('{userappdata}\{#AppName}\settings.json');
end;

procedure StartApp(Told: String);
var
  Code: Integer;
begin
  Exec(AppFile(), '--startup ' + Told, '', SW_SHOWNORMAL, ewNoWait, Code);
end;

procedure ForgetPrevious();
begin
  DeleteFile(PreviousFile());
  DeleteFile(SettingsFile() + '.previous');
end;

// Before anything is replaced. An exception here ends the setup.
procedure KeepPrevious();
begin
  // Left by an update that couldn't go back: it isn't the version that is being replaced now.
  ForgetPrevious();
  RegQueryStringValue(HKCU, UninstallKey, 'DisplayName', OldName);
  RegQueryStringValue(HKCU, UninstallKey, 'DisplayVersion', OldVersion);
  if FileExists(AppFile()) then
  begin
    Kept := CopyFile(AppFile(), PreviousFile(), False);
    if not Kept then
      RaiseException('The current version could not be kept, so nothing was replaced.');
  end;
  CopyFile(SettingsFile(), SettingsFile() + '.previous', False);
end;

// Puts the old program back. It renames, which works while the new one is still ending, needs no space on the disk and
// never leaves half a file. False: the new one is still in place.
function PutBack(): Boolean;
var
  NewFile: String;
  I: Integer;
begin
  NewFile := ExtractFilePath(AppFile()) + 'failed.exe';
  DeleteFile(NewFile);
  Result := False;
  for I := 1 to 50 do
  begin
    if not FileExists(AppFile()) or RenameFile(AppFile(), NewFile) then
      Result := RenameFile(PreviousFile(), AppFile());
    if Result then
      Break;
    if not FileExists(AppFile()) then
      RenameFile(NewFile, AppFile());
    Sleep(100);
  end;
  // It can only be deleted once the new program has ended. Until then the old one would think that it already runs.
  for I := 1 to 50 do
  begin
    if not FileExists(NewFile) or DeleteFile(NewFile) then
      Break;
    Sleep(100);
  end;
end;

// What Windows shows under installed apps.
procedure PutRecordBack();
begin
  RegWriteStringValue(HKCU, UninstallKey, 'DisplayName', OldName);
  RegWriteStringValue(HKCU, UninstallKey, 'DisplayVersion', OldVersion);
end;

// Starts the new version. If it doesn't say within 30 seconds that it runs, puts the old one back and starts that.
procedure StartOrGoBack();
var
  I, Code: Integer;
begin
  StartApp('--updated');
  for I := 1 to 300 do
  begin
    if CheckForMutexes('{#AppName}.Running.{#AppVersion}') then
    begin
      ForgetPrevious();
      Exit;
    end;
    Sleep(100);
  end;
  DidNotRun := True;
  if not Kept then
    Exit;
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM {#AppExe}', '', SW_HIDE, ewWaitUntilTerminated, Code);
  if not PutBack() then
  begin
    // The new version is all there is, and Windows' record says so too. It gets another chance; the old one is kept.
    StartApp('--updated');
    Exit;
  end;
  CopyFile(SettingsFile() + '.previous', SettingsFile(), False);
  PutRecordBack();
  ForgetPrevious();
  StartApp('--update-failed');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
  begin
    OtherSetup := False;
    // Someone may have opened it while the setup asked its questions.
    WasRunning := WasRunning or IsAppRunning();
    if WasRunning then
      KeepPrevious();
  end;
  if CurStep = ssPostInstall then
  begin
    Installed := True;
    if WasRunning then
      StartOrGoBack();
  end;
end;

// For scripts/release.ps1: a version that didn't start is a failure, also when the old one has the same number.
function GetCustomSetupExitCode(): Integer;
begin
  Result := Ord(DidNotRun);
end;

// The setup failed after the app was closed: start the old version.
procedure DeinitializeSetup();
var
  Told: String;
begin
  // The other setup starts it.
  if OtherSetup then
    Exit;
  if not WasRunning or Installed or IsAppRunning() then
    Exit;
  // It may have failed after the new program was in place. That one never ran, so the settings are still the old ones.
  Told := '--update-failed';
  if Kept then
  begin
    if PutBack() then
    begin
      PutRecordBack();
      ForgetPrevious();
    end
    else
      // The kept program stays. Whichever version starts knows from its own number how the update ended.
      Told := '--updated';
  end;
  if FileExists(AppFile()) then
    StartApp(Told);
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
