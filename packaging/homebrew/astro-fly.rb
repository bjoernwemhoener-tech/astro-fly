cask "astro-fly" do
  arch arm: "arm64", intel: "x86_64"

  version "1.0.0"
  sha256 arm:   "REPLACE_WITH_ARM64_DMG_SHA256_FROM_RELEASE",
         intel: "REPLACE_WITH_X86_64_DMG_SHA256_FROM_RELEASE"

  url "https://github.com/YOUR_GITHUB_USERNAME/astro-fly/releases/download/v#{version}/Astro-Fly-macOS-#{arch}.dmg"
  name "Astro Fly"
  desc "3D Astrophotography Star Flythrough Video Generator"
  homepage "https://github.com/YOUR_GITHUB_USERNAME/astro-fly"

  # Automatically installs FFmpeg for MP4 (H.264 / HEVC) and MOV (ProRes 422) video export
  depends_on formula: "ffmpeg"

  app "Astro Fly.app"

  zap trash: [
    "~/Library/Application Support/Astro Fly",
    "~/Library/Preferences/com.bjoernwemhoener.astrofly.plist",
  ]
end
