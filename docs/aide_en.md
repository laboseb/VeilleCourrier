# VeilleCourrier — help

VeilleCourrier watches your mailboxes (Gmail, Infomaniak, Orange, Outlook.com, Exchange, Yahoo…) and quietly tells you about each new message: a dot in the account's colour and the sender's name appear for a few seconds near the clock. Message content is never downloaded: to read it, open your usual mail application.

## 1. Getting started

- Install VeilleCourrier with its setup program (no administrator rights needed).
- On first start, the settings window opens: add one or more accounts, then click **Save**.
- The envelope icon appears in the notification area (near the clock). If Windows hides it, drag it from the "^" arrow to the taskbar to keep it visible.
- By default, VeilleCourrier starts with Windows (**General** tab).

## 2. The alert

The alert shows one block per account, the account with the most recent message at the top. A **horizontal line** separates the accounts. Each block shows:

- a **coloured dot** (the colour chosen for the account), with its letter inside so accounts can be told apart without relying on colour;
- the **account name**, then the **sender of the latest message** and its **time** of arrival;
- below, in smaller text, **up to 5 earlier unread messages** from that account, newest first, with their time, then "+ N more unread messages" if there are more.

The number of earlier messages (0 to 5) and the number of accounts shown are set in the **Display** tab.

What you can do:

- **Click an account** to open its mail and remove its block: the webmail, the program set in the account (for example Outlook) or, if nothing is set, the **Windows default mail app** (Thunderbird, Outlook…).
- **Pin** keeps the alert on screen until you close it.
- **✕** closes the alert.
- While the mouse is over the alert, the countdown is paused.
- **Read elsewhere**: as soon as a signalled message is read (or deleted, moved), however it is read (webmail, a program such as Outlook or Thunderbird, phone), it disappears from the alert, the side panel, the latest alerts and the tray dot. If other unread messages remain, the most recent moves to the top. For an hour after an alert, and while signalled messages remain unread, VeilleCourrier re-reads their state **at least every 30 seconds**, even if the server does not report a read made elsewhere; after that, at the account's normal pace. In instant mode (IDLE) it is often immediate. A message already read before it is detected triggers no alert.
- A **hollow dot** means an account has a problem (connection lost, sign-in refused). This is reported at most once an hour per account.

The alert never takes the focus: it does not interrupt what you are typing.

### Three alert styles (Display tab)

- **Card in a screen corner**: the card appears in the chosen corner and disappears by itself after the set time.
- **Floating window**: drag the card by its gold header; its position is remembered for the next alerts. The **Reset position** button brings it back to the chosen corner.
- **Discreet side panel**: a thin **midnight blue and gold strip** stays at the right or left edge of the screen. For each account with new mail, a **mark in its colour** appears on the strip, without hiding anything. Push the mouse against the edge: after the **opening delay** (500 ms by default, adjustable from 0 to 3 s), the panel opens and shows the new messages, or the latest received. It folds away as soon as the mouse leaves. Merely passing over it does not open it. Optionally, the panel can also open for a few seconds when mail arrives. The strip hides during full screen or a presentation.

### Size and theme

- **Content size (zoom)**: from 80 % to 250 %. The alert's text, dots and buttons grow together, for easier reading (older users, distant screens).
- **Theme**: "Midnight blue and gold", "Ivory and midnight blue" or "Same as Windows". It applies to the alert and to the settings window, immediately.
- The **Preview alert** button shows the result with the settings on screen, even before saving them.

## 3. The icon menu

Left-click the icon to show the latest reported messages. Right-click:

- **Show latest alerts**: the last 50 messages, kept in memory only.
- **Check now**: checks every account immediately.
- **Voice announcement**: turns the voice on or off in one click.
- **Pause**: 1 hour, or until 7 am tomorrow. During a pause nothing is shown or heard, but the icon still changes colour.
- **Settings…**, **Help**, **Check for updates** and **Quit**.

## 4. Adding an account

In the **Accounts** tab, click **Add account** and choose the provider: server, port, webmail address and a colour are filled in for you.

