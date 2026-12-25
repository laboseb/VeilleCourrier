<p align="center"><img src="assets/veillecourrier.png" width="128" alt="VeilleCourrier"></p>

<h1 align="center">VeilleCourrier</h1>
<p align="center"><b>Alerte discrète de nouveaux courriers pour Windows 10 et 11</b><br>
<i>Discreet new-mail alerts for Windows 10 and 11</i></p>

---

VeilleCourrier est un petit utilitaire résident, écrit en Rust. Il surveille un ou plusieurs comptes de messagerie (Gmail, Infomaniak, Orange, Yahoo, iCloud, Outlook.com, Exchange sur site, tout serveur IMAP). À l'arrivée d'un courrier, il affiche un **point de la couleur du compte** et le **nom de l'expéditeur**. **Le contenu des messages n'est jamais téléchargé.**

![Alerte](docs/illustrations/alerte_nuit_fr.png)

## Fonctionnalités

- IMAP avec alerte immédiate (IDLE) ou relève périodique, en TLS obligatoire avec certificat vérifié.
- Mots de passe d'application ; OAuth2 Google et Microsoft (obligatoire pour Outlook.com).
- Exchange sur site par EWS, avec la session Windows (Kerberos/NTLM, aucun mot de passe stocké).
- Seul l'en-tête « De » est lu. Les boîtes sont ouvertes en lecture seule : aucun message n'est marqué comme lu.
- Secrets chiffrés par DPAPI. Historique en mémoire seulement. Aucune télémétrie (seule connexion hors messagerie : la recherche de mise à jour sur GitHub, désactivable).
- Trois styles d'alerte : carte dans un coin, fenêtre flottante déplaçable, volet latéral discret à liseré.
- Zoom de l'alerte (80 à 250 %), thèmes « bleu nuit et or » et « ivoire et bleu nuit ».
- Annonce vocale facultative (« Vous avez un nouveau courrier sur Gmail »), plages de silence, pause, mode plein écran.
- Interface, aide intégrée et documentation PDF en français et en anglais.

| Comptes | Volet latéral |
|---|---|
| ![Comptes](docs/illustrations/reglages_comptes_fr.png) | ![Volet](docs/illustrations/volet_lateral_fr.png) |

## Documentation

- [Documentation (français, PDF)](docs/pdf/VeilleCourrier_Documentation_FR.pdf)
- [Documentation (English, PDF)](docs/pdf/VeilleCourrier_Documentation_EN.pdf)
- Aide en ligne : [français](docs/aide_fr.md) · [English](docs/aide_en.md)

## Compiler

Prérequis : Visual Studio (outils C++ et SDK Windows), Rust, Inno Setup 6 ou 7.

```
1_Compiler_EXE.cmd     -> dist\VeilleCourrier.exe
2_Creer_Setup.cmd      -> dist\VeilleCourrier-1.2.1-setup.exe
3_Tout_Compiler.cmd    -> les deux
```

À la main : `cargo build --release`, puis `cargo test`.

Compilation automatique : le workflow GitHub Actions **Compilation Windows** produit l'exécutable et le setup sur une machine Windows de GitHub, puis les joint à la Release (à chaque nouvelle étiquette `v*`, ou à la main depuis l'onglet Actions).

## Utilisation

```
VeilleCourrier.exe                      résident (icône près de l'horloge)
VeilleCourrier.exe --reglages           réglages
VeilleCourrier.exe --reglages --aide    aide en ligne
```

---

### English

VeilleCourrier is a small resident utility written in Rust. It watches one or more mail accounts (Gmail, Infomaniak, Orange, Yahoo, iCloud, Outlook.com, on-premises Exchange, any IMAP server). When a message arrives, it shows a **dot in the account's colour** and the **sender's name**. **Message content is never downloaded.** Build with the `.cmd` scripts above, or with `cargo build --release`. See the [English documentation](docs/pdf/VeilleCourrier_Documentation_EN.pdf).

## Licence

VeilleCourrier est distribué sous [licence publique générale GNU v3.0](LICENSE) (GPL-3.0).
Copyright (C) 2026 laboseb.
