[Setup]
AppId={{8F6A2E14-9C3D-4B7A-A123-TAKEOUTFIXER01}
AppName=TakeoutFixer
AppVersion=1.1.0
AppPublisher=Tejas Bhor
AppPublisherURL=https://github.com/tejasbhor/TakeoutFixer
AppSupportURL=https://github.com/tejasbhor/TakeoutFixer/issues
AppUpdatesURL=https://github.com/tejasbhor/TakeoutFixer/releases
VersionInfoVersion=1.1.0.0
VersionInfoCompany=Tejas Bhor
VersionInfoDescription=TakeoutFixer — Google Photos Takeout Repair
VersionInfoCopyright=Copyright (c) 2026 Tejas Bhor
LicenseFile=..\LICENSE
CloseApplications=yes
DefaultDirName={autopf}\TakeoutFixer
DefaultGroupName=TakeoutFixer
DisableProgramGroupPage=yes
OutputDir=dist
OutputBaseFilename=TakeoutFixer_Setup_v1.1.0
SetupIconFile=assets\TakeoutFixer_GPhotos.ico
UninstallDisplayIcon={app}\TakeoutFixer.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "dist\TakeoutFixer.exe"; DestDir: "{app}"; DestName: "TakeoutFixer.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "assets\TakeoutFixer_GPhotos.ico"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "assets\logo_64.png"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "assets\logo_128.png"; DestDir: "{app}\assets"; Flags: ignoreversion

[Icons]
Name: "{group}\TakeoutFixer"; Filename: "{app}\TakeoutFixer.exe"; IconFilename: "{app}\assets\TakeoutFixer_GPhotos.ico"
Name: "{autodesktop}\TakeoutFixer"; Filename: "{app}\TakeoutFixer.exe"; IconFilename: "{app}\assets\TakeoutFixer_GPhotos.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\TakeoutFixer.exe"; Description: "{cm:LaunchProgram,TakeoutFixer}"; Flags: nowait postinstall skipifsilent
