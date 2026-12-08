$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
if (!(Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Rust MSVC toolchain required. See README.md or use GitHub Actions.' }
$target = 'x86_64-pc-windows-msvc'
if (!(Get-Command rustup -ErrorAction SilentlyContinue)) { throw 'rustup required.' }
rustup target add $target
if ($LASTEXITCODE -ne 0) { throw 'Rust target setup failed.' }
cargo build --release --target $target
if ($LASTEXITCODE -ne 0) { throw 'Rust build failed. No installer generated.' }
$iscc = Get-Command ISCC.exe -ErrorAction SilentlyContinue
$compiler = if ($iscc) { $iscc.Source } else { Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe' }
if (!(Test-Path -LiteralPath $compiler)) { throw 'Inno Setup 6 is required to compile the installer.' }
& $compiler '.\installer\PowerProfile.iss'
if ($LASTEXITCODE -ne 0) { throw 'Installer build failed.' }
Get-Item '.\dist\PowerProfile-Setup-x64-v1.0.1.exe' | Select-Object FullName,Length
Get-FileHash '.\dist\PowerProfile-Setup-x64-v1.0.1.exe' -Algorithm SHA256
