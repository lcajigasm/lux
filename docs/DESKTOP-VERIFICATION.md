# Desktop package verification

Run against a trusted build on a fresh machine for each OS. Record the OS,
GPU and driver, locale, commit, version, SHA-256, command output and failing
step. Compare against a separately verified release digest. A locally
calculated hash identifies a test build but does not authenticate it.

## Debian x86-64

Use a non-root account. Install the package runtime dependencies and
`desktop-file-utils`, `xvfb`, `xauth`, `xdotool`, `xclip` and a graphics driver
with working EGL. Run from the repository root.

```sh
scripts/verify-linux-deb.sh dist/lux-linux-amd64.deb "$VERSION" "$EXPECTED_SHA256"
cargo test --locked -p lux-term --lib pty::
```

The check extracts the package into a private directory, checks package
metadata, the launcher, icon, font digests and licenses, and runs the packaged
editor with an isolated home and X11 display. It pastes Unicode text, saves
it, checks the file bytes and copies the contents after a fresh launch.
It exercises X11, leaving native Wayland verification outstanding.

## Windows x64

Use a **disposable interactive VM** with a clean account and an unlocked
desktop. The test takes focus and replaces the clipboard. Keep other
applications closed. Use PowerShell 7 in STA mode.

```powershell
pwsh -STA -File scripts/verify-windows-msi.ps1 -Package dist/lux-windows-x86_64.msi -Version $env:VERSION -ExpectedSha256 $env:EXPECTED_SHA256 -DisposableDesktop
cargo test --locked -p lux-term --test conpty
```

The check requests an administrative image of the MSI, verifies the x64
executable and version, and exercises clipboard, save, clean exit and reopen.
It aborts if the editor loses focus. The image is temporary. It does not
test registration with Windows Installer. The current MSI is unsigned.

## Native checks still required

On separate snapshots of each clean system, complete each row before
updating [platform support](STATUS.md). Include screenshots or logs with
the observed result. A failed or unrun step stays open.

| Check | Evidence |
|---|---|
| Install and launch | Install the exact tested package through the OS package manager. Launch from the installed location under an ordinary user account. |
| File association | Open a text file containing spaces and non-ASCII characters in its path via the system file manager. Record whether Lux is offered without changing default applications. |
| Input method | Use an IME to compose, cancel, then commit a phrase. Save and reopen. Check that the phrase occurs once and no preedit text remains. |
| Terminal | Open the integrated terminal, run a command that prints a unique token, resize, then exit. Record the token and exit status. |
| Wayland | On Linux repeat clipboard, IME, save and reopen in a native Wayland session. Record the compositor and windowing backend. |
| Uninstall | Remove via the OS package manager. Verify installed binary and launcher removal, intact user files and no stale file association. |
