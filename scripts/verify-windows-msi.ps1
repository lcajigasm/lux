# Run in a disposable, interactive Windows x64 VM using PowerShell 7 -STA.
# /a creates an administrative image without registering Lux on the host.
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $Package,
    [Parameter(Mandatory)] [ValidatePattern('^v?\d+\.\d+\.\d+$')] [string] $Version,
    [Parameter(Mandatory)] [ValidatePattern('^[a-fA-F0-9]{64}$')] [string] $ExpectedSha256,
    [Parameter(Mandatory)] [switch] $DisposableDesktop
)
$ErrorActionPreference = 'Stop'
if (!$IsWindows -or !$DisposableDesktop -or ![Environment]::UserInteractive) {
    throw 'Use an isolated interactive Windows desktop with -DisposableDesktop'
}
if ([Threading.Thread]::CurrentThread.ApartmentState -ne 'STA') { throw 'Run pwsh -STA' }
if (Get-Process -Name lux -ErrorAction SilentlyContinue) { throw 'Close existing Lux instances' }
$path = (Resolve-Path -LiteralPath $Package).Path
if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $ExpectedSha256) {
    throw 'SHA-256 mismatch'
}
$Version = $Version.TrimStart('v')
$root = Join-Path ([IO.Path]::GetTempPath()) ('lux-verify-' + [Guid]::NewGuid())
$null = New-Item -ItemType Directory -Path $root
$target = Join-Path $root 'image'
$fixture = Join-Path $root 'lux smoke.txt'
$payload = 'Lux café — 東京'
$utf8 = [Text.UTF8Encoding]::new($false)
$editor = $null
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class LuxSmokeWindow {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
}
'@

function Wait-LuxCondition([scriptblock] $Condition, [string] $Failure) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        if (& $Condition) { return }
        if ($editor.HasExited) { throw "Editor exited during verification. $Failure" }
        Start-Sleep -Milliseconds 100
    } while ($clock.Elapsed.TotalSeconds -lt 30)
    throw $Failure
}

function Send-LuxKeys([string] $Keys) {
    $editor.Refresh()
    if (!$editor.MainWindowHandle -or [LuxSmokeWindow]::GetForegroundWindow() -ne $editor.MainWindowHandle) {
        throw 'Lux lost focus. Refusing to send input'
    }
    [Windows.Forms.SendKeys]::SendWait($Keys)
}

try {
    $install = Start-Process -FilePath 'msiexec.exe' -ArgumentList "/a `"$path`" /qn TARGETDIR=`"$target`"" -PassThru -Wait
    if ($install.ExitCode -ne 0) { throw "MSI extraction failed: $($install.ExitCode)" }
    $bins = @(Get-ChildItem -LiteralPath $target -Filter 'lux.exe' -Recurse -File)
    if ($bins.Count -ne 1) { throw 'Expected exactly one packaged lux.exe' }
    $exe = $bins[0].FullName
    # AMD64 IMAGE_FILE_MACHINE in the PE file header.
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($exe))
    try {
        $reader.BaseStream.Position = 0x3c
        $reader.BaseStream.Position = $reader.ReadUInt32()
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
            throw 'Not an AMD64 PE image'
        }
    } finally { $reader.Dispose() }
    $actual = (& $exe --version | Out-String).Trim()
    if ($LASTEXITCODE -ne 0 -or $actual -ne "lux $Version") { throw "Unexpected version: $actual" }
    [IO.File]::WriteAllText($fixture, 'old', $utf8)
    foreach ($phase in @('save', 'reopen')) {
        $editor = Start-Process -FilePath $exe -ArgumentList "`"$fixture`"" -PassThru -WorkingDirectory $root
        Wait-LuxCondition {
            $editor.Refresh()
            $editor.MainWindowHandle -and $editor.MainWindowTitle.Contains('lux smoke.txt')
        } 'Fixture window did not appear'
        $null = [LuxSmokeWindow]::SetForegroundWindow($editor.MainWindowHandle)
        Wait-LuxCondition { [LuxSmokeWindow]::GetForegroundWindow() -eq $editor.MainWindowHandle } 'Focus failed'
        Send-LuxKeys '^a'
        if ($phase -eq 'save') {
            [Windows.Forms.Clipboard]::SetText($payload)
            Send-LuxKeys '^v'
            Send-LuxKeys '^s'
            Wait-LuxCondition { [IO.File]::ReadAllText($fixture, $utf8) -ceq $payload } 'Save failed'
        } else {
            [Windows.Forms.Clipboard]::SetText('sentinel')
            Send-LuxKeys '^c'
            Wait-LuxCondition { [Windows.Forms.Clipboard]::GetText() -ceq $payload } 'Reopen/copy failed'
        }
        if (!$editor.CloseMainWindow() -or !$editor.WaitForExit(15000) -or $editor.ExitCode -ne 0) {
            throw 'Lux did not exit cleanly'
        }
    }
    Write-Output "PASS Windows $Version $ExpectedSha256 extraction, x64 executable, clipboard, save and reopen"
} finally {
    if ($editor -and !$editor.HasExited) { $editor.Kill(); $editor.WaitForExit() }
    Remove-Item -LiteralPath $root -Recurse -Force
}
