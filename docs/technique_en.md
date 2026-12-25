# Technical part

## A. Installation

- Run `VeilleCourrier-1.2.0-setup.exe`. It installs **for the current user**, without administrator rights, in `%LOCALAPPDATA%\Programs\VeilleCourrier` (an administrator may choose "for all users").
- Options: start with Windows (ticked), desktop shortcut.
- The Start menu contains: VeilleCourrier, Settings, Help, Documentation FR and EN, Uninstall.
- Updating: run a newer setup; it closes the resident (mutex `Local\VeilleCourrier.Resident`) and replaces the executable. Settings are kept.
- Uninstalling: the resident is stopped and the automatic start removed; a question lets you keep or erase settings and secrets.
- Mass deployment: `VeilleCourrier-1.2.0-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` (per-user install, for example in a logon script). The settings can then be imported (General tab); each user enters their own passwords.

## B. Building it yourself, step by step

Prerequisites already on your PC: **Visual Studio** (C++ tools and Windows SDK), **Rust**, **Inno Setup**. An Internet connection is needed the first time (libraries are downloaded from crates.io).

- Unzip the archive, for example to `C:\Dev\VeilleCourrier`.
- Open a command prompt (Windows key, type `cmd`, Enter).
- Type the following commands, one per line:

```
cd /d C:\Dev\VeilleCourrier
cargo build --release
```

