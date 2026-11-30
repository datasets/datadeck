---
title: Download DataDeck
description: Download DataDeck for Mac, Windows or Linux, and how to open it the first time.
showToc: false
---

DataDeck is free and open source. Each download is the latest release. Older versions, release notes and checksums are on the [releases page](https://github.com/datasets/datadeck/releases).

## Mac

Requires macOS 15 (Sequoia) or later.

- [**Download for Apple silicon**](https://github.com/datasets/datadeck/releases/latest/download/DataDeck-macos-arm64.dmg) (M1 and later: most Macs since 2021)
- [Download for Intel](https://github.com/datasets/datadeck/releases/latest/download/DataDeck-macos-x86_64.dmg)

Not sure which? Apple menu → About This Mac. "Chip: Apple M…" means Apple silicon; "Processor: Intel" means Intel.

Open the disk image and drag DataDeck into Applications.

### Opening it the first time

DataDeck is not yet signed by Apple, so the first time you open it macOS blocks it with a message like "Apple could not verify DataDeck is free of malware". This is expected. To open it, once:

1. Double-click DataDeck in Applications. When the warning appears, click **Done**.
2. Open **System Settings → Privacy & Security** and scroll to the bottom. Next to "DataDeck was blocked", click **Open Anyway**, then enter your password.
3. Click **Open** in the final prompt. From now on DataDeck opens normally.

Or, if you use Terminal, this does the same in one step:

```sh
xattr -dr com.apple.quarantine /Applications/DataDeck.app
```

(On macOS 15, right-click → Open no longer skips the warning.)

## Windows (preview)

Windows 10 or 11, 64-bit Intel or AMD.

- [**Download for Windows**](https://github.com/datasets/datadeck/releases/latest/download/DataDeck-windows-x86_64.zip)

Unzip it and run `DataDeck.exe`. DataDeck is not yet signed, so Windows may show "Windows protected your PC". Click **More info**, then **Run anyway**.

## Linux (preview)

64-bit x86, glibc 2.35 or later (Ubuntu 22.04, Debian 12, Fedora 36 and newer). Needs a graphics driver with Vulkan.

- [**Download for Linux**](https://github.com/datasets/datadeck/releases/latest/download/DataDeck-linux-x86_64.tar.gz)

```sh
tar xzf DataDeck-linux-x86_64.tar.gz
./DataDeck-*-linux-x86_64/datadeck
```

The Windows and Linux builds are new and less tested than the Mac app. Some features are Mac-only for now: dragging links in from a browser, and storing your Bluesky app password in the system keychain. Please [report problems on GitHub](https://github.com/datasets/datadeck/issues).

## Build from source

See the [README](https://github.com/datasets/datadeck#readme).
