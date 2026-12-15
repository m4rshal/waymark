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
if (!$managed) { throw 'Waymark の導入記録がありません。' }
foreach ($name in 'waymark.exe','Waymark.psd1','Waymark.psm1','.waymark-installed') {
    $file = Join-Path $dest $name
    if (Test-Path -LiteralPath $file) { Remove-Item -LiteralPath $file -Force }
}
if (!(Get-ChildItem -LiteralPath $dest -Force)) { [IO.Directory]::Delete($dest) }
Write-Output '削除しました。登録データは保持されています。'
