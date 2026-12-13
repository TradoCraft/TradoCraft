[Setup]
AppId=TradoCraftDemo
AppName=TradoCraft Demo
AppVersion={#MyVersion}
DefaultDirName={localappdata}\Programs\TradoCraft Demo
DefaultGroupName=TradoCraft Demo
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputBaseFilename=tradocraft-demo-windows-x64-setup
Compression=lzma2
SolidCompression=yes
UninstallDisplayIcon={app}\Start TradoCraft Demo.exe

[Files]
Source: "{#BundleDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Start TradoCraft Demo"; Filename: "{app}\Start TradoCraft Demo.exe"
Name: "{group}\Reset TradoCraft Demo"; Filename: "{app}\Start TradoCraft Demo.exe"; Parameters: "--reset"

[Code]
// The launcher refuses an install path with characters outside printable ASCII, % or !
// (DemoLauncher.cs, RunDemo): PostgreSQL's initdb and pg_ctl on Windows cannot handle them.
function IsDemoPath(const Path: String): Boolean;
var
  I: Integer;
begin
  Result := True;
  for I := 1 to Length(Path) do
    if (Ord(Path[I]) < 32) or (Ord(Path[I]) > 126) or (Path[I] = '%') or (Path[I] = '!') then
    begin
      Result := False;
      Exit;
    end;
end;

// A profile folder with, for example, an accented letter makes the default path unusable:
// offer a folder on the system drive instead.
procedure InitializeWizard;
begin
  if not IsDemoPath(WizardForm.DirEdit.Text) then
    WizardForm.DirEdit.Text := ExpandConstant('{sd}\TradoCraft Demo');
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if ((CurPageID = wpSelectDir) or (CurPageID = wpReady)) and not IsDemoPath(WizardDirValue) then
  begin
    MsgBox('The demo needs a folder whose path has only ASCII characters and no % or !. '
      + 'Spaces are allowed, for example ' + ExpandConstant('{sd}') + '\TradoCraft Demo.',
      mbError, MB_OK);
    Result := False;
  end;
end;
