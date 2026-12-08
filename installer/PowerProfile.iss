#define MyAppName "PowerProfile"
#define MyAppVersion "0.1.0"
[Setup]
AppId={{C11B7D69-0F9B-4F9D-9F6C-921AC38A5F03}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
DefaultDirName={localappdata}\Programs\PowerProfile
DefaultGroupName=PowerProfile
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
OutputDir=..\dist
OutputBaseFilename=PowerProfile-Setup-x64
SetupIconFile=..\assets\balance.ico
UninstallDisplayIcon={app}\powerprofile.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
DisableProgramGroupPage=yes
[Tasks]
Name: "startup"; Description: "Start PowerProfile in the system tray when I sign in"; Flags: unchecked
[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\powerprofile.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-MSI"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{userprograms}\PowerProfile"; Filename: "{app}\powerprofile.exe"; WorkingDir: "{app}"
Name: "{userstartup}\PowerProfile"; Filename: "{app}\powerprofile.exe"; Parameters: "--tray"; WorkingDir: "{app}"; Tasks: startup
[Run]
Filename: "{app}\powerprofile.exe"; Description: "Open PowerProfile"; Flags: nowait postinstall skipifsilent
[UninstallRun]
Filename: "{app}\powerprofile.exe"; Parameters: "--quit"; Flags: waituntilterminated skipifdoesntexist; RunOnceId: "ExitPowerProfile"
[UninstallDelete]
Type: files; Name: "{userstartup}\PowerProfile.lnk"
[Code]
function InitializeUninstall(): Boolean;
begin
  Result := MsgBox('Uninstall PowerProfile? Windows power settings already applied are not automatically undone. If needed, cancel and use Restore original settings in PowerProfile first. Profile backups will be kept.', mbConfirmation, MB_YESNO) = IDYES;
end;
