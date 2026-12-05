#Requires -Version 7
param(
    [Parameter(Mandatory)] [string] $Frontend,
    [Parameter(Mandatory)] [string] $Backend,
    [Parameter(Mandatory)] [string] $Notices,
    [Parameter(Mandatory)] [string] $Output
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$pin = Get-Content (Join-Path $PSScriptRoot 'winq-backend.json') -Raw | ConvertFrom-Json
if ((Get-FileHash -LiteralPath $Backend).Hash -ne $pin.sha256) {
    throw 'WINQ-EMU runtime SHA-256 does not match the pinned backend'
}
if ((Get-FileHash -LiteralPath $Notices).Hash -ne $pin.noticesSha256) {
    throw 'WINQ-EMU notices SHA-256 does not match the pinned backend'
}
$cargo = Get-Content (Join-Path $root 'Cargo.toml') -Raw
if ($cargo -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'Missing FARO version' }
$version = $Matches[1]
if ((Get-Item -LiteralPath $Frontend).VersionInfo.FileVersion -ne "$version.0") {
    throw 'The frontend executable version differs from Cargo.toml'
}

$name = "FARO-QEMU-MANAGER-$version-WINQ-EMU-portable"
$stage = Join-Path (New-Item -ItemType Directory -Path $Output -Force).FullName $name
New-Item -ItemType Directory -Path $stage | Out-Null
Expand-Archive -LiteralPath $Backend -DestinationPath $stage
$runtime = Join-Path $stage 'WINQ-EMU'
$bin = Join-Path $runtime 'bin'
Expand-Archive -LiteralPath $Notices -DestinationPath $runtime
foreach ($file in @('WINQ-EMU.exe', 'launch-vm.bat', 'winq-emu.ico')) {
    Remove-Item -LiteralPath (Join-Path $runtime $file)
}
foreach ($file in @('qemu-system-x86_64.exe', 'qemu-system-x86_64w.exe', 'qemu-img.exe',
    'SDL2.dll', 'libspice-server-1.dll', 'libvirglrenderer-1.dll', 'share/bios.bin',
    'share/bios-256k.bin', 'share/vgabios-virtio.bin', 'share/keymaps/en-us')) {
    if (!(Test-Path -LiteralPath (Join-Path $bin $file) -PathType Leaf)) { throw "Missing backend file $file" }
}
Copy-Item -LiteralPath $Frontend -Destination (Join-Path $stage 'faro-qem.exe')
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'portable.txt') -Destination $stage
Copy-Item -LiteralPath (Join-Path $root 'README.md') -Destination $stage
Copy-Item -LiteralPath (Join-Path $root 'LICENSE') -Destination (Join-Path $stage 'LICENSE.txt')
Copy-Item -LiteralPath (Join-Path $root 'assets/fonts/LICENSE-IBM-Plex.txt') -Destination $stage
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'winq-backend.json') -Destination $runtime

& (Join-Path $PSScriptRoot 'test-winq-runtime.ps1') -Bin $bin
$zip = Join-Path $Output "$name.zip"
Compress-Archive -LiteralPath $stage -DestinationPath $zip
$hash = (Get-FileHash -LiteralPath $zip).Hash.ToLowerInvariant()
"$hash  $name.zip" | Set-Content -LiteralPath (Join-Path $Output 'SHA256SUMS.txt') -Encoding ascii
