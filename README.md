# Astro Fly

**Astro Fly** verwandelt Ihre Astrofotografie-Aufnahmen in beeindruckende **3D-Sternenflug-Videos**: Die Kamera gleitet räumlich durch das Sternenfeld hindurch direkt in Ihren Nebel oder Ihre Galaxie hinein – nativ für **macOS**, **Windows** und **Linux**.

👉 **[Aktuelle Version herunterladen (GitHub Releases)](https://github.com/bjoernwemhoener-tech/astro-fly/releases/latest)**

---

## Inhaltsverzeichnis

1. [Systemvoraussetzungen & FFmpeg](#1-systemvoraussetzungen--ffmpeg)
2. [Installation](#2-installation)
   - [macOS (Apple Silicon & Intel)](#macos-apple-silicon--intel)
   - [Windows (64-Bit)](#windows-64-bit)
   - [Linux (64-Bit)](#linux-64-bit)
3. [Schritt-für-Schritt-Anleitung zur Nutzung](#3-schritt-für-schritt-anleitung-zur-nutzung)
4. [Übersicht aller Reiter & Einstellungen](#4-übersicht-aller-reiter--einstellungen)
5. [Häufige Fragen & Problemlösungen](#5-häufige-fragen--problemlösungen)
6. [Für Entwickler: Selbst kompilieren](#6-für-entwickler-selbst-kompilieren)

---

## 1. Systemvoraussetzungen & FFmpeg

- **Betriebssystem:** macOS 12+, Windows 10/11 (64-Bit) oder Linux (64-Bit)
- **Eingabebilder:** Ein **Starless**-Bild (Nebel/Galaxie ohne Sterne) und ein passendes **Stars-Only**-Bild (isolierte Sterne auf schwarzem Hintergrund) in gleicher Auflösung – beide fertig gestreckt (z. B. aus PixInsight, Siril, GraXpert oder StarNet++).
  - Unterstützte Formate: **FITS** (8/16/32/-32/-64 Bit, Graustufen & RGB), **TIFF** (8-, 16- und 32-Bit Float), **PNG**, **JPEG**.
- **FFmpeg (für MP4/MOV-Videoexport):**
  - Einzelbilder (**PNG 8-Bit** / **TIFF 16-Bit**) funktionieren sofort ohne Zusatzsoftware.
  - Für den direkten Export als **MP4 (H.264 / HEVC)** oder **MOV (ProRes 422)** benötigt Astro Fly **FFmpeg** (kostenlos, Open Source – siehe unten).

---

## 2. Installation

Laden Sie auf der **[Releases-Seite](https://github.com/bjoernwemhoener-tech/astro-fly/releases/latest)** das passende Paket für Ihr Betriebssystem herunter:

### macOS (Apple Silicon & Intel)

1. **Datei herunterladen:**
   - **Apple Silicon (M1, M2, M3, M4):** `Astro-Fly-macOS-arm64.dmg`
   - **Intel-Mac:** `Astro-Fly-macOS-x86_64.dmg`
2. **Installieren:**
   - Öffnen Sie die `.dmg`-Datei per Doppelklick.
   - Ziehen Sie **Astro Fly** in den Ordner **Programme** (`Applications`).
3. **Erster Start (macOS-Sicherheitshinweis):**
   - Da Astro Fly eine kostenlose Open-Source-App ohne kostenpflichtiges Apple-Entwicklerzertifikat ist, zeigt macOS beim ersten Öffnen ggf. eine Warnung an.
   - **Lösung:** Klicken Sie mit der **rechten Maustaste** (oder `Control + Klick`) auf **Astro Fly** im Programme-Ordner → **Öffnen** → im Dialog erneut auf **Öffnen** klicken.
   - *(Falls macOS das Öffnen blockiert: **Systemeinstellungen → Datenschutz & Sicherheit** öffnen, ganz nach unten scrollen und bei „Astro Fly“ auf **Dennoch öffnen** klicken.)*
4. **FFmpeg für Videoexport installieren (empfohlen):**
   Falls [Homebrew](https://brew.sh) installiert ist, im Terminal ausführen:
   ```bash
   brew install ffmpeg
   ```

### Windows (64-Bit)

1. **Datei herunterladen:**
   - Laden Sie **`Astro-Fly-Windows-x64.zip`** von der [Releases-Seite](https://github.com/bjoernwemhoener-tech/astro-fly/releases/latest) herunter.
2. **Entpacken & Starten:**
   - Klicken Sie mit der rechten Maustaste auf die ZIP-Datei → **Alle extrahieren…** und wählen Sie einen Ordner (z. B. `C:\Programme\Astro Fly` oder einen beliebigen Ordner).
   - Starten Sie **`astro-fly.exe`** per Doppelklick (keine separate Installation nötig).
3. **Erster Start (Windows SmartScreen):**
   - Falls Windows Defender SmartScreen den Hinweis *„Der Computer wurde durch Windows geschützt“* anzeigt, klicken Sie auf **Weitere Informationen** → **Trotzdem ausführen**.
4. **FFmpeg für Videoexport installieren (empfohlen):**
   Öffnen Sie die Windows-Eingabeaufforderung oder PowerShell und geben Sie ein:
   ```powershell
   winget install Gyan.FFmpeg
   ```
   Starten Sie Astro Fly danach neu – FFmpeg wird automatisch erkannt. Alternativ können Sie `ffmpeg.exe` einfach direkt in denselben Ordner neben `astro-fly.exe` kopieren.

### Linux (64-Bit)

1. Laden Sie **`Astro-Fly-Linux-x64.tar.gz`** von der [Releases-Seite](https://github.com/bjoernwemhoener-tech/astro-fly/releases/latest) herunter.
2. Entpacken und starten:
   ```bash
   tar -xzf Astro-Fly-Linux-x64.tar.gz
   cd astro-fly-linux-x64
   ./astro-fly
   ```
3. **FFmpeg installieren (z. B. Ubuntu/Debian):**
   ```bash
   sudo apt install ffmpeg
   ```

---

## 3. Schritt-für-Schritt-Anleitung zur Nutzung

### Schritt 1: Bilder laden
- Öffnen Sie links den Reiter **Input** und wählen Sie über **Auswählen…** nacheinander Ihr **Starless-Bild** (Nebel/Galaxie) und Ihr **Stars-Only-Bild** aus.
- **Noch schneller (Drag & Drop):** Ziehen Sie beide Dateien einfach direkt aus dem Finder/Explorer in das Astro-Fly-Fenster. Dateien mit `starless` oder `star` im Namen werden automatisch richtig zugeordnet.
- Sobald das Stars-Only-Bild geladen ist, erkennt Astro Fly automatisch alle Sterne, schneidet sie als echte fotografische Stern-Sprites aus und weist ihnen 3D-Tiefen zu.
- Über **Nebel-Helligkeit** und **Sterne-Helligkeit** können Sie die Balance zwischen Hintergrund und Sternen jederzeit feinjustieren.

### Schritt 2: Flugbahn & Bildausschnitt festlegen (Framing)
Wechseln Sie in den Reiter **Framing**. Auf der großen Vorschaufläche sehen Sie:
- **Grüner Rahmen:** Startansicht (erstes Bild des Videos)
- **Orangefarbener Rahmen (`▲ END (TOP)`):** Zielansicht am Ende des Flugs (zeigt auch eine eingestellte Kameradrehung / *Camera roll*)
- **Gelbes Fadenkreuz:** Flugziel (*Focal point*)

**Direkt mit der Maus bedienen:**
- **Ziehen auf dem Bild:** verschiebt das **Flugziel** (orangefarbener Rahmen + gelbes Fadenkreuz).
- **`Shift` + Ziehen auf dem Bild:** verschiebt die **Startansicht** (grüner Rahmen; aktiviert automatisch *Custom framing*).
- Über die Regler **Zoom** und **Camera roll (deg)** bestimmen Sie, wie tief und mit welcher Neigung die Kamera in das Objekt hineinfliegt.

### Schritt 3: Bewegung, 3D-Sterne & Effekte verfeinern
- **Motion:** Zielauflösung (z. B. passend zum Bildformat, 1080p oder 4K UHD), Bildrate (`24`, `30` oder `60 fps`), Dauer in Sekunden, Easing-Verlauf, Geschwindigkeitskurve (*Speed curve*), Kamera-Roll und seitlicher Drift.
- **Stars & depth:** Empfindlichkeit (*Sensitivity*) und Maximalanzahl der Sterne, Größenwachstum beim Vorbeiflug (*Star growth*), Nah-Aufhellung (*Near brightening*), Tiefenreihenfolge (*Depth order*) sowie erweiterte Tiefenparameter.
- **Effects:** Alle Effekte sind standardmäßig aus und lassen sich per Häkchen zuschalten:
  - *Depth-dependent glow* (sanfter Leuchthof bei nahen Sternen)
  - *Twinkle* (dezentes Sternfunkeln)
  - *Motion blur* (kinoreife Bewegungsunschärfe über Verschlusswinkel)
  - *Motion trails* (Lichtschweife hinter schnell vorbeifliegenden Sternen)
  - *Vignette* (dezente Randabschattung)

### Schritt 4: Live-Vorschau ansehen
Unten rechts in der Wiedergabeleiste:
- Schalten Sie links von **Framing** auf **Render preview** um (oder klicken Sie direkt auf **▶ Play preview**).
- Mit dem Zeitregler können Sie flüssig durch den gesamten Flug spulen.
- Mit **Save full-res frame…** speichern Sie das aktuelle Bild jederzeit in voller Zielauflösung als PNG oder 16-Bit-TIFF.

### Schritt 5: Fertiges Video exportieren
1. Öffnen Sie den Reiter **Export**.
2. Wählen Sie über **Browse…** den gewünschten Zielordner und vergeben Sie einen **Dateinamen**.
3. Wählen Sie das gewünschte Format:
   - **MP4 – H.264:** höchste Kompatibilität (YouTube, Instagram, Handy, TV, alle Player)
   - **MP4 – HEVC (H.265):** hohe Effizienz bei kleinerer Dateigröße
   - **MOV – Apple ProRes 422:** verlustarme Master-Qualität für die Weiterbearbeitung (DaVinci Resolve, Premiere, Final Cut)
4. Optional können Sie unter **Frame files** zusätzlich jedes einzelne Bild als **PNG (8-Bit)** oder **TIFF (16-Bit)** sichern.
5. Klicken Sie auf **Render video**. Nach dem Export öffnet Astro Fly automatisch den Ordner mit der fertigen Videodatei.

---

## 4. Übersicht aller Reiter & Einstellungen

- **Standardwerte-Button:** Jeder Reiter besitzt oben rechts die Schaltfläche **↺ Standardwerte**, um alle Regler dieses Bereichs auf einmal zurückzusetzen.
- **Einzel-Reset:** Hinter jedem Schieberegler setzt das kleine **`×`** genau diesen einen Wert auf den Standard zurück.
- **Hilfetexte:** Fahren Sie mit der Maus über eine Beschriftung (`ⓘ`), um eine deutsche Erklärung des jeweiligen Reglers einzublenden.
- **Log-Reiter:** Zeigt alle Ladevorgänge, die Anzahl erkannter Sterne und eventuelle Hinweise mit Zeitstempel (inkl. **Copy**-Button).

---

## 5. Häufige Fragen & Problemlösungen

- **Im Export-Reiter steht „FFmpeg nicht gefunden“:**
  Installieren Sie FFmpeg wie in [Abschnitt 2](#2-installation) beschrieben und starten Sie Astro Fly neu. Der Export von Einzelbildern (PNG / 16-Bit TIFF) funktioniert auch ohne FFmpeg.
- **Die Sternerkennung findet zu viele oder zu wenige Sterne:**
  Passen Sie im Reiter **Stars & depth** die **Sensitivity** an (niedriger = nur helle Hauptsterne, höher = auch schwache Hintergrundsterne) und klicken Sie ggf. auf **Sterne jetzt neu analysieren**.
- **Das Starless- und Stars-Only-Bild passen nicht genau übereinander:**
  Stellen Sie sicher, dass beide Bilder exakt dieselbe Pixelgröße und denselben Bildausschnitt haben (aus demselben gestreckten Summenbild getrennt).

---

## 6. Für Entwickler: Selbst kompilieren

Voraussetzung ist eine aktuelle [Rust-Toolchain](https://rustup.rs/) (`cargo`):

```bash
git clone https://github.com/bjoernwemhoener-tech/astro-fly.git
cd astro-fly
cargo run --release
```

Weitere Hinweise für Releases, Homebrew-Tap und Winget finden sich in [PUBLISHING.md](PUBLISHING.md).

---

## Lizenz

Veröffentlicht unter der [MIT-Lizenz](LICENSE).
