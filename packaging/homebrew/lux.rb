# Reference copy of the Homebrew cask.
# The live tap is https://github.com/lcajigasm/homebrew-tap (Casks/lux.rb),
# updated automatically from GitHub Releases after macOS Developer ID signing,
# Apple notarization, stapling, and Gatekeeper verification pass.
cask "lux" do
  version "1.8.2"
  sha256 "6fa2eedb2cc5eedd0a20a4a7c917afc483960d76cfc332028082366b7c52ae85"

  url "https://github.com/lcajigasm/lux/releases/download/v#{version}/lux-macos-universal.dmg"
  name "Lux"
  desc "Ultra-fast native code editor"
  homepage "https://github.com/lcajigasm/lux"

  depends_on :macos

  # Bundle id dev.lux.editor. Settings live in ~/.config/lux (settings.json).
  app "Lux.app"
  # Puts `lux` on PATH. The binary is the bundle CLI, which opens the
  # running editor or starts Lux.app.
  binary "#{appdir}/Lux.app/Contents/SharedSupport/bin/lux", target: "lux"

  zap trash: [
    "~/.config/lux",
    "~/Library/Saved Application State/dev.lux.editor.savedState",
  ]
end
