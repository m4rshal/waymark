param([string]$ModuleRoot)
$ErrorActionPreference = 'Stop'
$folder = if ($PSVersionTable.PSEdition -eq 'Desktop') { 'WindowsPowerShell' } else { 'PowerShell' }
if (!$ModuleRoot) { $ModuleRoot = Join-Path ([Environment]::GetFolderPath('MyDocuments')) "$folder\Modules" }
$dest = Join-Path $ModuleRoot 'Waymark'
$marker = Join-Path $dest '.waymark-installed'
$managed = (Test-Path -LiteralPath $marker -PathType Leaf) -and ([IO.File]::ReadAllText($marker) -ceq 'Waymark')
if ((Test-Path -LiteralPath $dest) -and ((Get-Item -LiteralPath $dest -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
    throw "リンクされた導入先を変更できません: $dest"
}
$exe = Join-Path $PSScriptRoot 'waymark.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) {
    $exe = Join-Path $PSScriptRoot 'target\release\waymark.exe'
}
if (-not (Test-Path -LiteralPath $exe)) { throw '先に cargo build --release を実行してください。' }
if ((Test-Path -LiteralPath $dest) -and !$managed) { throw "既存のモジュールがあります: $dest" }
[void][IO.Directory]::CreateDirectory($dest)
Copy-Item -LiteralPath $exe,"$PSScriptRoot\Waymark.psd1","$PSScriptRoot\Waymark.psm1" -Destination $dest -Force
[IO.File]::WriteAllText("$dest\.waymark-installed",'Waymark')
Write-Output "導入しました。Import-Module '$dest\Waymark.psd1' を実行してください。"
