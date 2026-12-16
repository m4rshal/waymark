param([Parameter(Mandatory=$true)][string]$Installer,[string]$OutputRoot="$PSScriptRoot\..\target\winget",[switch]$Validate)
$ErrorActionPreference = 'Stop'
$version = (Import-PowerShellDataFile "$PSScriptRoot\..\Waymark.psd1").ModuleVersion
$expected = "Waymark-Setup-$version-windows-x64.exe"
$item = Get-Item -LiteralPath $Installer
if ($item.Name -cne $expected) { throw "配布ファイル名が一致しません: $expected" }
$hash = (Get-FileHash -LiteralPath $item.FullName -Algorithm SHA256).Hash
$dest = Join-Path $OutputRoot "m\m4rshal\Waymark\$version"
[void][IO.Directory]::CreateDirectory($dest)
$manifest = @"
PackageIdentifier: m4rshal.Waymark
PackageVersion: $version
PackageLocale: ja-JP
Publisher: m4rshal
PublisherUrl: https://github.com/m4rshal
PackageName: Waymark
PackageUrl: https://github.com/m4rshal/waymark
License: MIT
LicenseUrl: https://github.com/m4rshal/waymark/blob/main/LICENSE
ShortDescription: PowerShell 向けディレクトリブックマークツール
InstallerType: exe
Scope: user
InstallModes:
- silent
- silentWithProgress
InstallerSwitches:
  Silent: install --silent
  SilentWithProgress: install --silent
UpgradeBehavior: install
Installers:
- Architecture: x64
  InstallerUrl: https://github.com/m4rshal/waymark/releases/download/v$version/$expected
  InstallerSha256: $hash
  AppsAndFeaturesEntries:
  - DisplayName: Waymark
    Publisher: m4rshal
    DisplayVersion: $version
    ProductCode: m4rshal.Waymark
ManifestType: singleton
ManifestVersion: 1.6.0
"@
[IO.File]::WriteAllText((Join-Path $dest 'm4rshal.Waymark.yaml'),$manifest,[Text.UTF8Encoding]::new($false))
if ($Validate) {
    winget validate --manifest $dest
    if ($LASTEXITCODE) { throw 'WinGet マニフェストの検証に失敗しました。' }
}
Write-Output $dest
