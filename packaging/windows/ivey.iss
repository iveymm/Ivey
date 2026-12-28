#ifndef AppVersion
  #error AppVersion must be supplied with /DAppVersion=major.minor.patch
#endif
#ifndef PayloadDir
  #error PayloadDir must be supplied with /DPayloadDir=...
#endif
#ifndef OutputDir
  #error OutputDir must be supplied with /DOutputDir=...
#endif

[Setup]
AppId={{E77B0B08-DC51-49B0-B16E-6F5C988C328C}
AppName=ivey
AppVersion={#AppVersion}
AppPublisher=ivey
DefaultDirName={localappdata}\Programs\ivey
DefaultGroupName=ivey
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=ivey-windows-x64-setup
Compression=lzma2
SolidCompression=yes
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\ivey.exe
CloseApplications=yes

[Files]
Source: "{#PayloadDir}\ivey.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\THIRD_PARTY_LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PayloadDir}\OFL.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\ivey"; Filename: "{app}\ivey.exe"