- **Name**: shown in the alert ("Personal Gmail", "Work mail"…).
- **User name**: usually the full email address.
- **Password**: an app password (see chapter 5). It is encrypted as soon as it is entered and never shown again.
- **Colour** and **letter** of the dot.
- **Watching**: *instant (IDLE)* when the server allows it (recommended), otherwise *polling* every N seconds.
- **Folders**: INBOX by default; you can add more (up to 5, separated by commas).
- **Open on click**: webmail address or program (for example `outlook.exe`). Left empty, the mail app set as default in Windows opens (Settings > Apps > Default apps).
- **Voice announcement**: the name spoken ("Gmail", "work mail"…).
- **Important / Ignore**: one pattern per line. `@example.com` means a domain, `name@example.com` an address, any other text part of the name or address. Tick **Only report important senders** to see only them.

The **Test** button checks the connection, sign-in and folders without changing anything.

## 5. App passwords (required)

Most providers now refuse your usual password in software other than their own. They ask for an **app password**: a password dedicated to one program, which you can delete at any time without changing your main password. It is safer: VeilleCourrier never knows your real password and can do nothing more than read the list of new messages.

### Gmail

- Turn on **2-Step Verification**: Google Account > Security > 2-Step Verification.
- Then open the page `myaccount.google.com/apppasswords` directly (the link is not always shown in the menus any more).
- Give it a name ("VeilleCourrier") and copy the 16-letter code shown.
- In VeilleCourrier: server `imap.gmail.com`, port 993, user name = full Gmail address, password = that code (spaces are accepted).
- In Gmail (Settings > Forwarding and POP/IMAP), check that IMAP access is enabled.

> **Google Workspace** accounts (work addresses hosted by Google): Google has not accepted any app password since May 2025. Use OAuth2 (chapter 6).

> Google revokes the app password if you change your account password: you then need to create a new one.

### Infomaniak

- The password to use is the one **created for the mail address** in the Infomaniak Manager (Mail Service > the address > Passwords), or from the Infomaniak Mail app. It is **not** your Infomaniak account password.
- If 2-step verification is on for your account, use an app password generated in the Manager.
- This password is shown only once: enter it in VeilleCourrier straight away.
- Server `mail.infomaniak.com`, port 993, user name = full address.

### Orange

- Sign in to the Orange customer area > **Personal info > Sign-in and security > Password for third-party mail software and apps**, then generate it.
- In the webmail security settings, check that **POP/IMAP access is allowed**.
- Server `imap.orange.fr`, port 993, user name = full Orange address.
- Once this password exists, it is the only one mail software can use: update it in your other mail programs too (Thunderbird…).

### Yahoo, iCloud and others

- **Yahoo**: Account security > Generate app password. Server `imap.mail.yahoo.com`.
- **iCloud**: account.apple.com > Sign-In and Security > App-Specific Passwords. Server `imap.mail.me.com`.
- **Free, SFR, La Poste**: IMAP access must be enabled in the subscriber area; use the mailbox password.
- **Nordnet**: server `imap.nordnet.fr`, port 993; user name = the part before `@nordnet.fr`, mailbox password.

## 6. OAuth2 (sign-in through the browser)

With OAuth2 you sign in in your browser, at the provider; VeilleCourrier receives a token limited to mail, without ever seeing your password. OAuth2 is **required for Outlook.com / Hotmail / Live** (Microsoft has refused every password over IMAP since September 2024) and for **Google Workspace**. It is optional for personal Gmail.

OAuth2 needs a one-time "application" registration at the provider, to get an **application (client) ID**.

### Outlook.com / Hotmail (Microsoft)

- Go to `entra.microsoft.com` (or the Azure portal) > **App registrations > New registration**. A free Azure account may be required if you do not yet have a Microsoft Entra directory.
- Name: VeilleCourrier. Account types: **Personal Microsoft accounts only** (or "any directory and personal accounts").
- Redirect URI: platform **Public client/native (mobile and desktop)**, value `http://localhost`.
- Under **Authentication**, set "Allow public client flows" to **Yes**.
- Under **API permissions**, add the delegated permission **IMAP.AccessAsUser.All** (Microsoft Graph) and `offline_access`.
- Copy the **Application (client) ID**.
- In VeilleCourrier: provider Outlook.com, sign-in OAuth2 Microsoft, paste the ID; tenant `consumers` for a personal account (`organizations` or the directory ID for a Microsoft 365 work account).
- Click **Sign in with the browser…**, accept the access: done.

