# Builds build\AutoPin-Setup-<version>.exe: the app, the licence notices, then the Inno Setup script.
# Needs Rust (rustup.rs), Inno Setup 6 (winget install JRSoftware.InnoSetup) and cargo-about
# (cargo install cargo-about --locked --features cli).
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
if ((Get-Content -Raw "$root\Cargo.toml") -notmatch '(?m)^version\s*=\s*"([^"]+)"') { throw 'No version in Cargo.toml' }
$version = $Matches[1]
$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe") |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 not found. Install it with: winget install JRSoftware.InnoSetup' }

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
# From the repo root, so cargo picks up .cargo\config.toml (static C runtime) and rust-toolchain.toml.
Push-Location $root
try {
    cargo build --release --locked -p autopin-app
    if ($LASTEXITCODE) { throw 'cargo build failed' }
    New-Item -ItemType Directory -Force "$root\build" | Out-Null
    cargo about generate --fail -o "$root\build\THIRD-PARTY-NOTICES.txt" about.hbs
    if ($LASTEXITCODE) { throw 'cargo about failed' }
} finally { Pop-Location }

$app = "$root\target\release\autopin.exe"
if ([Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($app)) -match 'VCRUNTIME140') { throw "$app needs VCRUNTIME140.dll; the static C runtime setting did not apply" }
& $iscc /Q "/DAppVersion=$version" "$root\packaging\windows\AutoPin.iss"
if ($LASTEXITCODE) { throw 'Inno Setup failed' }
Get-Item $app, "$root\build\AutoPin-Setup-$version.exe" |
    Select-Object Name, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 2) } }
