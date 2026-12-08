# Homebrew-Installation vorbereiten (Schritt-für-Schritt)

Damit macOS-Nutzer **Astro Fly** (inkl. automatischer Installation von FFmpeg) per Homebrew installieren können, legen Sie einmalig ein eigenes „Tap“-Repository auf GitHub an.

## Schritt 1: Erstes GitHub-Release erstellen
Führen Sie im Hauptprojekt `astro-fly-rs` einmalig ein Release aus (z. B. `git tag v1.0.0 && git push origin v1.0.0`).
Warten Sie, bis der GitHub-Actions-Workflow abgeschlossen ist, und öffnen Sie im Release die Datei **`SHA256SUMS.txt`**.

## Schritt 2: Werte in `astro-fly.rb` eintragen
Öffnen Sie die Datei `packaging/homebrew/astro-fly.rb` und ersetzen Sie:
1. `YOUR_GITHUB_USERNAME` → Ihr GitHub-Benutzername
2. `REPLACE_WITH_ARM64_DMG_SHA256_FROM_RELEASE` → die Prüfsumme aus `SHA256SUMS.txt` neben `Astro-Fly-macOS-arm64.dmg`
3. `REPLACE_WITH_X86_64_DMG_SHA256_FROM_RELEASE` → die Prüfsumme aus `SHA256SUMS.txt` neben `Astro-Fly-macOS-x86_64.dmg`

## Schritt 3: Homebrew-Tap auf GitHub anlegen
1. Erstellen Sie auf [https://github.com/new](https://github.com/new) ein öffentliches Repository mit dem genauen Namen **`homebrew-tap`**.
2. Legen Sie darin einen Ordner **`Casks`** an und laden Sie Ihre bearbeitete Datei **`astro-fly.rb`** hinein (Pfad im Repository: `Casks/astro-fly.rb`).

## Fertig! So installieren Nutzer Ihre App
```bash
brew tap IHR_BENUTZERNAME/tap
brew install --cask astro-fly
```
Homebrew lädt automatisch die passende Version (Apple Silicon oder Intel), installiert FFmpeg für den Videoexport und legt **Astro Fly** direkt in den Programme-Ordner.
