<p align="center">
  <img src="packaging/icons/kuzgun.png" alt="Kuzgun" width="128" height="128">
</p>

<h1 align="center">Kuzgun</h1>

Kuzgun is a lightweight, low-memory native WhatsApp client written in Rust. It runs on Linux, macOS, and Windows, and it does not include a browser.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshot-light.png">
  <img src="docs/screenshot.png" alt="Kuzgun showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview">
</picture>

- Send text, replies, edits, reactions, files, stickers, GIFs, polls, and voice messages.
- Play voice messages, videos, GIFs, and stickers in the chat.
- Keep an encrypted archive of your chats on this computer, and fetch older messages from your phone.
- Link more than one WhatsApp number and switch between them.
- Use a light, dark, system, or custom theme.
- Lock the app, or hide locked chats behind a code.

## Install

**Linux.** Download the `.deb` from the [releases page](https://github.com/kaptanoguz/Kuzgun/releases):

```sh
sudo apt install ./kuzgun_*_amd64.deb
```

On ARM, install the `_arm64.deb` package.

**Windows.** The same page has a per-user installer, `kuzgun-v*-x86_64-pc-windows-msvc.msi` (and an `aarch64` build). winget installs that package:

```sh
winget install kaptanoguz.Kuzgun
```

**macOS.** Homebrew installs the universal app from the release disk image. The cask is [`packaging/homebrew/kuzgun.rb.in`](packaging/homebrew/kuzgun.rb.in).

```sh
brew install --cask kuzgun
```

## Build from source

```sh
git clone https://github.com/kaptanoguz/Kuzgun
cd Kuzgun
cargo install --locked --path .
```

On Linux the build also needs a C compiler, CMake, Perl, and the headers for ALSA, PipeWire, libxkbcommon, Wayland, and OpenGL. Package lists are in [Getting started](docs/_guide/getting-started.md).

Kuzgun is an unofficial client and is not affiliated with WhatsApp.

Licensed under the [MIT License](LICENSE).
