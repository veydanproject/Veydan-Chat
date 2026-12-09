<p align="center">
  <img src="docs/images/logo.png" width="112" alt="Veydan Chat logo">
</p>

<h1 align="center">Veydan Chat</h1>

<p align="center">
  <b>End-to-end encrypted chat on Nostr.</b><br>
  No phone number, no central server: your identity is a key that only you hold.
</p>

<p align="center">
  <a href="https://github.com/veydanproject/Veydan-Chat/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/veydanproject/Veydan-Chat?style=flat-square&color=7c3aed&label=release"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/Windows%20·%20macOS%20·%20Linux%20·%20Android-0b0d14?style=flat-square">
  <img alt="Status" src="https://img.shields.io/badge/status-alpha-7c3aed?style=flat-square">
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-AGPL--3.0-0b0d14?style=flat-square"></a>
</p>

<p align="center">
  <sub>15 languages: English · Deutsch · Español · Français · Italiano · Polski · Русский · Українська · Português (Brasil) · Türkçe · Bahasa Indonesia · Tiếng Việt · 简体中文 · 日本語 · 한국어</sub>
</p>

<p align="center">
  <a href="https://github.com/veydanproject/Veydan-Chat/releases/latest"><b>Download</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#on-your-phone">On your phone</a> ·
  <a href="#privacy-and-encryption">Privacy</a> ·
  <a href="docs/DEVELOPMENT.md">Build from source</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.jpg">
  <img alt="Veydan Chat: conversations on the computer and a group chat with photos on a phone" src="docs/images/hero-light.jpg">
</picture>

## Why Veydan Chat

- **No phone number, no sign-up.** Your account is a cryptographic key made
  on your device. Nobody issues it, and nobody can take it away.
- **Encrypted end to end.** Messages, photos and voice notes are encrypted on
  your device. The servers that carry them cannot read them. Direct messages
  with people whose app has it, and the keys of private groups, are also
  sealed with post-quantum encryption, so those recorded today cannot be
  opened later by breaking the classical encryption alone.
- **No single company in the middle.** Chat runs on Nostr, an open network of
  relays. Use the Veydan servers, or only your own.
- **Everything you expect from a messenger** — groups, channels, calls,
  photos, voice and video messages, reactions, replies, read receipts — on
  your computer and your phone.

## Features

### Conversations

- **Replies, edits and reactions** — up to three emoji per message, with a
  full emoji picker.
- **Delivered and read** marks, **online** and **last seen** — each can be
  switched off, and then you stop seeing them for others too.
- **Message requests** — the first message from someone new arrives as a
  request: accept, decline or block.
- **A private address book** on your device: add people by their key, a
  `name@domain` address or a contact link, with your own nickname and note.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/screen-dm-dark.png">
  <img alt="A conversation with a file, a voice message, reactions and read marks" src="docs/images/screen-dm-light.png">
</picture>

### Groups

- **Public groups** — anyone with the link or QR code can join and read the
  history.
- **Private groups** — by invitation, or by request that an admin approves;
  you decide whether new members see earlier messages.
- **Roles** — owner, admins, moderators; mute, remove or ban members, hand the
  group over, or disband it.
- A **new group key** every time someone is removed, so they cannot read what
  comes next.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/screen-group-dark.png">
  <img alt="A group chat: a reply, a voice message, a photo album and reactions" src="docs/images/screen-group-light.png">
</picture>

### Channels

Read and publish news with comments, reactions and pinned posts. Posts read
like articles, with a title and Markdown formatting, and may carry photos,
videos, voice messages and video circles. A channel can be split into
sections, some of them for the team only.

### Calls

Voice and video calls, one to one or in a group. On a computer you can
share your screen. Calls are encrypted end to end between the callers; a
call node carries the packets only when a direct connection is not possible.

### Photos, files, voice and video

Send **photos and albums**, **videos** and **files** of any kind, record
**voice messages** and round **video messages** (hold to record, slide left
to cancel). Large transfers can be paused and resumed. Every chat has its
shared photos, links and voice messages in tabs.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/screen-album-dark.png">
  <img alt="A photo album in a conversation" src="docs/images/screen-album-light.png">
</picture>

### Notifications

On a computer — system notifications when the window is in the background.
On Android — push notifications even when the app is closed, with a choice
of what they show: the sender and the text, only the sender, or nothing.

### Works where networks are restricted

If the Veydan servers are blocked where you are, Chat can reach them through
a **bridge** — automatically or always. A bridge sees that you connect and
how much, but cannot read your messages or files. **Silent mode** disconnects
from every server at once.

## On your phone

The Android app has everything the desktop app has, plus push notifications.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/phones-dark.png">
  <img alt="Veydan Chat on Android: the chat list, a conversation, a group and a photo album" src="docs/images/phones-light.png">
</picture>

## Getting started

1. **Create your account** — a key made on your device, with a password for
   its encrypted backup copy. Or sign in with one you already have: from
   another device by a QR code, with your 12 recovery words, through people
   you trust, or by importing the key (`nsec`, or an encrypted `ncryptsec`).
2. **Choose the servers** — the Veydan servers, or only your own relays.
3. **Keep a way back.** With the Veydan servers you get a free Veydan
   Cloud: write down the 12 recovery words, and choose trusted people if
   you like. Without it, keep the encrypted backup of your key: there is no
   password reset.
4. **Share your contact link** or QR code, and start talking.

## Download

