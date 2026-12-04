; PetQuest 설치 파일 (Inno Setup 6)

#ifndef ExePath
  #define ExePath "..\dist\PetQuest.exe"
#endif
#define AppVersion "1.0.0"

[Setup]
AppId={{8C1B6E2A-4F3D-4E8A-9B7C-2D5E6F7A8B9C}
AppName=PetQuest: Desktop Odyssey
AppVersion={#AppVersion}
AppPublisher=roan
AppComments=바탕화면을 돌아다니는 캐릭터
DefaultDirName={autopf}\PetQuest
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=PetQuest-Setup-{#AppVersion}
SetupIconFile=..\assets\petquest.ico
UninstallDisplayIcon={app}\PetQuest.exe
UninstallDisplayName=PetQuest: Desktop Odyssey
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
CloseApplications=yes
WizardStyle=modern

[Languages]
Name: "korean"; MessagesFile: "compiler:Languages\Korean.isl"

[Tasks]
Name: "autostart"; Description: "윈도우 시작할 때 PetQuest 자동 실행"
Name: "desktopicon"; Description: "바탕화면에 바로가기 만들기"; Flags: unchecked

[Files]
Source: "{#ExePath}"; DestDir: "{app}"; DestName: "PetQuest.exe"; Flags: ignoreversion
Source: "..\DLC\dlc.pak"; DestDir: "{app}\DLC"; Flags: ignoreversion skipifsourcedoesntexist

[Dirs]
Name: "{app}\characters"; Flags: uninsneveruninstall

[Icons]
Name: "{autoprograms}\PetQuest"; Filename: "{app}\PetQuest.exe"
Name: "{autodesktop}\PetQuest"; Filename: "{app}\PetQuest.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "PetQuest"; ValueData: """{app}\PetQuest.exe"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\PetQuest.exe"; Description: "지금 PetQuest 실행"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/IM PetQuest.exe /F"; Flags: runhidden; RunOnceId: "StopPetQuest"

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'PetQuest');
end;
