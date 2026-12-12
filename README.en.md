<p align="center">
  <a href="README.md">Tiếng Việt</a> · <b>English</b> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt.md">Português</a> · <a href="README.zh.md">中文</a> · <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="rust/ui/logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>Free disk space software for developers, vibe coders and everyday users.</b><br>
  Open source, free to use.
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=latest%20version&color=7c6dff" alt="Latest version"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=downloads&color=34d399" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Download for Windows</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Download for macOS</b></a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## Disk full, can't install another project?

Every project adds a `node_modules` folder of several hundred MB. Add npm and pip caches, AI models you downloaded, Docker, phone emulators... your disk fills up quietly and nothing tells you.

Kleaner finds and lists all of it. Junk gets cleaned up, what you still use stays.

## What it cleans

- **Old projects:** `node_modules` and build folders of projects you no longer touch
- **Dev caches:** npm, pip, uv, Gradle, Cargo... deleted, and re-downloaded when you need them
- **AI models:** HuggingFace, Ollama, large model files of tens of GB you no longer use
- **Docker, Xcode, Simulator**
- **System junk:** temp files, Recycle Bin, old installers, browser cache (history and passwords are kept)
- **Unused apps** and **duplicate files** in Downloads

It can also show which folders take the most space on a drive, and check drive health.

## Features

- **Quick clean:** scans common junk groups in advance. Cleaning moves items to the Recycle Bin by default; you can turn on **Permanent delete**. In Details you can search single files and **Exclude** the ones to keep.
- **Deep clean:** analyses the whole drive, suggests what can be deleted, grouped (build, cache, AI models, Docker, video...).
- **Folder tree:** browse from the largest folders down, choose what to delete.
- **Big files:** your files from 100 MB, biggest first, choose what to delete. System and app files are left out.
- **Apps:** all installed apps, sorted by size. Apps unused for a long time are at the top, the rest below. Archive tools (Keka, The Unarchiver, WinRAR...) are not listed.
- **Drive health:** health of each drive and free space.
- **Settings:** light, dark or follow the system; interface scale 80–110%; 6 languages (Tiếng Việt, English, Deutsch, Français, Español, Português); check for updates.

| Junk across the whole drive | Big files |
|---|---|
| <img src="docs/images/deep.png" alt="Deep clean"> | <img src="docs/images/big.png" alt="Big files"> |
| **Folder tree** | **Drive health** |
| <img src="docs/images/tree.png" alt="Folder tree"> | <img src="docs/images/health.png" alt="Drive health"> |

## Is it safe?

- It only pre-selects junk and things that can be re-downloaded or rebuilt. Videos, downloaded files... are only shown for you to decide.
- It never touches system files. On Mac, iCloud, Dropbox and Google Drive folders are protected too.
- It always shows the list and asks again before deleting. Files in use are skipped.
- No network or account needed, and your data is not sent anywhere.

## Install

Latest version: **v3.0.4**

| Download | Platform | Size |
|---|---|---|
| [Kleaner-3.0.4-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, with installer | 13 MB |
| [Kleaner-Portable-3.0.4.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, no install, runs directly | 34 MB |
| [Kleaner-3.0.4-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest) | macOS, Intel and Apple Silicon | 26 MB |

**System requirements**

- Windows 10, 11
- macOS 11 or later, Intel and Apple Silicon

Windows shows **"Windows protected your PC"**? Click **More info → Run anyway**. The installer has no paid code signing certificate yet, so Windows warns, it is not a virus.

The app tells you when a new version is out.

## How light is it

Measured on Windows 11, release build, after a deep analysis of drive C: (Deep clean):

- **RAM:** about 70 MB, it does not grow with the number of files scanned.
- **File size:** `kleaner.exe` about 34 MB, the installer compresses to 13 MB.

This was measured once on one machine. Not yet measured on very large drives or on Mac.

## Stack

Kleaner 3.0.4 is written entirely in Rust. No Electron, no bundled browser.

- **[Rust](https://www.rust-lang.org):** the main language, so RAM and CPU stay low, and there is no garbage collector running in the background.
- **[Slint 1.19](https://slint.dev):** the UI. Drawn with Skia on the CPU (software renderer), no GPU needed, no browser.
- **[rayon](https://crates.io/crates/rayon):** scans folders in parallel across cores.
- **[sha2](https://crates.io/crates/sha2):** finds duplicate files by hashing content.
- **[trash](https://crates.io/crates/trash):** moves items to the operating system's Recycle Bin.
- **windows-sys:** reads the NTFS MFT table for fast drive scans (needs admin rights), and reads drive info.
- **objc2 (macOS):** calls Cocoa for the transparent title bar, the Mac look.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

## Free

Free for everyone, including companies. If it helps you, support it through the **Donate** button in the app.

To rename, develop and redistribute, or sell it: contact **sonbeat@kick.vn**. Details in the [license](LICENSE.en.txt) (the Vietnamese [LICENSE](LICENSE) prevails).

---

<sub>To build it yourself or contribute cleaning rules: see [rust/README.md](rust/README.md).</sub>
