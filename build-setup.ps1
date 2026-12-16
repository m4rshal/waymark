$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $target = 'x86_64-pc-windows-msvc'
    cargo build --release --locked --target $target
    if ($LASTEXITCODE) { throw '本体のビルドに失敗しました。' }
    $metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'メタデータの取得に失敗しました。' }
    $env:WAYMARK_SETUP_EXE = Join-Path $metadata.target_directory "$target\release\waymark.exe"
    $env:WAYMARK_SETUP_VERSION = (Import-PowerShellDataFile .\Waymark.psd1).ModuleVersion
    $name = "Waymark-Setup-$env:WAYMARK_SETUP_VERSION-windows-x64.exe"
    $output = Join-Path $metadata.target_directory $name
    $test = Join-Path $metadata.target_directory 'waymark-setup-tests.exe'
    rustc --edition=2024 --target $target --test .\installer\main.rs -o $test
    if ($LASTEXITCODE) { throw 'Setup テストのビルドに失敗しました。' }
    & $test
    if ($LASTEXITCODE) { throw 'Setup テストに失敗しました。' }
    rustc --edition=2024 --target $target -C opt-level=3 -C strip=symbols .\installer\main.rs -o $output
    if ($LASTEXITCODE) { throw 'Setup のビルドに失敗しました。' }
    & $output --version
    if ($LASTEXITCODE) { throw 'Setup の起動に失敗しました。' }
    $hash = (Get-FileHash -LiteralPath $output -Algorithm SHA256).Hash
    Set-Content -LiteralPath "$output.sha256" -Value "$hash  $name" -Encoding ASCII
    Write-Output $output
} finally {
    Remove-Item Env:WAYMARK_SETUP_EXE,Env:WAYMARK_SETUP_VERSION -ErrorAction SilentlyContinue
    Pop-Location
}
