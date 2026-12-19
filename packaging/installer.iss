; The Being One - Eternal War Windows kurulumu (Inno Setup 6).
; Derleme: iscc /DAppVersion=0.1.0 packaging\installer.iss
; Girdi: target\dist\eternal-war.exe ve assets\; çıktı dist\EternalWar-<sürüm>-windows-x64-setup.exe

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
AppId={{8E3A1C47-2B9D-4F60-A1E5-7C4D93B06F28}
AppName=The Being One - Eternal War
AppVersion={#AppVersion}
AppVerName=The Being One - Eternal War {#AppVersion}
AppPublisher=Padrosum
AppPublisherURL=https://github.com/Padrosum/eternal-war
DefaultDirName={autopf}\The Being One - Eternal War
DefaultGroupName=The Being One - Eternal War
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=..\dist
OutputBaseFilename=EternalWar-{#AppVersion}-windows-x64-setup
SetupIconFile=eternal-war.ico
UninstallDisplayIcon={app}\eternal-war.exe
WizardStyle=modern
WizardImageFile=wizard.bmp,wizard-2x.bmp
WizardSmallImageFile=wizard-small.bmp
Compression=lzma2/max
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequiredOverridesAllowed=dialog

[Languages]
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\target\dist\eternal-war.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"

[Icons]
Name: "{group}\The Being One - Eternal War"; Filename: "{app}\eternal-war.exe"
Name: "{group}\{cm:UninstallProgram,The Being One - Eternal War}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\The Being One - Eternal War"; Filename: "{app}\eternal-war.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\eternal-war.exe"; Description: "{cm:LaunchProgram,The Being One - Eternal War}"; Flags: nowait postinstall skipifsilent
