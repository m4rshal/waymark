$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
try {
    $target = 'x86_64-pc-windows-msvc'
    cargo build --locked --release --target $target
    if ($LASTEXITCODE) { throw 'ビルド失敗' }
    $metadata = cargo metadata --locked --format-version 1 --filter-platform $target | ConvertFrom-Json
    if ($LASTEXITCODE) { throw '依存情報の取得失敗' }
    $version = (Import-PowerShellDataFile .\Waymark.psd1).ModuleVersion
    $exe = Join-Path $metadata.target_directory "$target\release\waymark.exe"
    if ((& $exe version) -cne "Waymark $version") { throw 'バージョンが一致しません。' }
    $name = "Waymark-$version-windows-x64"
    $stage = Join-Path $metadata.target_directory ([guid]::NewGuid().ToString())
    [void][IO.Directory]::CreateDirectory("$stage\licenses")
    Copy-Item -LiteralPath $exe -Destination $stage
    foreach ($file in 'Waymark.psd1','Waymark.psm1','install.ps1','uninstall.ps1','README.md','CHANGELOG.md','LICENSE') {
        Copy-Item -LiteralPath (Join-Path $PSScriptRoot $file) -Destination $stage
    }
    foreach ($pkg in $metadata.packages) {
        if ($pkg.id -eq $metadata.resolve.root) { continue }
        $license = Join-Path (Split-Path $pkg.manifest_path) 'LICENSE-MIT'
        Copy-Item -LiteralPath $license -Destination "$stage\licenses\$($pkg.name)-$($pkg.version).txt"
    }
    $zip = Join-Path $metadata.target_directory "$name.zip"
    Compress-Archive -Path "$stage\*" -DestinationPath $zip -Force
    $hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash
    Set-Content -LiteralPath "$zip.sha256" -Value "$hash  $name.zip" -Encoding ASCII
    Write-Output $zip
} finally {
    Pop-Location
}
