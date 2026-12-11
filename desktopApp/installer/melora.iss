#define AppVersion GetEnv("MELORA_VERSION")
#define ArchSuffix GetEnv("MELORA_ARCH_SUFFIX")

[Setup]
AppId={{6E0B7C4A-2D1F-4C8E-9B3A-7F5D1E2A9C40}
AppName=Melora
AppVersion={#AppVersion}
AppPublisher=Melora
AppPublisherURL=https://github.com/fujii00/melora
AppSupportURL=https://github.com/fujii00/melora/issues
AppUpdatesURL=https://github.com/fujii00/melora/releases?q=desktop-v
DefaultDirName={autopf}\Melora
DefaultGroupName=Melora
UninstallDisplayName=Melora
UninstallDisplayIcon={app}\melora.exe
OutputDir=..\dist
OutputBaseFilename=Melora-{#AppVersion}{#ArchSuffix}
SetupIconFile=..\assets\icon\icon.ico
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible arm64
ArchitecturesInstallIn64BitMode=x64compatible arm64
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog commandline
ChangesAssociations=no
CloseApplications=yes
RestartApplications=no
DisableProgramGroupPage=yes
LicenseFile=..\..\LICENSE

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "..\target\{#GetEnv('TARGET')}\release\melora.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Melora"; Filename: "{app}\melora.exe"
Name: "{autodesktop}\Melora"; Filename: "{app}\melora.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\melora.exe"; Description: "Launch Melora"; Flags: nowait postinstall skipifsilent
