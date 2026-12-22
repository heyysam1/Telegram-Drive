<div align="center">

<img src="Docs/assets/logo.png" alt="Tele Stash logo" width="92">

# Tele Stash

> Tele Stash is a modified fork of [Telegram Drive](https://github.com/caamer20/Telegram-Drive), originally created by Cameron Amer ([caamer20](https://github.com/caamer20)). This fork is maintained by Sami: it is renamed, uses a different logo, and removes the ads. All original credit belongs to the upstream author. Licensed under GPL-3.0, same as the original; see [LICENSE](LICENSE).

### A local-first file workspace powered by your own Telegram account

Organize, transfer, preview, stream, sync, and share the files you keep in Saved Messages and Telegram channels—on Windows, macOS, Linux, Android, and Google TV.

[![Latest release](https://img.shields.io/github/v/release/heyysam1/Telegram-Drive?display_name=tag&sort=semver)](https://github.com/heyysam1/Telegram-Drive/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android-blue)](https://github.com/heyysam1/Telegram-Drive/releases)
[![GitHub Downloads (all assets, all releases)](https://img.shields.io/github/downloads/heyysam1/Telegram-Drive/total?style=flat)](https://github.com/heyysam1/Telegram-Drive/releases)
[![Release](https://github.com/heyysam1/Telegram-Drive/actions/workflows/release.yml/badge.svg)](https://github.com/heyysam1/Telegram-Drive/actions/workflows/release.yml)

[Latest release](https://github.com/heyysam1/Telegram-Drive/releases/latest) · [Changelog](CHANGELOG.md) · [Code Signing Policy](Docs/CODE_SIGNING.md)

</div>

![Tele Stash desktop dashboard](Docs/assets/dashboard.webp)

Tele Stash turns Telegram's familiar file storage into a focused, desktop-style workspace. The app connects directly to Telegram with credentials you provide; it does not run a separate file-storage or relay service. Every application feature is available without payment.

> [!IMPORTANT]
> Tele Stash is an independent project and is not affiliated with Telegram FZ-LLC. Telegram provides unlimited cloud storage with no fixed total storage quota, subject to Telegram’s account, service, and rate limits. Tele Stash caps each stored object at 2 GB. Desktop 4.6.0 introduced [TDMP1 splitting](Docs/TDMP1_FORMAT.md) for larger manual uploads. Earlier builds and Folder Sync retain the per-file limit. Keep an independent backup of important files.

## New here? Ask an AI to explain and set it up for you

Click your AI below. It opens with a ready-made prompt that explains Tele Stash and guides you through setup, one step at a time.

[![Ask ChatGPT](https://img.shields.io/badge/Ask%20ChatGPT-10A37F?style=for-the-badge&logo=openai&logoColor=white)](https://chatgpt.com/?q=Repository%3A%20https%3A//github.com/heyysam1/Telegram-Drive%0A%0AOpen%20and%20scan%20that%20GitHub%20repository%20first%20%28README.md%2C%20LICENSE%20and%20the%20docs%29.%20You%20are%20my%20setup%20guide%20for%20Tele%20Stash.%20If%20you%20cannot%20open%20the%20link%2C%20say%20so%20and%20ask%20me%20to%20paste%20the%20README%20instead%20of%20guessing.%0AExplain%20in%20simple%20words%20what%20Tele%20Stash%20is%2C%20what%20it%20does%2C%20and%20its%20current%20status.%20Never%20invent%20download%20links%20or%20steps%20that%20are%20not%20in%20the%20repo.%0AThen%20ask%20my%20operating%20system%20%28Windows%2C%20macOS%2C%20Linux%20or%20Android%29%2C%20whether%20I%20have%20a%20Telegram%20account%2C%20and%20my%20experience%20level.%20Guide%20me%20step%20by%20step%2C%20one%20step%20at%20a%20time%2C%20waiting%20for%20me%20to%20confirm%20each%20step%20before%20the%20next.%20Include%20the%20one-time%20Telegram%20API%20setup%20from%20the%20README%20%28my.telegram.org%29%20when%20we%20reach%20first%20login.%0ANever%20ask%20me%20for%20my%20API%20hash%2C%20Telegram%20login%20code%2C%20cloud%20password%2C%20passphrase%20or%20recovery%20material%3B%20secrets%20go%20only%20into%20the%20app%20itself%20or%20my.telegram.org.%0AStart%20now%3A%20explain%20the%20project%20briefly%2C%20then%20ask%20my%20operating%20system.) [![Ask Claude](https://img.shields.io/badge/Ask%20Claude-D97757?style=for-the-badge&logo=claude&logoColor=white)](https://claude.ai/new?q=Repository%3A%20https%3A//github.com/heyysam1/Telegram-Drive%0A%0AOpen%20and%20scan%20that%20GitHub%20repository%20first%20%28README.md%2C%20LICENSE%20and%20the%20docs%29.%20You%20are%20my%20setup%20guide%20for%20Tele%20Stash.%20If%20you%20cannot%20open%20the%20link%2C%20say%20so%20and%20ask%20me%20to%20paste%20the%20README%20instead%20of%20guessing.%0AExplain%20in%20simple%20words%20what%20Tele%20Stash%20is%2C%20what%20it%20does%2C%20and%20its%20current%20status.%20Never%20invent%20download%20links%20or%20steps%20that%20are%20not%20in%20the%20repo.%0AThen%20ask%20my%20operating%20system%20%28Windows%2C%20macOS%2C%20Linux%20or%20Android%29%2C%20whether%20I%20have%20a%20Telegram%20account%2C%20and%20my%20experience%20level.%20Guide%20me%20step%20by%20step%2C%20one%20step%20at%20a%20time%2C%20waiting%20for%20me%20to%20confirm%20each%20step%20before%20the%20next.%20Include%20the%20one-time%20Telegram%20API%20setup%20from%20the%20README%20%28my.telegram.org%29%20when%20we%20reach%20first%20login.%0ANever%20ask%20me%20for%20my%20API%20hash%2C%20Telegram%20login%20code%2C%20cloud%20password%2C%20passphrase%20or%20recovery%20material%3B%20secrets%20go%20only%20into%20the%20app%20itself%20or%20my.telegram.org.%0AStart%20now%3A%20explain%20the%20project%20briefly%2C%20then%20ask%20my%20operating%20system.) [![Ask Perplexity](https://img.shields.io/badge/Ask%20Perplexity-20808D?style=for-the-badge&logo=perplexity&logoColor=white)](https://www.perplexity.ai/search/new?q=Repository%3A%20https%3A//github.com/heyysam1/Telegram-Drive%0A%0AOpen%20and%20scan%20that%20GitHub%20repository%20first%20%28README.md%2C%20LICENSE%20and%20the%20docs%29.%20You%20are%20my%20setup%20guide%20for%20Tele%20Stash.%20If%20you%20cannot%20open%20the%20link%2C%20say%20so%20and%20ask%20me%20to%20paste%20the%20README%20instead%20of%20guessing.%0AExplain%20in%20simple%20words%20what%20Tele%20Stash%20is%2C%20what%20it%20does%2C%20and%20its%20current%20status.%20Never%20invent%20download%20links%20or%20steps%20that%20are%20not%20in%20the%20repo.%0AThen%20ask%20my%20operating%20system%20%28Windows%2C%20macOS%2C%20Linux%20or%20Android%29%2C%20whether%20I%20have%20a%20Telegram%20account%2C%20and%20my%20experience%20level.%20Guide%20me%20step%20by%20step%2C%20one%20step%20at%20a%20time%2C%20waiting%20for%20me%20to%20confirm%20each%20step%20before%20the%20next.%20Include%20the%20one-time%20Telegram%20API%20setup%20from%20the%20README%20%28my.telegram.org%29%20when%20we%20reach%20first%20login.%0ANever%20ask%20me%20for%20my%20API%20hash%2C%20Telegram%20login%20code%2C%20cloud%20password%2C%20passphrase%20or%20recovery%20material%3B%20secrets%20go%20only%20into%20the%20app%20itself%20or%20my.telegram.org.%0AStart%20now%3A%20explain%20the%20project%20briefly%2C%20then%20ask%20my%20operating%20system.) [![Ask Grok](https://img.shields.io/badge/Ask%20Grok-000000?style=for-the-badge&logo=x&logoColor=white)](https://grok.com/?q=Repository%3A%20https%3A//github.com/heyysam1/Telegram-Drive%0A%0AOpen%20and%20scan%20that%20GitHub%20repository%20first%20%28README.md%2C%20LICENSE%20and%20the%20docs%29.%20You%20are%20my%20setup%20guide%20for%20Tele%20Stash.%20If%20you%20cannot%20open%20the%20link%2C%20say%20so%20and%20ask%20me%20to%20paste%20the%20README%20instead%20of%20guessing.%0AExplain%20in%20simple%20words%20what%20Tele%20Stash%20is%2C%20what%20it%20does%2C%20and%20its%20current%20status.%20Never%20invent%20download%20links%20or%20steps%20that%20are%20not%20in%20the%20repo.%0AThen%20ask%20my%20operating%20system%20%28Windows%2C%20macOS%2C%20Linux%20or%20Android%29%2C%20whether%20I%20have%20a%20Telegram%20account%2C%20and%20my%20experience%20level.%20Guide%20me%20step%20by%20step%2C%20one%20step%20at%20a%20time%2C%20waiting%20for%20me%20to%20confirm%20each%20step%20before%20the%20next.%20Include%20the%20one-time%20Telegram%20API%20setup%20from%20the%20README%20%28my.telegram.org%29%20when%20we%20reach%20first%20login.%0ANever%20ask%20me%20for%20my%20API%20hash%2C%20Telegram%20login%20code%2C%20cloud%20password%2C%20passphrase%20or%20recovery%20material%3B%20secrets%20go%20only%20into%20the%20app%20itself%20or%20my.telegram.org.%0AStart%20now%3A%20explain%20the%20project%20briefly%2C%20then%20ask%20my%20operating%20system.) [![Ask Google AI Studio](https://img.shields.io/badge/Ask%20Google%20AI%20Studio-4285F4?style=for-the-badge&logo=googlegemini&logoColor=white)](https://aistudio.google.com/prompts/new_chat?prompt=Repository%3A%20https%3A//github.com/heyysam1/Telegram-Drive%0A%0AOpen%20and%20scan%20that%20GitHub%20repository%20first%20%28README.md%2C%20LICENSE%20and%20the%20docs%29.%20You%20are%20my%20setup%20guide%20for%20Tele%20Stash.%20If%20you%20cannot%20open%20the%20link%2C%20say%20so%20and%20ask%20me%20to%20paste%20the%20README%20instead%20of%20guessing.%0AExplain%20in%20simple%20words%20what%20Tele%20Stash%20is%2C%20what%20it%20does%2C%20and%20its%20current%20status.%20Never%20invent%20download%20links%20or%20steps%20that%20are%20not%20in%20the%20repo.%0AThen%20ask%20my%20operating%20system%20%28Windows%2C%20macOS%2C%20Linux%20or%20Android%29%2C%20whether%20I%20have%20a%20Telegram%20account%2C%20and%20my%20experience%20level.%20Guide%20me%20step%20by%20step%2C%20one%20step%20at%20a%20time%2C%20waiting%20for%20me%20to%20confirm%20each%20step%20before%20the%20next.%20Include%20the%20one-time%20Telegram%20API%20setup%20from%20the%20README%20%28my.telegram.org%29%20when%20we%20reach%20first%20login.%0ANever%20ask%20me%20for%20my%20API%20hash%2C%20Telegram%20login%20code%2C%20cloud%20password%2C%20passphrase%20or%20recovery%20material%3B%20secrets%20go%20only%20into%20the%20app%20itself%20or%20my.telegram.org.%0AStart%20now%3A%20explain%20the%20project%20briefly%2C%20then%20ask%20my%20operating%20system.)

### Others: copy this prompt

> [!TIP]
> You do not need to edit this prompt. Copy it as it is and paste it into any AI.

1. Click the **copy button** at the top-right corner of the box below.
2. Paste it into your AI chat and press send.

```text
Repository: https://github.com/heyysam1/Telegram-Drive

Open and scan that GitHub repository first (README.md, LICENSE and the docs). You are my setup guide for Tele Stash. If you cannot open the link, say so and ask me to paste the README instead of guessing.
Explain in simple words what Tele Stash is, what it does, and its current status. Never invent download links or steps that are not in the repo.
Then ask my operating system (Windows, macOS, Linux or Android), whether I have a Telegram account, and my experience level. Guide me step by step, one step at a time, waiting for me to confirm each step before the next. Include the one-time Telegram API setup from the README (my.telegram.org) when we reach first login.
Never ask me for my API hash, Telegram login code, cloud password, passphrase or recovery material; secrets go only into the app itself or my.telegram.org.
Start now: explain the project briefly, then ask my operating system.
```

## Contents

- [Ask an AI for setup help](#new-here-ask-an-ai-to-explain-and-set-it-up-for-you)
- [Download and install](#download-and-install)
- [API setup](#api-setup-first-login)
- [First-time setup](#first-time-setup)
- [Features](#features)
- [Screenshots](#screenshots)
- [Folder Sync](#folder-sync-desktop)
- [Encryption](#optional-client-side-encryption-beta-format-frozen)
- [Privacy and security](#privacy-and-security)
- [Android and Google TV](#android-and-google-tv-signed-apk)
- [Documentation](#documentation)
- [Build from source](#build-from-source)

## At a glance

| | |
| --- | --- |
| **Platforms** | Windows, macOS Intel, macOS Apple Silicon, Linux, Android, and Google TV |
| **Storage model** | Saved Messages is the home location; Telegram channels can be presented as folders |
| **Transfers** | Files, folders, drag and drop, remote URLs, durable queues, background operation, and retry controls |
| **Media** | Image preview, PDF viewing, audio playback, video streaming, thumbnails, and archive tools |
| **Desktop integrations** | Folder Sync, local REST API, WebDAV, local share links, tray controls, and native notifications |
| **Privacy** | Local configuration and caches, opt-in crash reporting, loopback-only local servers, and no separate file relay |
| **Languages** | 24 selectable locales plus automatic system-language selection |
| **Price** | Completely free, with every feature included and no ads |

## Download and install

[Latest stable desktop release](https://github.com/heyysam1/Telegram-Drive/releases/latest) opens the published GitHub release. Choose the asset for your platform below. This source tree targets desktop **4.7.1** and may be ahead of the published installers. Android / Google TV **4.1.3** ships separately.

| Platform | Download | Notes |
| --- | --- | --- |
| **Windows x64** | Windows installer (`_x64-setup.exe`) | Includes the required Microsoft Visual C++ runtime setup |
| **macOS — Apple Silicon** | Apple Silicon disk image (`_aarch64.dmg`) | For M-series Macs |
| **macOS — Intel** | Intel disk image (`_x64.dmg`) | For Intel-based Macs |
| **Linux x64** | AppImage, Debian (`.deb`), RPM (`.rpm`) or Arch (`.pkg.tar.zst`) | Choose your distribution. Arch updates remain managed by pacman. |
| **Android phones and tablets** | [Releases page](https://github.com/heyysam1/Telegram-Drive/releases) | Android 7.0 or newer; supports ARM64, ARMv7, x86, and x86_64 |
| **Android TV / Google TV** | [Releases page](https://github.com/heyysam1/Telegram-Drive/releases) | The same universal package includes the TV launcher and remote navigation |

The new desktop workspace adds collections, saved searches, a media timeline, Continue Watching, offline trip packs, transfer activity, storage controls, cleanup, and sync previews. Android 4.1.3 is available for phones, tablets, and TV. Install the signed APK over your existing app to preserve its data.

Desktop release assets also include updater/signature sidecars where applicable. Download installers only from this repository's GitHub Releases page. See the [Linux packaging and rendering guide](Docs/LINUX_PACKAGING.md) for Arch installation, updater ownership, diagnostics, and AppImage safe mode.

## API setup (first login)

Tele Stash needs your own Telegram API ID and API hash. This is a one-time setup. You do not need to do it again on the same device.

### Step 1: Get your API ID and API hash

1. Open [my.telegram.org](https://my.telegram.org) in your browser.
2. Type your phone number with the country code (for example, `+880...` for Bangladesh), then click **Next**.
3. Telegram will send a confirmation code to your Telegram app. Type that code on the website and click **Sign In**.
4. Click **API development tools**.
5. If you have not created an app before, fill in the form:
   - **App title:** any name you like, for example `Tele Stash`
   - **Short name:** any short name with letters only, for example `telestash`
   - **Platform:** choose **Desktop**
   - The other fields can stay empty.
6. Click **Create application**.
7. The page will show your **App api_id** (a number) and **App api_hash** (a long text). Keep this page open.

> If you already created an app before, just open **API development tools** again. Your existing `api_id` and `api_hash` will be shown there. You do not need to create a new one.

### Step 2: Paste them into Tele Stash

1. Open Tele Stash. The login screen will ask for the API ID and API hash.
2. Copy the **api_id** from the website and paste it into the **API ID** field in the app.
3. Copy the **api_hash** from the website and paste it into the **API Hash** field in the app.
4. Click **Continue** (or **Save**).

### Step 3: Log in with your phone number

1. Type your phone number with the country code (for example, `+880...`).
2. Click **Send Code** (or **Continue**).
3. Telegram will send a login code to your Telegram app on your phone.
4. Type that code in Tele Stash.
5. If your Telegram account has a cloud password (two-step verification), type that password too.

That is all. After this first login, Tele Stash remembers your session, so you will not need the API ID, API hash, or login code again unless you log out.

> [!WARNING]
> Your API hash and login codes are secret. Never share them with anyone, and do not paste them into issues, logs, screenshots, or support messages. Anyone who has them can try to access your Telegram account.

## First-time setup

After logging in:

1. Open **Saved Messages**, or select or create a Telegram channel to use as your main folder.
2. If you do not want to use Saved Messages, create one private channel and keep all your files there. You can make folders inside it.

> [!WARNING]
> Treat session data, encryption credentials, REST keys, and WebDAV links as secrets too. Do not paste them into issues, logs, screenshots, or support messages.

## How it works

Tele Stash uses Telegram's MTProto API for authentication and file operations:

- **Saved Messages** appears as the main personal storage location.
- Telegram **channels** created or selected by the app can appear as folders.
- Transfers move directly between the application and Telegram.
- Desktop metadata, settings, queues, sync state, thumbnails, and preview caches stay on the local device.
- Standard uploads are stored in Telegram in their normal form. Optional TDENC2 uploads are encrypted locally before transfer.

The application caps a Telegram object at exactly **2,000,000,000 bytes**. Encrypted files need additional envelope space, so their maximum original plaintext size is slightly lower.

## Features

### File management and organization

- Grid and list views with virtualized rendering for large folders.
- Adjustable file-card sizing from **50% to 200%**.
- Filename search, persistent sorting, multi-select, range selection, and bulk actions.
- Upload, download, rename, copy, move, and delete workflows where Telegram permits them.
- Drag-and-drop uploads and internal drag-and-drop organization.
- Folder creation, rename, deletion, visibility controls, and custom local folder groups.
- Whole-folder uploads with optional ZIP creation before transfer.
- Remote URL uploads with progress, cancellation, retries, redirects, bounded size checks, and resumable ranges when supported by the source server.
- Duplicate-file, empty-folder, media-metadata, and storage-insight tools through the local REST API.

### Reliable transfers and desktop operation

- Durable desktop upload and download queues that recover across window and application restarts.
- Independent upload/download concurrency controls, bandwidth controls, pause, resume, retry, cancel, cooldown, network-waiting, and vault-unlock states.
- In desktop Preferences, enable **Strict upload order** to publish queued uploads one at a time in their original order. During a network interruption or Telegram cooldown, later uploads wait. Resume or retry the first blocked upload, or cancel or remove it to let the next one proceed. Downloads have their own concurrency limit. Existing uploads already in flight finish before the ordered queue starts.
- Background operation from the system tray while transfers are active.
- Native transfer notifications for completion, failure, pause, and attention-required states, with per-category controls.
- Suspend, resume, network-recovery, and Telegram flood-wait handling.
- Verified downloads written through private temporary files and atomically published to their destination.
- A versioned local desktop file inventory so previously scanned folders appear while Telegram reconciliation continues.

### Viewing, playback, and archives

- Lazy-loaded thumbnails and bounded memory/disk preview caches.
- Desktop HEIC/HEIF still images use bounded JPEG display renditions in previews, gallery/slideshow and offline viewing. macOS tries `/usr/bin/sips` first; other desktops need user-installed FFmpeg 8.1 or newer. External opening and downloads keep the original. See [HEIC preview limits](Docs/HEIC_PREVIEW.md).
- A desktop image viewer with zoom, pan, fit-to-window, actual-size, wheel, double-click, and keyboard navigation controls.
- Built-in PDF viewer and audio player.
- Video playback with seeking, HLS/fMP4 streaming, remuxing/transcoding fallbacks, and cache recovery for supported plaintext media.
- Desktop MP4/M4V/MOV uploads in Media mode attach a locally generated JPEG preview and video dimensions/duration. Windows uses its native media decoder first; macOS/Linux need FFmpeg. If decoding is unavailable, choose File mode. Original video bytes are preserved; immediate streaming requires early MP4 metadata.
- Native Android playback with system media controls, resume, subtitle/audio-track selection, playback speed, and Picture-in-Picture where supported.
- Browse and extract ZIP and 7z archives, including extraction back into Tele Stash where supported. Download RAR and TAR archives or open them in an external app.
- Offline preview-cache controls for recently viewed standard files.
- Recorded plain previews, thumbnails and ready offline copies from 3.9.x retain external opening after an update. The first open verifies and registers each private cache file; arbitrary files and edited copies remain refused.

Some media depends on operating-system codec support or FFmpeg. Supported protected audio, video, and PDF content can use authenticated local byte-range streaming while the vault is unlocked, without publishing a persistent plaintext copy. See [encrypted-file limitations](#current-encrypted-file-limitations).

### Sharing and local integrations

- Password-protected local download links with optional expiration, listing, and revocation.
- Native Telegram message links for files in public channels.
- An opt-in desktop REST API for programmatic file, folder, bulk, storage, thumbnail, and media operations.
- Opt-in desktop WebDAV access for mounting Tele Stash in compatible file managers.
- Optional, passphrase-encrypted settings backup through the user's own Telegram Saved Messages. Credentials, API/WebDAV keys, proxy details, and file data are excluded.

> [!NOTE]
> REST, WebDAV, and Tele Stash share links are served by the running desktop application. They are not hosted public internet links. Keep the app open, do not forward its local ports, and protect every generated password, key, and capability URL.

### Personalization, language, and network controls

- System, light, dark, and default appearance preferences.
- Built-in theme presets and a custom-theme editor.
- Reduced-motion and interface-performance preferences.
- 24 selectable production locales with locale-aware dates, numbers, file sizes, and transfer rates.
- Right-to-left document direction and bidirectional-text protections for Arabic, Persian, and Urdu.
- SOCKS5 and HTTP/HTTPS proxy routing with proxy credentials stored in the operating system's secure credential manager.
- Configurable VPN-oriented timeouts, retries, keep-alive behavior, polling, bandwidth, transfer chunk size, and archive limits.
- Signed desktop updates on supported self-updating packages; pacman-managed Arch installs open the verified release for package-manager updates.
- Android share-sheet intake, foreground transfers, and native downloaded-file publication.

## Screenshots

Screenshots show representative workflows; small details may change between releases.

### Desktop

| Folder and list management | Video playback |
| --- | --- |
| ![Tele Stash desktop folder list](Docs/assets/folders.webp) | ![Tele Stash desktop video player](Docs/assets/video.webp) |

### Android

| Files | Transfer queue |
| --- | --- |
| ![Tele Stash Android file list](Docs/assets/android-folders.webp) | ![Tele Stash Android transfer queue](Docs/assets/android-transfers.webp) |

Additional desktop and mobile captures are available in the [`screenshots`](screenshots/) directory.

## Folder Sync (desktop)

Folder Sync is an opt-in, bidirectional mapping between a local directory and one Telegram channel on Windows, macOS, or Linux. It compares three states—the current local tree, the current remote tree, and the last successfully synced tree—before changing either side.

Safety behavior includes:

- Explicit conflicts instead of silent overwrites when local and remote versions both change.
- **Keep Local**, **Keep Remote**, and **Keep Both** conflict choices.
- A greater-than-50% mass-deletion guard.
- Atomic temporary-file downloads and exact transfer-size checks.
- Protection against nested mappings, duplicate remote paths, reserved temporary names, incomplete remote scans, and platform-incompatible filenames.
- Vault-aware queue pauses for encrypted mappings.
- A 50,000 file-bearing-message safety ceiling per mapped channel.

Folder Sync is disabled until enabled in **Settings → Folder Sync**. Read the [Folder Sync guide](SYNC_GUIDE.md) before mapping an important directory, and keep a separate tested backup.

## Optional client-side encryption (beta, format frozen)

See the [frozen format specification](Docs/TDENC2_FORMAT.md) and [recovery drill](Docs/ENCRYPTION_RECOVERY_DRILL.md).

Tele Stash includes opt-in encrypted transfers using the versioned **TDENC2** envelope. Standard uploads remain the default. Encryption can be selected as a default for future uploads or chosen for an individual upload.

| Mode | Protection | Required to unlock |
| --- | --- | --- |
| **Standard** | Existing plaintext Telegram upload | Nothing |
| **Vault** | Encrypts with a key held in the local encrypted vault | Unlocked vault |
| **File passphrase** | Adds a passphrase slot to the individual file | File passphrase |
| **Vault + file passphrase** | Adds both vault and per-file passphrase access | Any supported valid slot |

The implementation provides streaming XChaCha20-Poly1305 encryption before upload, authenticated streaming downloads, optional protection of the original filename and MIME type, vault auto-lock controls, recovery-bundle export/import, per-file state badges, and encryption-aware transfer queues.

> [!CAUTION]
> **Tele Stash cannot recover, reset, or reconstruct a lost vault passphrase, file passphrase, encryption key, or unusable recovery bundle.** Protect and test your recovery material and keep an independent backup of important files. Lost credentials or damaged recovery material can make encrypted data permanently unrecoverable.

The encryption design and implementation have **not received an independent security audit**. Use isolated test data first. This frozen-format beta is not a substitute for a tested backup strategy.

### Current encrypted-file limitations

The following operations fail closed for encrypted objects while retaining their normal behavior for standard files:

- In-app encrypted image and archive previews.
- Encrypted thumbnails, HLS/fMP4 remuxing, and transcoding.
- Local plaintext share links and REST plaintext access.
- WebDAV overwrite, rename, move, copy, delete and multipart reads.
- Remote rename of encrypted Telegram media.
- Plaintext-to-encrypted migration, decrypt-in-place migration, rekey/slot-management UI, and full format migration.

On desktop, [WebDAV protected reads](WEBDAV_GUIDE.md#reading-protected-files) are off by default. If you enable **Read protected files while unlocked**, a local client with the private link can read names and plaintext for single-document files the active vault can authenticate. Locking the vault or switching accounts revokes open reads. Your client may keep copies it already received. Use the desktop app for multipart files.

TDENC2-protected audio, video, and PDF content can stream in supported in-app viewers while the vault is unlocked. The session-scoped credential is revoked when the vault locks, and the app does not publish a persistent plaintext copy. Download and authenticate other encrypted files before opening them in another application.

## Privacy and security

- The Telegram API ID and application state are stored locally. The API hash is kept separately in the desktop operating-system credential manager or Android Keystore; legacy plaintext values are removed only after secure migration succeeds.
- Telegram session data, settings, transfer state, sync metadata, encryption registry data, and vault material are stored locally in the application's data directories.
- Standard uploads send ordinary file content to Telegram. TDENC2 uploads send ciphertext, although Telegram can still observe transport/account metadata such as ciphertext size, time, account, and destination channel.
- The project does not operate a separate file-relay service.
- Crash reporting is disabled by default and requires explicit consent. Reports exclude file names, paths, contents, messages, Telegram identifiers, credentials, phone numbers, and user-entered values.
- The REST API and WebDAV server are disabled by default and bind only to `127.0.0.1`.
- The REST API stores only a hash of its generated key; the plaintext key is shown once.
- WebDAV capability links are shown once and can be revoked by regeneration.
- Proxy credentials use the operating system's secure credential manager.

Read the complete [Privacy Policy](PRIVACY.md), [WebDAV guide](WEBDAV_GUIDE.md), and [REST API reference](REST_API_Documentation.md).

## Languages

Tele Stash supports a **System** language preference and these 24 selectable locales:

| | | | |
| --- | --- | --- | --- |
| English | Spanish | Russian | Ukrainian |
| Polish | Persian | Urdu | Malay |
| Simplified Chinese | Traditional Chinese | French | Italian |
| Arabic | Brazilian Portuguese | German | Hindi |
| Bengali (Bangladesh) | Indonesian | Filipino (Philippines) | Turkish |
| Thai (Thailand) | Japanese | Korean | Vietnamese |

Locale selection and formatting are production-supported. Authentication, encryption and visible data arrays use canonical translations, and the eleven large locales have zero copied-English findings. Mobile follow-up changes remain local under the owner’s pre-commit hook. Noncritical English copy and full native-language, legal-copy, RTL, long-string, CJK and device review remain outstanding; see [the measured locale review](Docs/LOCALIZATION_BUDGET_REVIEW.md).


## Android and Google TV (signed APK)

The Android build is currently distributed separately from the desktop release as a signed sideload release. It is not available through Google Play.

1. Open the [Releases page](https://github.com/heyysam1/Telegram-Drive/releases).
2. Download the signed universal Android APK listed in the Android release, if one is published there.
3. On Android, allow **Install unknown apps** for the browser or file manager you used.
4. Open the APK and choose **Install**.
5. Enter your own Telegram API ID and API hash on first launch.

Android requirements and notes:

- Android 7.0 / API 24 or newer.
- One signed APK supports phones, tablets, Android TV, and Google TV.
- Google TV users can transfer the APK to the television or install it with ADB:

  ```bash
  adb install -r Tele-Stash-android-universal.apk
  ```

- Android validates the package signature during installation. Future compatible updates must use the same signing identity.
- Release maintainers should follow the [Android and Google TV release runbook](Docs/ANDROID_SIDELOAD_RELEASE.md).

## Local REST API and WebDAV

Both integrations are desktop-only, disabled by default, and loopback-only.

| Integration | Default address | Authentication | Access |
| --- | --- | --- | --- |
| **REST API** | `http://127.0.0.1:8550/api/v1` | `X-API-Key` header | File/folder operations, bulk actions, storage data, thumbnails, and media metadata |
| **WebDAV** | `http://127.0.0.1:8551/dav/<private-token>/` | One-time capability URL | Read-only by default; writes require explicit opt-in |

Do not expose these ports to a LAN or the internet. See the [REST API endpoint reference](REST_API_Documentation.md) and [WebDAV guide](WEBDAV_GUIDE.md) for setup, security behavior, examples, and limitations.

## Documentation

### User documentation

| Document | Purpose |
| --- | --- |
| [Changelog](CHANGELOG.md) | Release notes, compatibility information, and upgrade history |
| [Privacy Policy](PRIVACY.md) | Local data, Telegram data flow, crash reporting and sharing |
| [Verified file exports](Docs/VERIFIED_FILE_EXPORTS.md) | Keep a local copy and recover it before signing in |
| [Transfer and vault troubleshooting](Docs/TRANSFER_AND_VAULT_TROUBLESHOOTING.md) | Preserve encrypted files, check Telegram waits and report problems safely |
| [Incident and release recovery](Docs/INCIDENT_AND_RELEASE_RECOVERY.md) | Operational owners, containment, safe recovery and evidence for resuming release |
| [Portable organization backup design](Docs/WORKSPACE_PORTABILITY.md) | Proposed encrypted format, merge preview and backward-compatible restore acceptance |
| [Security Policy](SECURITY.md) | Private vulnerability reporting, redaction guidance, and responsible testing boundaries |
| [Folder Sync guide](SYNC_GUIDE.md) | Sync safety model, limits, conflict resolution, and integration behavior |
| [WebDAV guide](WEBDAV_GUIDE.md) | Setup instructions for macOS, Windows, and Linux clients |
| [Desktop command line](cli/README.md) | Build the optional `td` client and connect it to the desktop REST API |
| [REST API reference](REST_API_Documentation.md) | Authentication, endpoints, request examples, and error responses |
| [Linux packaging guide](Docs/LINUX_PACKAGING.md) | Linux formats, Arch installation, rendering safe mode, diagnostics, and release safeguards |
| [Linux/Arch implementation plan](Docs/LINUX_ARCH_IMPLEMENTATION_PLAN.md) | Design decisions, compatibility rules, release gates, acceptance matrix, and rollback |

### Maintainer and release documentation

| Document | Purpose |
| --- | --- |
| [Android and Google TV release runbook](Docs/ANDROID_SIDELOAD_RELEASE.md) | Signing, packaging, acceptance, and sideload-release checks |
| [Desktop code signing](Docs/CODE_SIGNING.md) | macOS notarization and Windows Authenticode settings, and first-signed-release acceptance |

## Build from source

### Prerequisites

- **Node.js:** CI uses Node 22. For the complete toolchain use Node 22.20+ on the 22.x line or 24.12+ on the 24.x line. The locked PDF renderer requires at least 22.13, and the optional Linux x64 archive dependency has the higher minimum on each line.
- **Rust:** the latest stable toolchain installed with [rustup](https://rustup.rs/).
- **Telegram API credentials:** an `api_id` and `api_hash` created at [my.telegram.org](https://my.telegram.org).
- **Tauri system dependencies:** follow the official [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform.

Common requirements:

- **macOS:** Xcode Command Line Tools (`xcode-select --install`).
- **Windows:** Visual Studio Build Tools with **Desktop development with C++** and the Microsoft Edge WebView2 Runtime.
- **Ubuntu/Debian:**

  ```bash
  sudo apt-get update
  sudo apt-get install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
    libssl-dev libdbus-1-dev libgtk-3-dev libayatana-appindicator3-dev \
    librsvg2-dev libfuse2
  ```

### Install and run

```bash
git clone https://github.com/heyysam1/Telegram-Drive.git
cd Telegram-Drive/app
npm ci
npm run tauri dev
```

The first run downloads and compiles the Rust dependency graph and may take several minutes. Later builds reuse Cargo's compilation cache.

Create release bundles with:

```bash
cd app
npm run tauri build
```

On Windows, the build scripts download and validate Microsoft's signed Visual C++ Redistributable before creating the NSIS installer.

### Validation

Behavioral tests are end-to-end journeys; there are no unit suites. Run the relevant checks from `app/` before submitting changes:

```bash
npm run build:verify
npm test
npm run i18n:check
cd src-tauri
cargo fmt --all -- --check
cargo clippy --locked --features native-e2e --lib --all-targets -- -D warnings
cargo test --locked --features native-e2e --test native_e2e
```

`node scripts/run-e2e.cjs` from the repository root runs every host suite. See [TESTING.md](TESTING.md) for what each suite covers and what still needs installed-app or device acceptance.

The application is built with Tauri 2, Rust, React 19, TypeScript, Tailwind CSS 4, TanStack Query/Virtual, SQLite, Tokio, Actix Web, Grammers, PDF.js, HLS.js, and MP4Box.

## Support and community

- Report reproducible, non-sensitive problems through [GitHub Issues](https://github.com/heyysam1/Telegram-Drive/issues).
- Use [GitHub Discussions](https://github.com/heyysam1/Telegram-Drive/discussions) for questions, ideas, and general feedback.
- Never include Telegram credentials, session data, payment identifiers, recovery codes, encryption keys, private filenames, or file contents in a public report.
- For a sensitive security report, follow the private-disclosure guidance in the [Security Policy](SECURITY.md).


---

<div align="center">

Tele Stash is not affiliated with Telegram FZ-LLC. Use the application responsibly and in accordance with Telegram's terms and applicable law.

</div>

### TV field navigation

With TV directional navigation, arrows edit a focused native field. After finishing an edit (or closing a native select picker), press Escape to return that field to directional navigation; the next arrow moves focus to another control. Enter resumes editing. A second Escape while already in navigation mode keeps the normal dialog-close behavior. Browser Escape is verified; physical Google TV Back event delivery and remote acceptance remain unrun.

## License

Tele Stash is licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`). Third-party components retain their own licenses.
