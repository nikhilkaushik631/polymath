#ifndef AppVersion
  #error AppVersion must be supplied by windows-installer.ps1
#endif
#ifndef AppBuild
  #error AppBuild must be supplied by windows-installer.ps1
#endif
#ifndef PackageDirectory
  #error PackageDirectory must point to the verified staging folder
#endif
#ifndef OutputDirectory
  #error OutputDirectory must be supplied by windows-installer.ps1
#endif
#ifndef SetupLicense
  #error SetupLicense must be supplied by windows-installer.ps1
#endif

[Setup]
AppId={{612E5485-CBA7-47E5-9929-DBA31795DDD9}
AppName=Polymath
AppVersion={#AppVersion}
AppPublisher=Polymath contributors
DefaultDirName={localappdata}\Programs\Polymath
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64os
ArchitecturesInstallIn64BitMode=x64os
MinVersion=10.0
UninstallDisplayIcon={app}\Polymath.exe
LicenseFile={#SetupLicense}
OutputDir={#OutputDirectory}
OutputBaseFilename=Polymath-Setup-{#AppVersion}-x64
VersionInfoVersion={#AppVersion}.{#AppBuild}
Compression=lzma2/normal
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=yes
CloseApplications=no
RestartApplications=no

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
Name: "openwith"; Description: "Add Polymath to Open with for common supported files"; Flags: unchecked

[Files]
Source: "{#PackageDirectory}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{userprograms}\Polymath"; Filename: "{app}\Polymath.exe"; WorkingDir: "{app}"
Name: "{userdesktop}\Polymath"; Filename: "{app}\Polymath.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\Polymath.LocalDocument"; ValueType: string; ValueData: "Polymath document"; Flags: uninsdeletekey; Tasks: openwith
Root: HKCU; Subkey: "Software\Classes\Polymath.LocalDocument\DefaultIcon"; ValueType: string; ValueData: "{app}\Polymath.exe,0"; Tasks: openwith
Root: HKCU; Subkey: "Software\Classes\Polymath.LocalDocument\shell\open\command"; ValueType: string; ValueData: """{app}\Polymath.exe"" ""%1"""; Tasks: openwith

#define AddOpenWith(str Extension) \
  'Root: HKCU; Subkey: "Software\Classes\.' + Extension + '\OpenWithProgids"; ValueType: string; ValueName: "Polymath.LocalDocument"; ValueData: ""; Flags: uninsdeletevalue; Tasks: openwith'
#emit AddOpenWith("pdf")
#emit AddOpenWith("docx")
#emit AddOpenWith("xlsx")
#emit AddOpenWith("pptx")
#emit AddOpenWith("ppsx")
#emit AddOpenWith("txt")
#emit AddOpenWith("md")
#emit AddOpenWith("csv")
#emit AddOpenWith("tsv")
#emit AddOpenWith("epub")
#emit AddOpenWith("tex")
#emit AddOpenWith("png")
#emit AddOpenWith("jpg")
