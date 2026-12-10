$ErrorActionPreference = 'SilentlyContinue'
$vhdx = Join-Path $env:LOCALAPPDATA 'Docker\wsl\disk\docker_data.vhdx'
if (-not (Test-Path $vhdx)) { exit 2 }
Get-Process 'Docker Desktop', 'com.docker.backend', 'com.docker.build', 'docker-agent' | Stop-Process -Force
wsl --shutdown
Start-Sleep -Seconds 3
$f = Join-Path $env:TEMP ('kleaner_compact_' + [guid]::NewGuid().ToString('N') + '.txt')
@("select vdisk file=`"$vhdx`"", 'attach vdisk readonly', 'compact vdisk', 'detach vdisk') | Set-Content -Path $f -Encoding ascii
diskpart /s $f | Out-Null
Remove-Item $f -Force
$app = Join-Path $env:ProgramFiles 'Docker\Docker\Docker Desktop.exe'
if (Test-Path $app) { Start-Process $app }
exit 0
