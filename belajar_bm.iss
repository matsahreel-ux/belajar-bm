; Skrip Inno Setup untuk Belajar Bahasa Melayu
; Bina dengan: ISCC.exe belajar_bm.iss  (selepas "cargo build --release" di Windows)

[Setup]
AppName=Belajar Bahasa Melayu
AppVersion=0.2
DefaultDirName={autopf}\BelajarBM
DefaultGroupName=Belajar Bahasa Melayu
OutputDir=keluaran
OutputBaseFilename=BelajarBM-Setup
Compression=lzma2
SolidCompression=yes
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\belajar_bm.exe
DisableProgramGroupPage=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Cipta ikon di Desktop"; GroupDescription: "Ikon tambahan:"

[Dirs]
; Kemajuan (bintang) murid disimpan di sini dan tidak hilang bila program dikemas kini
Name: "{userappdata}\BelajarBM"
Name: "{app}\gambar"

[Files]
Source: "target\release\belajar_bm.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Belajar Bahasa Melayu"; Filename: "{app}\belajar_bm.exe"; IconFilename: "{app}\belajar_bm.exe"; WorkingDir: "{userappdata}\BelajarBM"
Name: "{group}\Buang Belajar Bahasa Melayu"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Belajar Bahasa Melayu"; Filename: "{app}\belajar_bm.exe"; IconFilename: "{app}\belajar_bm.exe"; WorkingDir: "{userappdata}\BelajarBM"; Tasks: desktopicon

[Run]
Filename: "{app}\belajar_bm.exe"; Description: "Main sekarang"; WorkingDir: "{userappdata}\BelajarBM"; Flags: postinstall nowait skipifsilent shellexec
