; The simple app's installer for Windows, which Inno Setup makes from the folder `cargo xtask installer windows` writes:
;   ISCC /DVersion=0.1.0 /DSource=C:\folder /O. windows.iss
;
; It asks one thing, whether to install. The app goes to the person's own programs, so Windows doesn't ask for an
; administrator, whose password the person may not have. The desktop gets an icon, where they will look for it.

[Setup]
; By which Windows knows the app when a newer one is installed over it. It never changes.
AppId={{6E0B7A52-3C1D-4B53-9B0E-5D7C2A41F8C6}
AppName=StitchCraft
AppVersion={#Version}
AppPublisher=The StitchCraft contributors
AppPublisherURL=https://github.com/KaboomFox/stitchcraft
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DefaultDirName={autopf}\StitchCraft
DisableDirPage=yes
DisableProgramGroupPage=yes
OutputBaseFilename=StitchCraft-setup
SetupIconFile={#Source}\icon.ico
UninstallDisplayIcon={app}\icon.ico
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Files]
Source: "{#Source}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\StitchCraft"; Filename: "{app}\StitchCraft.exe"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\StitchCraft"; Filename: "{app}\StitchCraft.exe"; IconFilename: "{app}\icon.ico"

[Run]
Filename: "{app}\StitchCraft.exe"; Description: "Open StitchCraft now"; Flags: nowait postinstall skipifsilent