### Google (Gmail, Google Workspace)

- At `console.cloud.google.com`, create a project.
- **APIs & Services > OAuth consent screen**: type *External* (or *Internal* for Workspace), add your address as a test user.
- **Credentials > Create credentials > OAuth client ID**, type **Desktop app**.
- Copy the **Client ID** and the **Client secret** into VeilleCourrier (the secret is encrypted like a password).
- Click **Sign in with the browser…**.

> Google project in "testing" mode: Google invalidates the tokens after 7 days and you must sign in again. For a personal Gmail account the app password is therefore more convenient. For Workspace, an *Internal* application does not have this limit.

## 7. On-premises Exchange (EWS)

- Choose **On-premises Exchange (EWS)** and enter the service URL, for example `https://mail.example.com/EWS/Exchange.asmx`.
- Sign-in **Windows session** (recommended): Kerberos or NTLM with your session; no password is stored. Otherwise **Password** with `DOMAIN\user` or the address.
- Only the **Inbox** is watched, by polling (60 s by default, 30 s minimum).
- Internal senders are shown by name (the internal Exchange address is not shown).

## 8. Tuta

Tuta (formerly Tutanota) encrypts messages end to end and offers **neither IMAP nor an API**: no third-party software can connect to it, VeilleCourrier included. There is a way only with a **Business** plan using a **custom domain**: Tuta support can turn on **automatic forwarding** to another address. Then add that other mailbox to VeilleCourrier with its own IMAP settings, name it "Tuta" and give it the colour you like. Note: forwarded messages are no longer end-to-end encrypted.

## 9. Privacy and security

- **What is read**: only the "From" header (sender) of new messages. Subject, content and attachments are never requested from the server.
- **Nothing is changed**: mailboxes are opened read-only, no message is marked as read.
- **Connections**: TLS required and certificate always checked (Windows store + public authorities). Unencrypted connections are refused.
- **Secrets**: passwords and tokens encrypted with **DPAPI**, tied to your Windows session on this PC (the same protection as Windows Credential Manager). They are never shown, nor written to the settings file or the log.
- **History**: in memory only, cleared when the program closes.
- **Log**: connection states and errors, never a sender.
- **Sender display mode** (Privacy tab): name and address, name only, initials or "New message". Handy in shared rooms or while sharing your screen.
- **"Delete all secrets" button**: erases every stored password and token.
- No telemetry: VeilleCourrier only contacts the mail servers you have entered and, for updates (can be turned off, see section 14), the project's GitHub site. No data about you is sent to GitHub.

### How your passwords are protected

The **type of credential** (mail password, app password, OAuth2 sign-in) is **imposed by your provider**, not by VeilleCourrier: section 5 says what each one requires. What VeilleCourrier is responsible for is how it **keeps** and **uses** that credential:

