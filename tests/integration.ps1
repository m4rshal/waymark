param([string]$Source = "$PSScriptRoot\..")
$ErrorActionPreference='Stop'
function Assert-Waymark($ok,$label) { if (!$ok) { throw $label } }
$old=$env:APPDATA
$root=Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString())
$env:APPDATA=$root
$path="$root\日本 語 [1] & x"
[void][IO.Directory]::CreateDirectory($path)
Push-Location -LiteralPath $root
try {
    $cdBefore=(Get-Alias cd).Definition
    & "$Source\install.ps1" -ModuleRoot "$root\Modules"
    Import-Module "$root\Modules\Waymark\Waymark.psd1" -Force
    $helpText = (wm help) -join "\n"
    $versionText = wm version
    Assert-Waymark ($versionText -ceq "Waymark $((Get-Module Waymark).Version)") 'バージョン一致'
    Assert-Waymark (((wm -h) -join "\n") -ceq $helpText -and $LASTEXITCODE -eq 0) '-h'
    Assert-Waymark (((wm --help) -join "\n") -ceq $helpText -and $LASTEXITCODE -eq 0) '--help'
    Assert-Waymark ((wm -v) -ceq $versionText -and $LASTEXITCODE -eq 0) '-v'
    Assert-Waymark ((wm --version) -ceq $versionText -and $LASTEXITCODE -eq 0) '--version'
    Assert-Waymark ((wm add 日本語 $path) -ceq '登録しました: 日本語') 'add'
    $ErrorActionPreference = 'Continue'
    $failure = wm cd 日本誤 2>&1
    $ErrorActionPreference = 'Stop'
    Assert-Waymark ($LASTEXITCODE -ne 0 -and $PWD.Path -eq $root -and "$failure" -match '候補: 日本語') '候補だけ表示'
    Assert-Waymark ((wm show 日本語) -eq $path) 'show'
    Assert-Waymark ((TabExpansion2 'wm cd 日' 7).CompletionMatches.CompletionText -contains '日本語') '補完'
    Assert-Waymark (@(wm c 日本語).Count -eq 0) 'c 無出力'
    Assert-Waymark ($PWD.Path -eq $path) 'cd'
    wm add here
    Assert-Waymark ((wm mv here home) -ceq '改名しました: here → home') 'mv'
    Assert-Waymark ((wm edit home ..) -ceq "変更しました: home → $root") 'edit'
    Assert-Waymark (@(wm cd home).Count -eq 0) 'cd 無出力'
    Assert-Waymark ($PWD.Path -eq $root) 'edit'
    wm export backup.json
    Assert-Waymark ((wm rm home) -ceq '削除しました: home') 'rm'
    wm remove 日本語
    wm import backup.json
    Assert-Waymark (@(wm ls).Count -eq 2) 'import'
    Assert-Waymark ((Get-Alias cd).Definition -eq $cdBefore) 'cd 衝突'
    Remove-Module Waymark
    function wm { '既存' }
    Import-Module "$Source\Waymark.psd1"
    Assert-Waymark ((wm) -eq '既存') 'wm 衝突'
    Assert-Waymark ((Invoke-Waymark version) -like 'Waymark *') '完全名'
    Remove-Module Waymark
    $marker = "$root\Modules\Waymark\.waymark-installed"
    [IO.File]::WriteAllText($marker,'unknown')
    foreach ($script in 'install.ps1','uninstall.ps1') {
        $blocked = $false
        try { & "$Source\$script" -ModuleRoot "$root\Modules" } catch { $blocked = $true }
        Assert-Waymark ($blocked -and (Test-Path -LiteralPath "$root\Modules\Waymark\waymark.exe")) '管理外の保護'
    }
    [IO.File]::WriteAllText($marker,'Waymark')
    & "$Source\uninstall.ps1" -ModuleRoot "$root\Modules"
    Assert-Waymark (!(Test-Path -LiteralPath "$root\Modules\Waymark")) '削除'
    Assert-Waymark (Test-Path -LiteralPath "$root\Waymark\bookmarks.json") 'データ保持'
    Write-Output "成功 $($PSVersionTable.PSVersion)"
} finally {
    Pop-Location
    $env:APPDATA=$old
    Remove-Item -LiteralPath $root -Recurse -Force
}
