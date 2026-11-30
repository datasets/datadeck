---
title: Download DataDeck
description: Download DataDeck for Mac, Windows or Linux, and how to open it the first time.
showToc: false
---

DataDeck is free and open source. Each link below gets the latest release. Older versions, release notes and a checksum for every file are on the [releases page](https://github.com/datasets/datadeck/releases).

## Mac

Requires macOS 15 (Sequoia) or later. Which Mac do you have? Apple menu → **About This Mac**: "Chip: Apple M…" means Apple silicon (most Macs since 2021); "Processor: Intel" means Intel.

- [**Download for Apple silicon**](https://github.com/datasets/datadeck/releases/latest/download/DataDeck-macos-arm64.dmg)
- [Download for Intel](https://github.com/datasets/datadeck/releases/latest/download/DataDeck-macos-x86_64.dmg)

Open the disk image, drag DataDeck into Applications, then eject the disk image.

### Opening it the first time

DataDeck is open source and not yet registered with Apple's paid signing programme, so the first time you open it macOS shows a warning such as "Apple could not verify DataDeck is free of malware". This is expected. To open it, once:

1. Double-click DataDeck in Applications. When the warning appears, click **Done**.
2. Open **System Settings → Privacy & Security** and scroll to the bottom. Next to "DataDeck was blocked", click **Open Anyway**. (If you don't see it, open DataDeck again first: the line only shows for a while after a blocked launch.)
3. Click **Open Anyway** again in the dialog that appears, then enter your password or use Touch ID.

From then on DataDeck opens normally. On macOS 15, right-click → Open no longer skips the warning.

If you use Terminal, this does the same in one step. It is also the fix if macOS ever says "DataDeck is damaged and can't be opened":

```sh
xattr -dr com.apple.quarantine /Applications/DataDeck.app
```

## Windows and Linux (preview)

These builds are new and less tested than the Mac app, and not yet signed. Two features are Mac-only for now: dragging links in from a browser, and keeping your Bluesky app password in the system keychain. Please [report problems on GitHub](https://github.com/datasets/datadeck/issues).

### Windows

Windows 10 or 11, 64-bit Intel or AMD.

- [**Download for Windows**](https://github.com/datasets/datadeck/releases/latest/download/DataDeck-windows-x86_64.zip)

Right-click the zip, choose **Extract All**, then run `DataDeck.exe` from the extracted folder. Windows may show "Windows protected your PC": click **More info**, then **Run anyway**. On Windows 11 with Smart App Control turned on, unsigned apps are blocked with no way to run them for now.

### Linux

64-bit x86 with glibc 2.35 or later (Ubuntu 22.04, Debian 12, Fedora 36 and newer), and a graphics driver with Vulkan. Most desktops already have the other libraries it needs: libxkbcommon, Wayland or X11, the Vulkan loader, fontconfig and ALSA.

- [**Download for Linux**](https://github.com/datasets/datadeck/releases/latest/download/DataDeck-linux-x86_64.tar.gz)

```sh
cd ~/Downloads
tar xzf DataDeck-linux-x86_64.tar.gz
./DataDeck-*-linux-x86_64/datadeck
```

## Build from source

See the [README](https://github.com/datasets/datadeck#readme).
