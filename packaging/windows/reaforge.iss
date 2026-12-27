; Установщик ReaForge. Собирается программой выпуска: cargo run -p release.
;
; Ставится для одного пользователя, поэтому не просит прав администратора.
; Настройки, свои заготовки и копии правок при удалении остаются.

#ifndef Version
  #error Запустите cargo run -p release: он передаёт версию и папки.
#endif

[Setup]
AppId={{9C4B1C0E-6B0E-4C55-9C0E-5D3F2B7A41E8}
AppName=ReaForge
AppVersion={#Version}
AppPublisher=ReaForge
AppPublisherURL={#Repository}
AppSupportURL={#Repository}/issues
AppUpdatesURL={#Repository}/releases
VersionInfoVersion={#Version}
DefaultDirName={autopf}\ReaForge
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
WizardStyle=modern dynamic
SetupIconFile={#Icon}
UninstallDisplayIcon={app}\reaforge.exe
Compression=lzma2/max
SolidCompression=yes
ShowLanguageDialog=auto

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[CustomMessages]
en.NoWebView=ReaForge needs Microsoft Edge WebView2, and it is not installed. Open the download page?
ru.NoWebView=Для ReaForge нужен компонент Microsoft Edge WebView2, а он не установлен. Открыть страницу загрузки?
en.IsRunning=ReaForge is open. Close it and try again.
ru.IsRunning=ReaForge открыт. Закройте его и повторите.

[Tasks]
Name: "desktop"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Files}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\ReaForge"; Filename: "{app}\reaforge.exe"
Name: "{autodesktop}\ReaForge"; Filename: "{app}\reaforge.exe"; Tasks: desktop

[Run]
Filename: "{app}\reaforge.exe"; Description: "{cm:LaunchProgram,ReaForge}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Временные файлы движка страниц. Остальное в этой папке — работа пользователя.
Type: filesandordirs; Name: "{localappdata}\ReaForge\webview"

[Code]
const
  { Так WebView2 записывает свою версию. }
  WebViewKey = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
  WebViewPage = 'https://developer.microsoft.com/microsoft-edge/webview2/';

function HasWebView: Boolean;
var
  Version: String;
begin
  Result :=
    RegQueryStringValue(HKLM32, 'SOFTWARE\' + WebViewKey, 'pv', Version) or
    RegQueryStringValue(HKCU, 'Software\' + WebViewKey, 'pv', Version);
  Result := Result and (Version <> '') and (Version <> '0.0.0.0');
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
begin
  if (CurStep = ssPostInstall) and not HasWebView then
    if SuppressibleMsgBox(CustomMessage('NoWebView'), mbConfirmation, MB_YESNO, IDNO) = IDYES then
      ShellExec('open', WebViewPage, '', '', SW_SHOWNORMAL, ewNoWait, Code);
end;

{ Файл открытой программы нельзя открыть на запись. }
function IsRunning: Boolean;
var
  Path: String;
  Stream: TFileStream;
begin
  Result := False;
  Path := ExpandConstant('{app}\reaforge.exe');
  if FileExists(Path) then
    try
      Stream := TFileStream.Create(Path, fmOpenReadWrite or fmShareExclusive);
      Stream.Free;
    except
      Result := True;
    end;
end;

function InitializeUninstall: Boolean;
begin
  Result := not IsRunning;
  while not Result do
  begin
    if SuppressibleMsgBox(CustomMessage('IsRunning'), mbError, MB_RETRYCANCEL, IDCANCEL) = IDCANCEL then
      Exit;
    Result := not IsRunning;
  end;
end;