- The first build takes 5 to 15 minutes; later ones under a minute. The result is `target\release\VeilleCourrier.exe` (icon, version and manifest embedded).
- Optional, to run the automatic tests: `cargo test`.
- Setup program: open `installateur\VeilleCourrier.iss` in Inno Setup, then **Build > Compile** (Ctrl+F9). The setup is created in `installateur\sortie\`.

> If you get "rc.exe not found": install the "Windows 10/11 SDK" component from Visual Studio Installer, or build from the "x64 Native Tools Command Prompt for VS".

> If the antivirus blocks `build-script-build.exe` during the build, add a temporary exclusion for the `target` folder.

## C. Architecture

One executable, two roles:

- **Resident** (no argument): notification-area icon, alert window (Win32/GDI, never focused), voice (SAPI), asynchronous watch engine (Tokio, 2 threads).
- **Settings** (`--reglages`, `--reglages --aide`): egui/wgpu window, in a separate process. On save it writes the settings and asks the resident to reload them (private message `WM_APP+3`).

Main modules:

- `imap.rs`: TLS connection, `LOGIN` or `AUTHENTICATE XOAUTH2`, `EXAMINE` (read-only), IDLE renewed every 9 min, detection by UID, `From` header only.
- `ews.rs`: `FindItem` on the Inbox (ID, received date, sender), periodic polling.
- `oauth.rs`: authorization code + PKCE (S256), redirect to `127.0.0.1` / `localhost`, automatic renewal.
- `http.rs`: WinHTTP (system proxy, Windows certificate store, integrated Kerberos/NTLM).
- `secrets.rs`: DPAPI (`CryptProtectData`, user scope, application-specific entropy).
- `superviseur.rs`: one task per account and folder, progressive retry after an error (5 s to 5 min; 15 min to 1 h after a sign-in refusal).
- `win\alerte.rs`, `win\resident.rs`, `win\icone.rs`, `win\voix.rs`: Windows interface.

## D. Security in detail

- **Least privilege**: runs without administrator rights (`asInvoker`), writes only to the user profile.
- **Minimal data**: the IMAP request is `UID FETCH n:* (UID BODY.PEEK[HEADER.FIELDS (FROM)])`; `PEEK` guarantees no "seen" flag is set. EWS only asks for `item:DateTimeReceived` and `message:From`.
- **Transport encryption**: TLS 1.2/1.3 (rustls) with full certificate and name checks; authorities from the Windows store accepted (including the organisation's internal authority). No option to ignore a certificate.
- **Secrets**: user-scope DPAPI; plain-text copies wiped from memory after use (`zeroize`); no secret in the settings file, log or error messages.
- **Lock-out protection**: after a sign-in refusal, the next attempt is only 15 min later, then 30 min, then 1 h.
- **OAuth2**: PKCE and checked `state` parameter; listens only on the loopback address; access token kept in memory only.
- **Display**: control characters removed from sender names, length limited; no HTML interpretation.
- **Log**: 1 MB maximum, no sender or content.
- **No** telemetry. The only non-mail connections: the update check (`api.github.com`, `github.com`), which can be turned off (see "Automatic updates").

### Credential storage and use

- **Files**: `%APPDATA%\VeilleCourrier\secrets\<id>_mdp.bin` (password), `<id>_jeton.bin` (OAuth2 refresh token), `<id>_client.bin` (optional OAuth2 client secret). Atomic write (temporary file then rename). `config.toml` and exports hold no secret; files of deleted accounts are erased when the settings are saved.
- **Encryption**: `CryptProtectData` / `CryptUnprotectData` (DPAPI), **user** scope (not `CRYPTPROTECT_LOCAL_MACHINE`), `CRYPTPROTECT_UI_FORBIDDEN` flag, secondary entropy `VeilleCourrier/secrets/v1`. On Windows 10 and 11, DPAPI encrypts the blob with **AES-256** and **HMAC-SHA-512** integrity; the user's master key (`%APPDATA%\Microsoft\Protect\<SID>`) is derived from the sign-in password with PBKDF2 and rotated by Windows every 90 days. On a domain-joined PC, the domain controller keeps an encrypted backup of it.
- **What the entropy does, and does not do**: it stops other software from decrypting these blobs by accident by calling DPAPI without parameters; being public (the code is open), it is **not** a protection against malware.
- **Use**: decrypted on demand, right before the IMAP `LOGIN` (or the OAuth2 token exchange); the plain text lives in a `Zeroizing<String>` wiped when dropped; it is sent only inside the verified TLS tunnel, to the account's host. OAuth2 access tokens: in memory only. EWS "Windows session": Negotiate (Kerberos/NTLM) through WinHTTP, no secret stored.
- **Threat model**: protects against reading by another Windows account, against copying the profile or disk to another machine (without the Windows password) and against leaks through settings, exports, logs or screenshots. Does **not** protect against malicious code running under the same user account (a limit shared by every DPAPI vault, browsers included): since the credential type is imposed by the provider, the application only controls its storage and use; app passwords and OAuth2 tokens have the advantage of being revocable at the provider.
- **Erasing**: "Delete all stored secrets" button, question at uninstall. An administrative reset of the Windows password makes the blobs undecryptable (DPAPI behaviour): passwords must be entered again.

## E. Tests performed

- **31 unit tests**: header decoding (RFC 2047, Base64/Quoted-Printable, UTF-8, ISO-8859-1, Windows-1252), address forms, display modes, filters, time ranges crossing midnight, alert grouping, EWS response parsing (XML entities, SOAP errors), EWS item tracking, settings (TOML round trip, out-of-range values, BOM), PKCE and OAuth2 URLs, proxy and bypass rules, retry delays.
- **End-to-end test** against a real IMAP server (Dovecot, TLS): IDLE alert received in 0.5 s; encoded name correctly decoded; three simultaneous messages all reported; no message marked as read; polling and "Check now"; clean stop in under 5 s; wrong password reported without an immediate retry; certificate not matching the name refused.
- **Visual check**: the settings window was run and captured tab by tab, in both themes, to check alignment and overflow.
- **Static analysis**: Clippy without any warning, Windows x64 build checked.

## F. Known limits

- **Tuta**: neither IMAP nor API; only through forwarding (Business plan with a custom domain).
- **Exchange EWS**: Inbox only, by polling (no instant notification).
- **Authenticated proxy** not supported for IMAP; PAC script used only for EWS and OAuth2.
- **Screen sharing** (Teams, Zoom) is not detected by Windows: use Pause or a discreet display mode.
- The settings window uses graphics acceleration (DirectX 12, or WARP software rendering on virtual machines). If it cannot open, a message says so; `config.toml` can still be edited by hand.

## Troubleshooting the settings window

- `VeilleCourrier.exe --reglages` opens the window in a second process and watches it. If nothing shows up (graphics error, driver stuck for more than 20 s, driver crash), it retries with **software rendering** (Direct3D 12 WARP, then OpenGL). When that retry works, it is used directly from then on (file `%LOCALAPPDATA%\VeilleCourrier\rendu_logiciel`; delete it to go back to normal rendering).
- Every step is written to `%LOCALAPPDATA%\VeilleCourrier\journal.log`: graphics adapters found, adapter chosen, errors and exit codes.
- `VeilleCourrier.exe --diagnostic` shows and logs the graphics adapters seen by the application.
- `VeilleCourrier.exe --reglages --logiciel` forces software rendering.

## Automatic updates

- Check: `GET https://api.github.com/repos/laboseb/VeilleCourrier/releases/latest` (no GitHub account), 2 minutes after start-up then every 6 hours, through WinHTTP (proxy set in the General tab).
- Only the `…-setup.exe` file of a final Release is accepted, and only from `https://github.com/laboseb/VeilleCourrier/releases/download/`. Its size and SHA-256 fingerprint (published by GitHub in the Release) are checked after download and again after writing to disk; otherwise the file is deleted and nothing runs.
- Installation: `setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /RELANCER=1`; the resident releases its instance lock and exits, the installer replaces the executable, then restarts VeilleCourrier.
- Network flows to allow: `api.github.com`, `github.com` and `release-assets.githubusercontent.com` (HTTPS 443).
- Managed fleet: untick "Look for new versions" in the deployed settings (`[general] maj_verifier = false`).
- Command line: `VeilleCourrier.exe --maj` runs an interactive check.
