
#define MyAppName "Wingman"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "infpdev"
#define MyAppURL "https://github.com/infpdev/wardogs-wingman"
#define MyAppExeName "Wingman.exe"


[Setup]
AppId={{A4B5F9D6-6E94-4A3E-9181-182FB126248E}}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
VersionInfoVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={autopf}\{#MyAppName}
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
DisableProgramGroupPage=yes
DisableDirPage=yes
UsePreviousAppDir=no
DirExistsWarning=no
OutputDir=..\dist
OutputBaseFilename="Wingman-Setup"
SetupIconFile=Wingman.ico
WizardStyle=modern


[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "..\src-tauri\target\release\Wingman.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "Wingman.ico"; DestDir: "{app}"; Flags: ignoreversion


[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\Wingman.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\Wingman.ico"


[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent runascurrentuser

[UninstallDelete]
Type: files; Name: "{app}\keybinds.json"
Type: files; Name: "{app}\wingman.log"