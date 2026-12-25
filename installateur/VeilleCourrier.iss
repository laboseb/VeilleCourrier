; ============================================================================
;  VeilleCourrier - programme d'installation (Inno Setup 6.x / 7.x)
;  Installation par utilisateur, sans droit administrateur.
;  Compiler : ouvrir ce fichier dans Inno Setup puis Build > Compile (Ctrl+F9).
;  Prérequis : avoir compilé VeilleCourrier.exe (cargo build --release) et
;  placé les PDF dans ..\docs\pdf (fournis).
; ============================================================================

#define NomAppli    "VeilleCourrier"
#define VersionAppli "1.2.0"
#define Editeur     "laboseb"
#define Exe         "VeilleCourrier.exe"

[Setup]
AppId={{6C4E2B0A-6F3D-4C9E-9A5B-5E1D2C7A9F41}
AppName={#NomAppli}
AppVersion={#VersionAppli}
AppVerName={#NomAppli} {#VersionAppli}
AppPublisher={#Editeur}
DefaultDirName={autopf}\{#NomAppli}
DefaultGroupName={#NomAppli}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=sortie
OutputBaseFilename=VeilleCourrier-{#VersionAppli}-setup
SetupIconFile=..\assets\veillecourrier.ico
UninstallDisplayIcon={app}\{#Exe}
UninstallDisplayName={#NomAppli}
WizardStyle=modern
WizardImageFile=assistant_grand_100.bmp,assistant_grand_200.bmp
WizardSmallImageFile=assistant_petit_100.bmp,assistant_petit_200.bmp
Compression=lzma2/ultra64
SolidCompression=yes
; Le résident doit être fermé avant mise à jour ou désinstallation.
AppMutex=Local\VeilleCourrier.Resident
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#VersionAppli}.0
VersionInfoDescription={#NomAppli} - installation

[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
fr.TacheDemarrage=Lancer VeilleCourrier à l'ouverture de session Windows
en.TacheDemarrage=Start VeilleCourrier when signing in to Windows
fr.TacheBureau=Créer un raccourci sur le Bureau
en.TacheBureau=Create a desktop shortcut
fr.Reglages=Réglages de VeilleCourrier
en.Reglages=VeilleCourrier settings
fr.Aide=Aide de VeilleCourrier
en.Aide=VeilleCourrier help
fr.DocFr=Documentation (français)
en.DocFr=Documentation (French)
fr.DocEn=Documentation (anglais)
en.DocEn=Documentation (English)
fr.Lancer=Lancer VeilleCourrier maintenant
en.Lancer=Start VeilleCourrier now
fr.Garder=Conserver vos réglages et mots de passe chiffrés pour une réinstallation ?
en.Garder=Keep your settings and encrypted passwords for a later reinstall?

[Tasks]
Name: "demarrage"; Description: "{cm:TacheDemarrage}"
Name: "bureau"; Description: "{cm:TacheBureau}"; Flags: unchecked

[Files]
Source: "..\target\release\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\pdf\VeilleCourrier_Documentation_FR.pdf"; DestDir: "{app}\Documentation"; Flags: ignoreversion
Source: "..\docs\pdf\VeilleCourrier_Documentation_EN.pdf"; DestDir: "{app}\Documentation"; Flags: ignoreversion

[Icons]
Name: "{group}\{#NomAppli}"; Filename: "{app}\{#Exe}"
Name: "{group}\{cm:Reglages}"; Filename: "{app}\{#Exe}"; Parameters: "--reglages"
Name: "{group}\{cm:Aide}"; Filename: "{app}\{#Exe}"; Parameters: "--reglages --aide"
Name: "{group}\{cm:DocFr}"; Filename: "{app}\Documentation\VeilleCourrier_Documentation_FR.pdf"
Name: "{group}\{cm:DocEn}"; Filename: "{app}\Documentation\VeilleCourrier_Documentation_EN.pdf"
Name: "{group}\{cm:UninstallProgram,{#NomAppli}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#NomAppli}"; Filename: "{app}\{#Exe}"; Tasks: bureau

[Registry]
; Démarrage automatique (l'application tient aussi cette valeur à jour selon ses réglages).
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "VeilleCourrier"; ValueData: """{app}\{#Exe}"""; Flags: uninsdeletevalue; Tasks: demarrage

[Run]
Filename: "{app}\{#Exe}"; Description: "{cm:Lancer}"; Flags: nowait postinstall skipifsilent
; Mise à jour automatique (installation silencieuse lancée par VeilleCourrier avec /RELANCER=1).
Filename: "{app}\{#Exe}"; Flags: nowait skipifnotsilent runasoriginaluser; Check: RelancerApresMaj

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/IM {#Exe} /F"; Flags: runhidden; RunOnceId: "ArretVeilleCourrier"

[UninstallDelete]
Type: files; Name: "{localappdata}\VeilleCourrier\journal.log"
Type: files; Name: "{localappdata}\VeilleCourrier\journal.log.old"
Type: dirifempty; Name: "{localappdata}\VeilleCourrier"

[Code]
// Relance de VeilleCourrier après une mise à jour automatique.
function RelancerApresMaj: Boolean;
begin
  Result := ExpandConstant('{param:RELANCER|0}') = '1';
end;

// À la désinstallation, l'utilisateur choisit de garder ou non ses réglages et secrets.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    if not UninstallSilent then
    begin
      if MsgBox(CustomMessage('Garder'), mbConfirmation, MB_YESNO or MB_DEFBUTTON1) = IDNO then
        DelTree(ExpandConstant('{userappdata}\VeilleCourrier'), True, True, True);
    end;
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'VeilleCourrier');
  end;
end;
