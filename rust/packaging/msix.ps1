# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
# Đóng gói Kleaner-<ver>.msix cho Microsoft Store (Store tự ký). Chạy từ rust/: powershell -File packaging/msix.ps1
$ErrorActionPreference = 'Stop'
$rust = Split-Path $PSScriptRoot
$root = Split-Path $rust
$ver = (Select-String -Path "$rust\Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$out = "$rust\target\msix"
Remove-Item $out -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory "$out\Assets" | Out-Null

Push-Location $rust
cargo build --release
if ($LASTEXITCODE) { throw 'cargo build lỗi' }
python packaging\notices.py
Pop-Location

Copy-Item "$rust\target\release\kleaner.exe" "$out\Kleaner.exe"
Copy-Item "$root\notices\*.txt" $out
(Get-Content "$PSScriptRoot\msix\AppxManifest.xml" -Raw -Encoding UTF8).Replace('{VER}', "$ver.0") | Set-Content "$out\AppxManifest.xml" -Encoding UTF8

Add-Type -AssemblyName System.Drawing
$src = [Drawing.Image]::FromFile("$rust\ui\logo.png")
foreach ($a in @(@('StoreLogo', 50), @('Square44x44Logo', 44), @('Square150x150Logo', 150))) {
    $b = New-Object Drawing.Bitmap $a[1], $a[1]
    $g = [Drawing.Graphics]::FromImage($b)
    $g.InterpolationMode = 'HighQualityBicubic'
    $g.DrawImage($src, 0, 0, $a[1], $a[1])
    $b.Save("$out\Assets\$($a[0]).png")
    $g.Dispose(); $b.Dispose()
}
$src.Dispose()

$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" | Sort-Object FullName | Select-Object -Last 1
& $makeappx.FullName pack /o /d $out /p "$root\Kleaner-$ver.msix"
if ($LASTEXITCODE) { throw 'makeappx lỗi' }
