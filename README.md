# Astro Fly (Rust – macOS, Windows & Linux)

**Astro Fly** erstellt räumliche 3D-Sternenflug-Animationen aus Astrofotografie-Aufnahmen (einem **Starless**-Nebel-/Galaxienbild und einem passenden **Stars-Only**-Sternenbild) und exportiert diese als flüssige Videos (**MP4 H.264**, **MP4 HEVC/H.265**, **MOV Apple ProRes 422**) oder Einzelbildsequenzen (**PNG 8-Bit** / **TIFF 16-Bit**).

---

## Funktionsumfang

- **Unterstützte Bildformate:** FITS (`BITPIX` 8, 16, 32, -32, -64; Graustufen & RGB), TIFF (8-, 16- und 32-Bit Float), PNG, JPEG.
- **Drag & Drop:** Ziehen Sie Starless- und Stars-Only-Dateien einfach direkt ins Fenster.
- **Interaktives Framing:** Grüner Startrahmen, rotierbarer orangefarbener Zielrahmen (`END (TOP)`), gelbes Fadenkreuz; ziehen verschiebt das Ziel, `Shift + Ziehen` verschiebt die Startansicht.
- **3D-Stern-Engine:** Automatische Sternerkennung mit echten fotografischen Stern-Sprites, 3D-Tiefenverteilung, Parallaxe, Wachstum & Nah-Aufhellung.
- **Bewegung & Effekte:** Easing-Profile, Speed-Curve, Kamera-Roll, Drift, Depth-dependent Glow, Twinkle, Motion Blur, Motion Trails und Vignette.
- **Live-Vorschau & Export:** Echtzeit-Vorschau mit Zeitleiste, Einzelframe-Export in voller Auflösung und Videoexport über FFmpeg.

---

## App lokal auf dem Mac starten

Öffnen Sie die **Terminal**-App und geben Sie nacheinander ein:

```bash
cd ~/Desktop/Astro-Flight-Projekt/astro-fly-rs
cargo run --release
```

### Fertige macOS-App (`Astro Fly.app` + `.dmg`) erstellen

```bash
cd ~/Desktop/Astro-Flight-Projekt/astro-fly-rs
cargo build --release
chmod +x packaging/macos/build_macos_app.sh
./packaging/macos/build_macos_app.sh
```

Danach finden Sie im Unterordner `dist/` sowohl `Astro Fly.app` als auch die fertige Installationsdatei `Astro-Fly-macOS-arm64.dmg`.

---

## Schritt-für-Schritt-Anleitung: Veröffentlichung über GitHub

Sie brauchen hierfür keinerlei Programmierkenntnisse.

### Schritt 1: Git-E-Mail prüfen (einmalig)
Damit GitHub Ihre Beiträge Ihrem Konto zuordnet, tragen Sie einmalig Ihre bei GitHub hinterlegte E-Mail-Adresse im Terminal ein:

```bash
git config --global user.email "ihre-email@beispiel.de"
```

### Schritt 2: Neues Repository auf GitHub anlegen
1. Öffnen Sie [https://github.com/new](https://github.com/new) im Browser (melden Sie sich bei GitHub an).
2. Geben Sie als **Repository name** `astro-fly` ein.
3. Wählen Sie **Public** (öffentlich – nötig für kostenlose GitHub Actions, Homebrew und Winget).
4. Lassen Sie alle Checkboxen („Add a README“, „.gitignore“, „License“) **ausgeschaltet**, da diese Dateien bereits in Ihrem Ordner vorhanden sind.
5. Klicken Sie auf **Create repository**.

### Schritt 3: Code hochladen
Führen Sie im Terminal folgende Befehle aus (ersetzen Sie `IHR_BENUTZERNAME` durch Ihren echten GitHub-Benutzernamen):

```bash
cd ~/Desktop/Astro-Flight-Projekt/astro-fly-rs
git remote add origin https://github.com/IHR_BENUTZERNAME/astro-fly.git
git push -u origin main
```

*(Falls Sie nach Passwort/Anmeldung gefragt werden, öffnet macOS bzw. GitHub automatisch die Browser-Anmeldung oder Sie installieren einmalig `brew install gh && gh auth login`.)*

### Schritt 4: Automatische Builds für macOS, Windows & Linux starten
Sobald Sie eine Versionsnummer („Tag“) wie `v1.0.0` an GitHub senden, baut GitHub **vollautomatisch** fertige Programme für macOS (Apple Silicon & Intel), Windows und Linux und stellt sie unter **Releases** zum Download bereit:

```bash
cd ~/Desktop/Astro-Flight-Projekt/astro-fly-rs
git tag v1.0.0
git push origin v1.0.0
```

Nach ca. 5–10 Minuten finden Sie auf Ihrer GitHub-Seite rechts unter **Releases** alle fertigen Dateien inkl. `SHA256SUMS.txt`.

---

## Installation über Homebrew (macOS) vorbereiten

Die fertige Vorlage liegt in [packaging/homebrew/astro-fly.rb](packaging/homebrew/astro-fly.rb). Eine ausführliche Schritt-für-Schritt-Anleitung finden Sie in [packaging/homebrew/README.md](packaging/homebrew/README.md).

Danach kann jeder macOS-Nutzer Ihre App inkl. FFmpeg mit zwei kurzen Befehlen installieren:

```bash
brew tap IHR_BENUTZERNAME/tap
brew install --cask astro-fly
```

---

## Installation über Winget (Windows) vorbereiten

Die fertigen Winget-Manifestdateien liegen im Ordner `packaging/winget/`. Eine leicht verständliche Schritt-für-Schritt-Anleitung finden Sie in [packaging/winget/README.md](packaging/winget/README.md).

Nach der Aufnahme in Microsofts Paketverzeichnis kann jeder Windows-Nutzer Ihre App (inkl. automatischer FFmpeg-Installation) installieren mit:

```powershell
winget install BjoernWemhoener.AstroFly
```

---

## Lizenz

Veröffentlicht unter der [MIT-Lizenz](LICENSE).
