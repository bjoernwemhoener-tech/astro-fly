cask "astro-fly" do
  arch arm: "arm64", intel: "x86_64"

  version "1.0.0"
  sha256 arm:   "8cedd69fd5eeede0ba93e9fe5c28aca046dcc13711e979dd593d9bd15696d388",
         intel: "8580cf3cb57cede8bfb17213cd5a4518e528f41de3d7436e8b4e8e029108cde4"

  url "https://github.com/bjoernwemhoener-tech/astro-fly/releases/download/v#{version}/Astro-Fly-macOS-#{arch}.dmg"
  name "Astro Fly"
  desc "3D Astrophotography Star Flythrough Video Generator"
  homepage "https://github.com/bjoernwemhoener-tech/astro-fly"

  # Automatically installs FFmpeg for MP4 (H.264 / HEVC) and MOV (ProRes 422) video export
  depends_on formula: "ffmpeg"

  app "Astro Fly.app"

  zap trash: [
    "~/Library/Application Support/Astro Fly",
    "~/Library/Preferences/com.bjoernwemhoener.astrofly.plist",
  ]
end
