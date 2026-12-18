; Inno Setup script for the Windows installer.
; Build:  ISCC.exe /DMyAppVersion=0.1.0 installer\spin_the_wheel.iss
; (after `cargo build --release`). The release workflow does this on GitHub.

#define MyAppName "Spin The Wheel"
#ifndef MyAppVersion
  #define MyAppVersion "0.1.0"
#endif
#define MyAppExeName "spin_the_wheel.exe"

[Setup]
; Keep this AppId the same in every release so upgrades replace the old version.
AppId={{1F53237D-6EDA-4AA5-8A28-4B70DAD33FB2}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
OutputDir=..\dist
; No version in the name, so .../releases/latest/download/SpinTheWheel-setup.exe always works.
OutputBaseFilename=SpinTheWheel-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; Installs for the current user without admin rights; the user can choose all users instead.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\{#MyAppExeName}
LicenseFile=..\LICENSE
AppPublisherURL=https://github.com/SoTT507/SpinThaWHEEL
AppSupportURL=https://github.com/SoTT507/SpinThaWHEEL/issues
AppUpdatesURL=https://github.com/SoTT507/SpinThaWHEEL/releases

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "italian"; MessagesFile: "compiler:Languages\Italian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
