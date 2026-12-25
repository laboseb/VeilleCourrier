# Partie technique

## A. Installation

- Lancez `VeilleCourrier-1.2.0-setup.exe`. L'installation se fait **pour l'utilisateur courant**, sans droit administrateur, dans `%LOCALAPPDATA%\Programs\VeilleCourrier` (un administrateur peut choisir « pour tous les utilisateurs »).
- Options : démarrage avec Windows (coché), raccourci sur le Bureau.
- Le menu Démarrer contient : VeilleCourrier, Réglages, Aide, Documentation FR et EN, Désinstaller.
- Mise à jour : relancez un setup plus récent ; il ferme le résident (mutex `Local\VeilleCourrier.Resident`) puis remplace l'exécutable. Les réglages sont conservés.
- Désinstallation : le résident est arrêté, le démarrage automatique retiré ; une question permet de garder ou d'effacer réglages et secrets.
- Déploiement en nombre : `VeilleCourrier-1.2.0-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` (installation par utilisateur, par exemple dans un script d'ouverture de session). La configuration peut ensuite être importée (onglet Général) ; chaque utilisateur saisit ses propres mots de passe.

## B. Compiler soi-même, pas à pas

Prérequis déjà présents sur votre poste : **Visual Studio** (outils C++ et SDK Windows), **Rust**, **Inno Setup**. Une connexion Internet est nécessaire la première fois (téléchargement des bibliothèques depuis crates.io).

- Décompressez l'archive, par exemple dans `C:\Dev\VeilleCourrier`.
- Ouvrez une invite de commandes (touche Windows, tapez `cmd`, Entrée).
- Tapez les commandes suivantes, une par ligne :

```
cd /d C:\Dev\VeilleCourrier
cargo build --release
```

- La première compilation dure de 5 à 15 minutes ; les suivantes moins d'une minute. Le résultat est `target\release\VeilleCourrier.exe` (icône, version et manifeste intégrés).
- Facultatif, pour lancer les tests automatiques : `cargo test`.
- Programme d'installation : ouvrez `installateur\VeilleCourrier.iss` dans Inno Setup, puis **Build > Compile** (Ctrl+F9). Le setup est créé dans `installateur\sortie\`.

> En cas d'erreur « rc.exe introuvable » : installez le composant « SDK Windows 10/11 » depuis Visual Studio Installer, ou lancez la compilation depuis « x64 Native Tools Command Prompt for VS ».

> Si l'antivirus bloque `build-script-build.exe` pendant la compilation, ajoutez une exclusion temporaire pour le dossier `target`.

## C. Architecture

Un seul exécutable, deux rôles :

- **Résident** (sans argument) : icône de la zone de notification, fenêtre d'alerte (Win32/GDI, sans focus), voix (SAPI), moteur de surveillance asynchrone (Tokio, 2 fils).
- **Réglages** (`--reglages`, `--reglages --aide`) : fenêtre egui/wgpu, dans un processus séparé. À l'enregistrement, elle écrit la configuration puis demande au résident de la recharger (message privé `WM_APP+3`).

Modules principaux :

- `imap.rs` : connexion TLS, `LOGIN` ou `AUTHENTICATE XOAUTH2`, `EXAMINE` (lecture seule), IDLE relancé toutes les 9 min, détection par UID, en-tête `From` seul.
- `ews.rs` : `FindItem` sur la boîte de réception (identifiant, date de réception, expéditeur), relève périodique.
- `oauth.rs` : code d'autorisation + PKCE (S256), retour sur `127.0.0.1` / `localhost`, renouvellement automatique.
- `http.rs` : WinHTTP (proxy système, magasin de certificats Windows, Kerberos/NTLM intégré).
- `secrets.rs` : DPAPI (`CryptProtectData`, portée utilisateur, entropie propre à l'application).
- `superviseur.rs` : une tâche par compte et par dossier, reprise progressive après erreur (5 s à 5 min ; 15 min à 1 h après un refus d'identification).
- `win\alerte.rs`, `win\resident.rs`, `win\icone.rs`, `win\voix.rs` : interface Windows.

## D. Sécurité en détail

- **Moindre privilège** : exécution sans droit administrateur (`asInvoker`), écriture limitée au profil de l'utilisateur.
- **Données minimales** : la requête IMAP est `UID FETCH n:* (UID BODY.PEEK[HEADER.FIELDS (FROM)])` ; `PEEK` garantit qu'aucun drapeau « lu » n'est posé. EWS ne demande que `item:DateTimeReceived` et `message:From`.
- **Chiffrement du transport** : TLS 1.2/1.3 (rustls) avec vérification complète du certificat et du nom ; autorités du magasin Windows acceptées (autorité interne de l'établissement comprise). Aucune option pour ignorer un certificat.
- **Secrets** : DPAPI portée utilisateur ; copies en clair effacées de la mémoire après usage (`zeroize`) ; aucun secret dans la configuration, le journal ou les messages d'erreur.
- **Anti-verrouillage** : après un refus d'identification, nouvel essai seulement 15 min plus tard, puis 30 min, puis 1 h.
- **OAuth2** : PKCE et paramètre `state` vérifié ; écoute uniquement sur l'adresse de bouclage ; jeton d'accès en mémoire seulement.
- **Affichage** : caractères de contrôle retirés des noms d'expéditeur, longueur limitée ; aucune interprétation HTML.
- **Journal** : 1 Mo maximum, sans expéditeur ni contenu.
- **Aucune** télémétrie. Seules connexions hors messagerie : la recherche de mise à jour (`api.github.com`, `github.com`), désactivable (voir « Mises à jour automatiques »).

### Stockage et usage des identifiants

- **Fichiers** : `%APPDATA%\VeilleCourrier\secrets\<id>_mdp.bin` (mot de passe), `<id>_jeton.bin` (jeton de renouvellement OAuth2), `<id>_client.bin` (secret client OAuth2 éventuel). Écriture atomique (fichier temporaire puis renommage). `config.toml` et l'export ne contiennent aucun secret ; les fichiers des comptes supprimés sont effacés à l'enregistrement des réglages.
- **Chiffrement** : `CryptProtectData` / `CryptUnprotectData` (DPAPI), portée **utilisateur** (pas `CRYPTPROTECT_LOCAL_MACHINE`), drapeau `CRYPTPROTECT_UI_FORBIDDEN`, entropie secondaire `VeilleCourrier/secrets/v1`. Sous Windows 10 et 11, DPAPI chiffre le blob en **AES-256** avec intégrité **HMAC-SHA-512** ; la clé maîtresse de l'utilisateur (`%APPDATA%\Microsoft\Protect\<SID>`) est dérivée de son mot de passe de session par PBKDF2 et renouvelée par Windows tous les 90 jours. Sur un poste de domaine, le contrôleur de domaine en conserve une sauvegarde chiffrée.
- **Ce que l'entropie apporte, et n'apporte pas** : elle évite qu'un autre logiciel déchiffre ces blobs par mégarde en appelant DPAPI sans paramètre ; publique (le code est ouvert), elle n'est **pas** une protection contre un programme malveillant.
- **Usage** : déchiffrement à la demande, juste avant `LOGIN` IMAP (ou avant l'échange du jeton OAuth2) ; le clair vit dans un `Zeroizing<String>` effacé à la libération ; l'envoi se fait uniquement dans le tunnel TLS vérifié, vers l'hôte du compte. Jetons d'accès OAuth2 : en mémoire seulement. EWS « session Windows » : Negotiate (Kerberos/NTLM) par WinHTTP, aucun secret stocké.
- **Modèle de menace** : protège contre la lecture par un autre compte Windows, contre la copie du profil ou du disque sur une autre machine (sans le mot de passe Windows) et contre les fuites par configuration, export, journal ou capture d'écran. Ne protège **pas** contre un code malveillant exécuté sous le même compte utilisateur (limite commune à tous les coffres DPAPI, navigateurs compris) : le type d'identifiant étant imposé par le fournisseur, l'application ne maîtrise que son stockage et son usage ; les mots de passe d'application et jetons OAuth2 ont l'avantage d'être révocables chez le fournisseur.
- **Effacement** : bouton « Supprimer tous les secrets enregistrés », question à la désinstallation. Une réinitialisation administrative du mot de passe Windows rend les blobs indéchiffrables (comportement DPAPI) : il faut ressaisir les mots de passe.

## E. Tests réalisés

- **31 tests unitaires** : décodage des en-têtes (RFC 2047, Base64/Quoted-Printable, UTF-8, ISO-8859-1, Windows-1252), formes d'adresses, modes d'affichage, filtres, plages horaires passant minuit, regroupement des alertes, analyse des réponses EWS (entités XML, erreurs SOAP), suivi des éléments EWS, configuration (aller-retour TOML, valeurs hors bornes, BOM), PKCE et URL OAuth2, proxy et contournements, délais de reprise.
- **Test de bout en bout** contre un vrai serveur IMAP (Dovecot, TLS) : alerte IDLE reçue en 0,5 s ; nom encodé correctement décodé ; trois messages simultanés tous signalés ; aucun message marqué comme lu ; relève et « Vérifier maintenant » ; arrêt propre en moins de 5 s ; mot de passe faux signalé sans nouvelle tentative immédiate ; certificat ne correspondant pas au nom refusé.
- **Vérification visuelle** : la fenêtre des réglages a été exécutée et capturée onglet par onglet, dans les deux thèmes, pour contrôler alignements et débordements.
- **Analyse statique** : Clippy sans aucun avertissement, compilation Windows x64 vérifiée.

## F. Limites connues

- **Tuta** : ni IMAP ni API ; seulement via transfert (offre Business et domaine personnalisé).
- **Exchange EWS** : boîte de réception uniquement, par relève (pas de notification instantanée).
- **Proxy authentifié** non pris en charge pour IMAP ; script PAC utilisé seulement pour EWS et OAuth2.
- **Partage d'écran** (Teams, Zoom) non détecté par Windows : utilisez la Pause ou un mode d'affichage discret.
- La fenêtre des réglages utilise l'accélération graphique (DirectX 12, ou rendu logiciel WARP sur machine virtuelle). Si elle ne peut pas s'ouvrir, un message l'indique ; le fichier `config.toml` reste modifiable à la main.

## Dépannage de la fenêtre des réglages

- `VeilleCourrier.exe --reglages` ouvre la fenêtre dans un second processus et le surveille. Si rien ne s'affiche (erreur graphique, pilote bloqué plus de 20 s, plantage du pilote), il réessaie en **rendu logiciel** (Direct3D 12 WARP, puis OpenGL). Quand ce second essai réussit, il est utilisé directement aux ouvertures suivantes (fichier `%LOCALAPPDATA%\VeilleCourrier\rendu_logiciel`, à supprimer pour revenir au rendu normal).
- Chaque étape est consignée dans `%LOCALAPPDATA%\VeilleCourrier\journal.log` : cartes graphiques trouvées, carte retenue, erreurs et codes de sortie.
- `VeilleCourrier.exe --diagnostic` affiche et consigne les cartes graphiques vues par l'application.
- `VeilleCourrier.exe --reglages --logiciel` impose le rendu logiciel.

## Mises à jour automatiques

- Recherche : `GET https://api.github.com/repos/laboseb/VeilleCourrier/releases/latest` (sans compte GitHub), 2 minutes après le démarrage puis toutes les 6 heures, par WinHTTP (proxy configuré dans l'onglet Général).
- Seul le fichier `…-setup.exe` d'une Release définitive est accepté, et seulement depuis `https://github.com/laboseb/VeilleCourrier/releases/download/`. Sa taille et son empreinte SHA-256 (publiées par GitHub dans la Release) sont contrôlées après le téléchargement puis après l'écriture sur disque ; sinon le fichier est supprimé et rien n'est lancé.
- Installation : `setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /RELANCER=1` ; le résident libère son verrou d'instance et se ferme, le programme d'installation remplace l'exécutable puis relance VeilleCourrier.
- Flux réseau à autoriser : `api.github.com`, `github.com` et `release-assets.githubusercontent.com` (HTTPS 443).
- Pour un parc géré : décochez « Rechercher les nouvelles versions » dans la configuration déployée (`[general] maj_verifier = false`).
- Ligne de commande : `VeilleCourrier.exe --maj` lance une recherche interactive.
