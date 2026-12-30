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

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Icons]
Name: "{autoprograms}\ivey"; Filename: "{app}\ivey.exe"
Name: "{userdesktop}\ivey"; Filename: "{app}\ivey.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\Ivey.ivey"; ValueType: string; ValueName: ""; ValueData: "URL:ivey"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Ivey.ivey"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\Ivey.ivey\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ivey.exe"" ""%1"""
Root: HKCU; Subkey: "Software\ivey\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "ivey"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\ivey\Capabilities\URLAssociations"; ValueType: string; ValueName: "ivey"; ValueData: "Ivey.ivey"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "ivey"; ValueData: "Software\ivey\Capabilities"; Flags: uninsdeletevalue

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Owner, Command: String;
begin
  if CurUninstallStep <> usUninstall then Exit;
  { The in-app opt-in writes this separate key; never remove a foreign handler. }
  if RegQueryStringValue(HKCU, 'Software\Classes\ivey', 'IveyOneClickOwner', Owner) and
     (Owner = '1') and
     RegQueryStringValue(HKCU, 'Software\Classes\ivey\shell\open\command', '', Command) and
     (CompareText(Command, '"' + ExpandConstant('{app}\ivey.exe') + '" "%1"') = 0) then
    RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\ivey');
end;
