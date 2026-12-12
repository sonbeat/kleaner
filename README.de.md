<p align="center">
  <a href="README.md">Tiếng Việt</a> · <a href="README.en.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt.md">Português</a> · <a href="README.zh.md">中文</a> · <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="rust/ui/logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>Freie Software, die Speicherplatz auf der Festplatte freigibt, für Entwickler, Vibe Coder und Alltagsnutzer.</b><br>
  Open Source, kostenlos nutzbar.
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=neueste%20Version&color=7c6dff" alt="Neueste Version"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=Downloads&color=34d399" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Für Windows herunterladen</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Für macOS herunterladen</b></a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## Festplatte voll, kein Platz für ein weiteres Projekt?

Jedes Projekt bringt einen `node_modules`-Ordner mit mehreren hundert MB mit. Dazu kommen npm- und pip-Caches, heruntergeladene KI-Modelle, Docker, Smartphone-Emulatoren... Die Festplatte füllt sich still, und niemand sagt etwas.

Kleaner findet und listet all das. Müll wird entfernt, was du noch brauchst, bleibt.

## Was aufgeräumt wird

- **Alte Projekte:** `node_modules` und Build-Ordner von Projekten, die du nicht mehr anfasst
- **Entwickler-Caches:** npm, pip, uv, Gradle, Cargo... werden gelöscht und bei Bedarf neu geladen
- **KI-Modelle:** HuggingFace, Ollama, große Modelldateien mit zig GB, die du nicht mehr nutzt
- **Docker, Xcode, Simulator**
- **Systemmüll:** temporäre Dateien, Papierkorb, alte Installer, Browser-Cache (Verlauf und Passwörter bleiben erhalten)
- **Nicht genutzte Apps** und **doppelte Dateien** in Downloads

Außerdem zeigt Kleaner, welche Ordner auf einem Laufwerk am meisten Platz belegen, und prüft den Zustand der Festplatte.

## Funktionen

- **Schnellreinigung:** sucht vorab gängige Müllgruppen. Standardmäßig wandert alles in den Papierkorb, du kannst aber **Endgültig löschen** aktivieren. In den Details einzelne Dateien suchen und **Ausschließen**, was bleiben soll.
- **Tiefenreinigung:** analysiert das ganze Laufwerk, schlägt vor, was gelöscht werden kann, gruppiert (Builds, Caches, KI-Modelle, Docker, Videos...).
- **Ordnerbaum:** von den größten Ordnern abwärts durchsuchen, auswählen, was gelöscht werden soll.
- **Große Dateien:** deine Dateien ab 100 MB, die größten zuerst, du wählst, was gelöscht wird. System- und App-Dateien sind ausgenommen.
- **Apps:** alle Apps, nach Größe sortiert. Lange nicht genutzte Apps stehen oben, die übrigen darunter. Archivprogramme (Keka, The Unarchiver, WinRAR...) werden nicht aufgelistet.
- **Zustand der Festplatte:** Zustand jedes Laufwerks und freier Speicher.
- **Einstellungen:** hell, dunkel oder dem System folgend; Oberflächengröße 80–110 %; 6 Sprachen (Tiếng Việt, English, Deutsch, Français, Español, Português); nach Updates suchen.

| Müll auf dem ganzen Laufwerk | Große Dateien |
|---|---|
| <img src="docs/images/deep.png" alt="Tiefenreinigung"> | <img src="docs/images/big.png" alt="Große Dateien"> |
| **Ordnerbaum** | **Zustand der Festplatte** |
| <img src="docs/images/tree.png" alt="Ordnerbaum"> | <img src="docs/images/health.png" alt="Zustand der Festplatte"> |

## Ist das sicher?

- Vorausgewählt wird nur Müll und alles, was sich wieder laden oder neu bauen lässt. Videos, heruntergeladene Dateien... werden nur angezeigt, damit du selbst entscheidest.
- Systemdateien werden nie angerührt. Auf dem Mac sind auch iCloud-, Dropbox- und Google-Drive-Ordner geschützt.
- Vor dem Löschen wird immer die Liste gezeigt und nachgefragt. Dateien, die gerade geöffnet sind, werden übersprungen.
- Kein Netz und kein Konto nötig, deine Daten werden nirgendwohin gesendet.

## Installation

Neueste Version: **v3.0.4**

| Download | Plattform | Größe |
|---|---|---|
| [Kleaner-3.0.4-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, mit Installer | 13 MB |
| [Kleaner-Portable-3.0.4.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows, ohne Installation, direkt starten | 34 MB |
| [Kleaner-3.0.4-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest) | macOS, Intel und Apple Silicon | 26 MB |

**Systemanforderungen**

- Windows 10, 11
- macOS 11 oder neuer, Intel und Apple Silicon

Windows zeigt **„Der Computer wurde durch Windows geschützt“**? Klicke auf **Weitere Informationen → Trotzdem ausführen**. Der Installer hat noch kein kostenpflichtiges Code-Signing-Zertifikat, deshalb warnt Windows. Es ist kein Virus.

Die App meldet sich, wenn eine neue Version erschienen ist.

## Wie schlank ist es

Gemessen unter Windows 11, Release-Build, nach einer Tiefenanalyse von Laufwerk C: (Tiefenreinigung):

- **RAM:** etwa 70 MB, wächst nicht mit der Anzahl gescannter Dateien.
- **Dateigröße:** `kleaner.exe` etwa 34 MB, der Installer ist komprimiert 13 MB groß.

Gemessen wurde einmal auf einem Rechner. Noch nicht getestet auf sehr großen Laufwerken oder auf dem Mac.

## Stack

Kleaner 3.0.4 ist komplett in Rust geschrieben. Kein Electron, kein eingebetteter Browser.

- **[Rust](https://www.rust-lang.org):** die Hauptsprache, daher bleiben RAM und CPU niedrig, und es läuft kein Garbage Collector im Hintergrund.
- **[Slint 1.19](https://slint.dev):** die Oberfläche. Gezeichnet mit Skia auf der CPU (Software-Renderer), keine GPU nötig, kein Browser.
- **[rayon](https://crates.io/crates/rayon):** scannt Ordner parallel über mehrere Kerne.
- **[sha2](https://crates.io/crates/sha2):** findet doppelte Dateien durch Hashing des Inhalts.
- **[trash](https://crates.io/crates/trash):** verschiebt Elemente in den Papierkorb des Betriebssystems.
- **windows-sys:** liest die MFT-Tabelle von NTFS für schnelle Laufwerksscans (benötigt Adminrechte) und liest Laufwerksinformationen.
- **objc2 (macOS):** ruft Cocoa für die transparente Titelleiste auf, für den Mac-Look.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

## Kostenlos

Kostenlos für alle, auch für Unternehmen. Wenn es dir hilft, unterstütze es über den Button **Donate** in der App.

Umbenennen, weiterentwickeln und verbreiten oder verkaufen: Kontakt **sonbeat@kick.vn**. Details in der [Lizenz](LICENSE.en.txt) (maßgeblich ist die vietnamesische [LICENSE](LICENSE)).

---

<sub>Selbst bauen oder Reinigungsregeln beitragen: siehe [rust/README.md](rust/README.md).</sub>
