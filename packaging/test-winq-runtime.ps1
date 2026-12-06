#Requires -Version 7
param([Parameter(Mandatory)] [string] $Bin)

$ErrorActionPreference = 'Stop'
$Bin = (Resolve-Path -LiteralPath $Bin).Path
$qemu = Join-Path $Bin 'qemu-system-x86_64.exe'
$img = Join-Path $Bin 'qemu-img.exe'
$scratch = Join-Path $env:RUNNER_TEMP "winq-smoke-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path $scratch | Out-Null

function Confirm-Help([string] $Option, [string] $Expected) {
    $result = & $qemu $Option help 2>&1 | Out-String
    Write-Host "$Option help matched against $Expected"
    if ($LASTEXITCODE -ne 0 -or $result -notmatch $Expected) {
        throw "WINQ-EMU failed $Option help ($LASTEXITCODE): $result"
    }
}

Push-Location $Bin
try {
    $version = & $qemu --version | Out-String
    if ($LASTEXITCODE -ne 0 -or $version -notmatch 'QEMU emulator version 11\.0\.0') {
        throw "Unexpected QEMU version: $version"
    }
    Write-Host $version.Trim()
    Confirm-Help '-accel' 'whpx'
    Confirm-Help '-device' '(?s)(?=.*virtio-vga-gl)(?=.*virtio-9p-pci)(?=.*virtio-sound-pci)(?=.*hda-duplex)(?=.*AC97)'
    Confirm-Help '-display' '(?m)^\s*sdl\s*$'
    Confirm-Help '-chardev' 'qemu-vdagent'
    $gpu = & $qemu -device 'virtio-vga-gl,help' 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0 -or $gpu -notmatch '(?s)(?=.*blob)(?=.*hostmem)(?=.*venus)(?=.*xres)(?=.*yres)') {
        throw "Missing WINQ-EMU GPU properties: $gpu"
    }
    $disk = Join-Path $scratch 'disk.qcow2'
    New-Item -ItemType File -Path $disk | Out-Null
    & $img create -f qcow2 $disk 1G
    if ($LASTEXITCODE -ne 0) { throw 'qemu-img create failed' }
    & $img resize -f qcow2 $disk 2G
    if ($LASTEXITCODE -ne 0) { throw 'qemu-img resize failed' }
    $info = & $img info --output=json $disk | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0 -or $info.format -ne 'qcow2' -or $info.'virtual-size' -ne 2GB) {
        throw 'qemu-img did not report a 2 GiB QCOW2 disk'
    }

    # The actual GUI-subsystem QEMU binary must expose QMP even with no GPU or WHPX.
    $listener = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
    $listener.Start()
    $port = $listener.LocalEndpoint.Port
    $listener.Stop()
    $id = [guid]::NewGuid().ToString()
    $iso = Join-Path $scratch 'installer.iso'
    [IO.File]::WriteAllBytes($iso, [byte[]]::new(2048))
    $code = Join-Path $Bin 'share/edk2-x86_64-code.fd'
    $varsTemplate = Join-Path $Bin 'share/edk2-i386-vars.fd'
    $vars = Join-Path $scratch 'nvram.fd'
    Copy-Item -LiteralPath $varsTemplate -Destination $vars
    $start = [Diagnostics.ProcessStartInfo]::new((Join-Path $Bin 'qemu-system-x86_64w.exe'))
    $start.WorkingDirectory = $Bin
    $start.UseShellExecute = $false
    $start.RedirectStandardError = $true
    foreach ($arg in @('-L', 'share', '-machine', 'q35,accel=tcg', '-S',
        '-display', 'none', '-vga', 'none', '-m', '256M',
        '-device', 'virtio-vga',
        '-drive', "if=pflash,format=raw,unit=0,readonly=on,file=$($code.Replace(',', ',,'))",
        '-drive', "if=pflash,format=raw,unit=1,file=$($vars.Replace(',', ',,'))",
        '-drive', "file=$($disk.Replace(',', ',,')),if=none,format=qcow2,id=disk",
        '-device', 'virtio-blk-pci,drive=disk,bootindex=1',
        '-drive', "file=$($iso.Replace(',', ',,')),if=none,media=cdrom,id=iso",
        '-device', 'ide-cd,bus=ide.0,unit=0,drive=iso,bootindex=0',
        '-device', 'virtio-serial-pci',
        '-chardev', 'qemu-vdagent,id=vdagent,name=vdagent,clipboard=on,mouse=off',
        '-device', 'virtserialport,chardev=vdagent,id=vdagent,name=com.redhat.spice.0',
        '-fsdev', "local,id=fsdev0,path=$($scratch.Replace(',', ',,')),security_model=mapped-xattr",
        '-device', 'virtio-9p-pci,fsdev=fsdev0,mount_tag=shared',
        '-uuid', $id, '-qmp', "tcp:127.0.0.1:${port},server=on,wait=off")) {
        $start.ArgumentList.Add($arg)
    }
    $process = [Diagnostics.Process]::Start($start)
    $errors = $process.StandardError.ReadToEndAsync()
    $client = [Net.Sockets.TcpClient]::new()
    try {
        for ($attempt = 0; $attempt -lt 40 -and !$client.Connected -and !$process.HasExited; $attempt++) {
            try { $client.Connect('127.0.0.1', $port) } catch { Start-Sleep -Milliseconds 250 }
        }
        if (!$client.Connected) { throw 'QMP connection failed' }
        $stream = $client.GetStream()
        $stream.ReadTimeout = 5000
        $in = [IO.StreamReader]::new($stream)
        $out = [IO.StreamWriter]::new($stream)
        $out.AutoFlush = $true
        if (!($in.ReadLine() | ConvertFrom-Json).QMP) { throw 'Missing QMP greeting' }
        $out.WriteLine('{"execute":"qmp_capabilities"}')
        if (($in.ReadLine() | ConvertFrom-Json).error) { throw 'QMP negotiation failed' }
        $out.WriteLine('{"execute":"query-uuid"}')
        if (($in.ReadLine() | ConvertFrom-Json).return.UUID -ne $id) { throw 'QMP identity mismatch' }
        $out.WriteLine('{"execute":"query-mice"}')
        $mice = ($in.ReadLine() | ConvertFrom-Json).return
        if (!$mice -or ($mice | Where-Object absolute) -or !($mice | Where-Object current)) {
            throw 'Expected a relative mouse with clipboard sharing enabled and no USB tablet'
        }
        $out.WriteLine('{"execute":"cont"}')
        Start-Sleep -Seconds 5
        $out.WriteLine('{"execute":"quit"}')
        if (!$process.WaitForExit(10000) -or $process.ExitCode -ne 0) { throw 'QMP quit failed' }
        if ((Get-FileHash -LiteralPath $vars).Hash -eq (Get-FileHash -LiteralPath $varsTemplate).Hash) {
            throw 'EDK2 did not persist its boot variables'
        }
        Write-Host 'EDK2 booted under TCG and saved variables to the per-VM store'
        Write-Host 'Verified loopback QMP, VM UUID, indexed storage, clipboard channel and 9p device creation'
    }
    finally {
        $client.Dispose()
        if (!$process.HasExited) { $process.Kill() }
        $process.WaitForExit()
        $errors.GetAwaiter().GetResult() | Write-Host
        $process.Dispose()
    }
}
finally {
    Pop-Location
}