- **Where they are kept**: one small encrypted file per account, in `%APPDATA%\VeilleCourrier\secrets\`. The settings file (`config.toml`) holds none, and neither does an export.
- **How they are encrypted**: with **DPAPI**, the vault built into Windows (the same one used by Credential Manager, Edge and Chrome). Windows encrypts each secret with **AES-256**, with a **HMAC-SHA-512** integrity check, using a master key that is itself protected by **your Windows sign-in password**. VeilleCourrier never sees or stores that key.
- **As a result**: the file cannot be read by another user of the PC, and is useless if copied to another computer or a USB stick.
- **When they are used**: the password is decrypted in memory just before connecting, sent **only** to the account's server, **inside the encrypted TLS connection**, then wiped from memory. It never appears on screen (the field stays empty once saved), in the log or in error messages.
- **With OAuth2** (required by Outlook.com, among others): VeilleCourrier never knows your password; it only keeps a token, encrypted the same way, which you can revoke at any time at the provider. With Exchange and the Windows session, nothing is stored at all.
- **The limits, honestly**: as with any software that remembers a password, a malicious program running **inside your own Windows session** could ask Windows to decrypt it. What is up to you: lock your session when you step away (Windows + L) and keep an antivirus up to date. If your provider requires an app password, that is rather an advantage: it gives no access to your main account and can be revoked at the provider without changing your usual password.
- **Erasing**: the **Delete all stored secrets** button (Privacy tab) erases them in one go; uninstalling also offers to erase them. If an administrator resets your Windows password (rather than you changing it yourself), Windows can no longer decrypt them: just enter them again.

## 10. Quiet times

- **Full screen and presentations**: no alert while an application fills the screen or Windows is in presentation mode (on by default).
- **Time range**: for example from 20:00 to 07:30 (the range may cross midnight).
- **Pause** from the icon menu.
- Windows offers no reliable way to detect a Teams or Zoom screen share: use **Pause**, or the "Initials" or "Hidden" display mode.

During quiet times, messages stay in the history and the icon colour still changes.

## 11. Sound and voice announcement

- **Chime**: the Windows "Notification" sound.
- **Voice announcement**: "You have new mail on Gmail". The voice uses the interface language (French or English) if a matching voice is installed in Windows (Settings > Time & language > Speech).
- Each account can have its announcement turned on or off, and its own spoken name.
- The sender is never spoken.

## 12. Network and proxy

- **Direct**: connection without a proxy.
- **System proxy**: the one in the Windows Internet settings. For IMAP only a fixed proxy (`host:port`) can be used; a PAC script is only taken into account for EWS and OAuth2.
- **Manual**: HTTP proxy that accepts the CONNECT method to port 993. A proxy that requires authentication is not supported for IMAP.

## 13. Export and import

The **General** tab lets you export the settings (without any secret) to a `.toml` file, then import them on another PC. After an import, enter the passwords again or repeat the OAuth2 sign-in: DPAPI secrets cannot be transferred, by design.

## 14. Updates

In the **General** tab, VeilleCourrier looks for new versions on GitHub at start-up and then every 6 hours. By default a new version is **installed automatically**: it is downloaded, its SHA-256 fingerprint is compared with the one published by GitHub, then it installs and VeilleCourrier restarts by itself within seconds. Your accounts and passwords are kept.

- Untick **Install them automatically** to be asked about each new version.
- The General tab shows the **installed version**. **Check now** asks GitHub and shows the answer right below: "You have the latest version", or "Version X is available" with an **Install** button (installation happens as soon as you close the settings window).
- **See all versions on GitHub** opens the releases page in your browser (notes for each version, files to download).
- In the icon menu, **Check for updates** does the same check; its answer appears in front of other windows.
- Only the project's official Releases are accepted; a file that does not match the published fingerprint is never run.

## 15. Troubleshooting

- **"sign-in refused"**: wrong, revoked or missing app password; IMAP access disabled at the provider. After a refusal, VeilleCourrier waits 15 minutes before trying again (then 30 min, then 1 h) so that your account is not locked. "Check now" forces a new attempt.
- **"OAuth2 token refused" / "reconnect the account"**: repeat **Sign in with the browser…**.
- **"TLS negotiation… certificate checked"**: the server certificate is not trusted (internal server with a self-signed certificate, TLS inspection by the proxy). Install the certificate authority in the Windows store.
- **"connection timed out"**: network or firewall; outgoing port 993 must be open to the IMAP server.
- **"the proxy requires authentication (407)"**: ask for a bypass for the IMAP server, or use direct mode.
- **EWS "access refused (HTTP 401)"**: check the URL and the sign-in mode; with the Windows session, the PC must be in the domain.
- **No alert although messages arrive**: check the pause, the quiet time range, full-screen mode and the "Ignore" / "important only" lists.
- The **log** (button in the General tab) gives error details.

## 16. Files

- Settings: `%APPDATA%\VeilleCourrier\config.toml` (no secret).
- Encrypted secrets: `%APPDATA%\VeilleCourrier\secrets\`.
- Log: `%LOCALAPPDATA%\VeilleCourrier\journal.log` (1 MB maximum).
- Automatic start: "VeilleCourrier" value in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

Uninstalling removes the program and the automatic start; your settings are kept unless you delete them.
