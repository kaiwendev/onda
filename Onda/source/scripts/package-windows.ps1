# A build on your own computer holds the paths of its folders, your user name with them. To share one, set
# RUSTFLAGS to `--remap-path-prefix=<your user folder>=~` and build it with `--target-dir target/share`.
param([string]$Exe = "$(Split-Path $PSScriptRoot)/target/release/Onda.exe")
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$version = (Select-String '^version = "([^"]+)"' "$root/Cargo.toml").Matches[0].Groups[1].Value
$out = New-Item -ItemType Directory -Force -Path "$root/dist/windows"
$portable = Join-Path $out "Onda-$version-windows-x86_64.exe"
$setup = Join-Path $out "Onda-$version-windows-x86_64-Setup.exe"
Copy-Item $Exe $portable -Force
Copy-Item $portable $setup -Force
# Setup removes this trailer when it installs the portable payload.
[IO.File]::AppendAllText($setup, "OndaApp.Setup.v1", [Text.Encoding]::ASCII)
Get-Item $portable, $setup
