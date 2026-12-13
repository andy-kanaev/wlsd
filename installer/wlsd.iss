#ifndef AppVersion
  #error AppVersion must be supplied with /DAppVersion=x.y.z
#endif

[Setup]
AppId={{1793D976-B461-44BC-A002-39FD4295C978}
AppName=wlsd
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\wlsd
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
LicenseFile=..\LICENSE
OutputDir=..\target\release-assets
OutputBaseFilename=wlsd-setup-{#AppVersion}-windows-x64
ChangesEnvironment=yes
SetupLogging=yes

[Tasks]
Name: "alias"; Description: "Use wlsd as ls in PowerShell"; Flags: unchecked
Name: "color"; Description: "Show colors in an interactive terminal"
Name: "icons"; Description: "Show icons in an interactive terminal (Nerd Font)"

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\wlsd.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "integrate.ps1"; DestDir: "{app}"; Flags: ignoreversion

[INI]
Filename: "{app}\wlsd.ini"; Section: "display"; Key: "color"; String: "{code:ColorPreference}"; Flags: uninsdeleteentry uninsdeletesectionifempty
Filename: "{app}\wlsd.ini"; Section: "display"; Key: "icon"; String: "{code:IconPreference}"; Flags: uninsdeleteentry uninsdeletesectionifempty

[Code]
function ColorPreference(Param: String): String;
begin
  if WizardIsTaskSelected('color') then Result := 'auto'
  else Result := 'never';
end;

function IconPreference(Param: String): String;
begin
  if WizardIsTaskSelected('icons') then Result := 'auto'
  else Result := 'never';
end;

procedure UpdateIntegration(Mode: String);
var
  ShellPath, Params: String;
  ResultCode: Integer;
begin
  ShellPath := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  Params := '-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "' +
    ExpandConstant('{app}\integrate.ps1') + '" -Mode ' + Mode;
  if not Exec(ShellPath, Params, ExpandConstant('{app}'), SW_HIDE,
    ewWaitUntilTerminated, ResultCode) then
    Log(Format('Could not launch PowerShell integration (Windows error %d).', [ResultCode]))
  else if ResultCode <> 0 then
    Log(Format('PowerShell integration failed (exit %d).', [ResultCode]))
  else
    Exit;

  SuppressibleMsgBox(
    'Could not update the current user''s PATH or PowerShell profiles. See the setup log for details.',
    mbError, MB_OK, IDOK);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    if WizardIsTaskSelected('alias') then UpdateIntegration('EnableAlias')
    else UpdateIntegration('DisableAlias');
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then UpdateIntegration('Uninstall');
end;
