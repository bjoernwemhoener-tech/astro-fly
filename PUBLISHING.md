# Veröffentlichungs- & Release-Anleitung (für Maintainer)

## Neues Release veröffentlichen (automatische Builds für macOS, Windows & Linux)

Sobald Änderungen auf `main` gepusht wurden, genügt ein neuer Versions-Tag (z. B. `v1.0.1`), damit GitHub Actions automatisch alle Pakete baut und unter **Releases** bereitstellt:

```bash
cd ~/Desktop/Astro-Flight-Projekt/astro-fly-rs
git tag v1.0.1
git push origin v1.0.1
```

Nach ca. 5–10 Minuten stehen im GitHub-Release bereit:
- `Astro-Fly-macOS-arm64.dmg` & `.zip` (Apple Silicon)
- `Astro-Fly-macOS-x86_64.dmg` & `.zip` (Intel)
- `Astro-Fly-Windows-x64.zip` (Windows 64-Bit)
- `Astro-Fly-Linux-x64.tar.gz` (Linux 64-Bit)
- `SHA256SUMS.txt` (Prüfsummen für Homebrew & Winget)

## Lokales macOS-App-Bundle bauen

```bash
cd ~/Desktop/Astro-Flight-Projekt/astro-fly-rs
cargo build --release
./packaging/macos/build_macos_app.sh target/release/astro-fly dist arm64
```

## Homebrew & Winget aktualisieren

- **Homebrew-Tap:** Siehe [packaging/homebrew/README.md](packaging/homebrew/README.md) und [packaging/homebrew/astro-fly.rb](packaging/homebrew/astro-fly.rb).
- **Winget:** Siehe [packaging/winget/README.md](packaging/winget/README.md) und die Manifeste in `packaging/winget/`.
