# Winget-Installation vorbereiten (Schritt-für-Schritt)

Die 4 Dateien in diesem Ordner entsprechen exakt dem offiziellen Microsoft-Winget-Format (Version 1.6.0). Sie installieren `astro-fly.exe` sowie automatisch das benötigte `Gyan.FFmpeg`-Paket für den Videoexport.

## Schritt 1: Erstes GitHub-Release erstellen
Nachdem Ihr erstes Release (z. B. `v1.0.0`) über GitHub Actions fertig gebaut wurde, öffnen Sie im Release die Datei **`SHA256SUMS.txt`** und kopieren die Prüfsumme neben **`Astro-Fly-Windows-x64.zip`**.

## Schritt 2: Platzhalter ersetzen
Ersetzen Sie in den Dateien dieses Ordners:
1. `YOUR_GITHUB_USERNAME` → Ihr GitHub-Benutzername (in allen `.yaml`-Dateien)
2. `REPLACE_WITH_WINDOWS_ZIP_SHA256_FROM_RELEASE` → die kopierte SHA256-Prüfsumme (in `BjoernWemhoener.AstroFly.installer.yaml`)

## Schritt 3: Bei Microsoft Winget einreichen
Die einfachste Methode (auf einem Windows-PC):
1. Installieren Sie einmalig Microsofts offizielles Einreichungs-Tool:
   ```powershell
   winget install Microsoft.WingetCreate
   ```
2. Prüfen und senden Sie die Manifeste automatisch als Pull Request:
   ```powershell
   wingetcreate submit packaging\winget
   ```
Alternativ können Sie auf GitHub das Repository [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) forken, die 4 Dateien unter `manifests/b/BjoernWemhoener/AstroFly/1.0.0/` ablegen und einen Pull Request eröffnen.

## Fertig! So installieren Windows-Nutzer Ihre App
```powershell
winget install BjoernWemhoener.AstroFly
```