Get the latest version from the
**[releases page](https://github.com/veydanproject/Veydan-Chat/releases/latest)**.

| Platform | What to download |
|---|---|
| **Windows** 10 and 11 (x64) | the `.exe` installer (or the `.msi`) |
| **macOS** — Apple Silicon | the `.dmg` marked `aarch64` |
| **macOS** — Intel | the `.dmg` marked `x64` |
| **Linux** (x64) | `.AppImage`, or `.deb` / `.rpm` for your distribution |
| **Android** 8.0 and newer (64-bit ARM) | the `.apk` |

If macOS refuses to open the app on the first launch, right-click it and
choose **Open**. Push notifications on Android need Google Play services.

The app updates itself when a new version comes out. Installed from a
`.deb` or `.rpm`? The app tells you about the new version, and you install it
from the releases page.
Every release comes with a short note of what is new, improved and fixed:
read it on the releases page before you update.

Veydan Chat is in **alpha**: expect it to keep changing from release to
release.

## Privacy and encryption

- **Direct messages** are encrypted and sealed on your device using the Nostr
  standards NIP-44 and NIP-17/NIP-59 ("gift wrap"): a relay stores an
  encrypted envelope addressed to the recipient — it sees neither the text
  nor who sent it.
- **Group messages** are encrypted with the group's key (AES-256-GCM). A
  private group gets a fresh random key whenever a member is removed.
- **Photos, files and voice** are encrypted on your device and stored as
  anonymous blocks.
- **Your key** stays on your device, inside the app's encrypted vault behind
  the app lock. Back it up as an encrypted `ncryptsec`. With Veydan Cloud, a
  copy of your keys is kept for recovery in a form only your 12 recovery
  words or your trusted people can open.
- **Calls** are encrypted end to end (DTLS-SRTP); a call node that relays
  them sees the addresses and the amount of traffic, never the voice or
  the picture.
- **Post-quantum protection.** Direct messages with their files, and the
  keys of private groups, are also sealed with ML-KEM-768 (the NIST standard
  FIPS 203) next to the classical encryption; a call between two people with
  updated apps uses a post-quantum key exchange too. It is on for everyone
  from version 5.3.0 and covers what is sent from then on. A person on
  another Nostr app, or on an older version, gets the classical encryption,
  and their chat shows no protection mark; so does a group with such a
  member. Public groups and channels are not covered; your public key and
  signatures stay classical. The chat archive and the group keys kept by Veydan Cloud are
  only as strong as the vault of each person in the chat: make yours anew
  when the app offers. A new device of yours is confirmed once, from another
  of your devices, with a key backup, or with the 12 recovery words when
  their copy carries the protection ("Copies for recovery" in the app shows
  it). [How it works](crates/pq/SCHEME.md).
- **Your own servers.** Choose "My own servers" and your messages, files and
  calls go to none of the Veydan servers: only to your relays, your media
  storage (S3 or Blossom) and, if you want push, your push server. About
  once a day the app still reads the signed list of app versions that must
  be updated, from a Veydan server or from GitHub; that request carries no
  key and nothing you wrote.
- **Push notifications** (Android, optional): the push server learns which
  relays and groups to watch for you, and the push passes through Google;
  neither can read your messages — they only see that a message arrived, and
  when.
- **A server of your team or your own, next to Veydan.** Somebody who runs a
  server gives you a link or a card of it. The app shows what it would add
  and adds it only when you press "Add". Then you have a private chat with
  that person on the server: a separate chat marked "Private · name of the
  server", beside the one you may already have through Veydan. Its messages,
  files, calls and groups stay on that server and never reach the servers
  of Veydan. You can send the card of your server to a person in an ordinary
  chat to invite them to the private one, and remove a server in the
  settings: it goes from all your devices, with its private chats. The
  server sees your IP address and when messages come, never what they say.
- **Push for a private server.** With push on, Veydan's push server wakes
  your phone for the private server, and learns your device token, which
  private server woke it and when, never who wrote or what. Without push,
  messages of a private server arrive while the app runs.
- **No telemetry.**

## The Veydan family

| | App | What it is |
|---|---|---|
| <img src="docs/images/logo.png" width="36" alt=""> | **Veydan Chat** | End-to-end encrypted chat on Nostr |
| <img src="https://raw.githubusercontent.com/veydanproject/Veydan-Notes/main/docs/images/logo.png" width="36" alt=""> | [Veydan Notes](https://github.com/veydanproject/Veydan-Notes) | Markdown notes with end-to-end encrypted sync |
| <img src="https://raw.githubusercontent.com/veydanproject/Veydan-Pass/main/docs/images/logo.png" width="36" alt=""> | [Veydan Pass](https://github.com/veydanproject/Veydan-Pass) | Passwords and one-time codes, encrypted and synced |
| <img src="https://raw.githubusercontent.com/veydanproject/Veydan-Space/main/docs/images/logo.png" width="36" alt=""> | [Veydan Space](https://github.com/veydanproject/Veydan-Space) | All of them in one workspace, plus browser profiles, proxies and SSH |

## Feedback

Found a bug or have an idea? [Open an issue](https://github.com/veydanproject/Veydan-Chat/issues).
Developers: see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for building from
source.

## License

Copyright © 2026 **Veydan Project**.

Developed by **Rookbeam Technologies LLC**, USA.

Veydan Chat is **free and open-source** software under the
[GNU Affero General Public License, version 3](https://www.gnu.org/licenses/agpl-3.0.html) (`AGPL-3.0-only`):
see [`LICENSE`](LICENSE), the copyright, the additional terms and the commercial
licence in [`NOTICE.md`](NOTICE.md), a summary in [`LICENSE-SUMMARY.md`](LICENSE-SUMMARY.md)
and the licences of what it is built from in
[`THIRD-PARTY-LICENSES.md`](THIRD-PARTY-LICENSES.md).
