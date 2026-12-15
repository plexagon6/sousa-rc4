# Builds larp.exe from this folder (C:\src\larp) and installs it into the Sousa RC4 package's bin\.
# Run it with build-hdr.cmd (double-click). Close the game, the launcher and VS Code first.
$ErrorActionPreference = 'Stop'
$src = $PSScriptRoot
$bin = 'C:\Users\elMen\Downloads\LARP WORLD\larp-v1.3.2-rc.4-windows-AMD-FULL\Larp SOUSA rc4\bin'

Write-Host 'Stopping leftover build processes (they lock the shader files)...'
Get-Process cargo, rustc, dxc, build-script-build -ErrorAction SilentlyContinue | Stop-Process -Force
if (Get-Process larp -ErrorAction SilentlyContinue) { throw 'larp.exe is running: close the game and the launcher first.' }

Set-Location $src
$env:LARP_COMMIT = 'rc4-hdr-mapcursor3'   # the label the log's first line shows (a source zip has no git)
Write-Host 'Building larp (release). The first build takes a long time...'
cargo build --release -p larp
if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE): scroll up for the first 'error:' line." }

$exe = Join-Path $src 'target\release\larp.exe'
if (-not (Test-Path -LiteralPath $exe)) { throw "no $exe after the build" }
if (-not (Test-Path -LiteralPath $bin)) { throw "package bin\ not found: $bin" }

$target = Join-Path $bin 'larp.exe'
$backup = Join-Path $bin 'larp.exe.bak-before-hdr'
if (-not (Test-Path -LiteralPath $backup)) { Copy-Item -LiteralPath $target -Destination $backup }
Copy-Item -LiteralPath $exe -Destination $target -Force
Write-Host ''
Write-Host "Done. Installed: $target"
Write-Host "Your old larp.exe is kept as: $backup"
