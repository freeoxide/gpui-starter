#ifndef Version
#define Version "0.0.0"
#endif
#ifndef RepoRoot
#define RepoRoot "..\\.."
#endif

[Setup]
AppId={{0DCC0A2C-DA4B-5462-97E5-882EB5929259}
AppName=GPUI Starter
AppVersion={#Version}
AppVerName=GPUI Starter {#Version}
AppPublisher=gpui-starter contributors
AppPublisherURL=https://github.com/freeoxide/gpui-starter
AppSupportURL=https://github.com/freeoxide/gpui-starter/issues
DefaultDirName={autopf}\GPUI-Starter
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
DirExistsWarning=no
CloseApplications=force
SetupIconFile={#RepoRoot}\assets\app-icon\gpui-starter.ico
OutputDir={#RepoRoot}\target\release
OutputBaseFilename=GPUI-Starter-{#Version}-x86_64-windows-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
UninstallDisplayName=GPUI Starter
UninstallDisplayIcon={app}\gpui-starter.exe
#if Defined(SignToolName)
SignTool={#SignToolName}
#endif

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop icon"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "{#RepoRoot}\target\x86_64-pc-windows-msvc\release\gpui-starter.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RepoRoot}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\gpui-starter"; Filename: "{app}\gpui-starter.exe"; AppUserModelID: "com.gpui-starter.app"
Name: "{autodesktop}\gpui-starter"; Filename: "{app}\gpui-starter.exe"; Tasks: desktopicon; AppUserModelID: "com.gpui-starter.app"
