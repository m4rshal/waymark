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
    # CI の親スコープが Stop でも、呼び出し元の設定に依存せず異常終了を検査する。
    $module = Get-Module Waymark
    # -File で起動したローカル実行でも CI と同じ条件にする。テスト用モジュールのみに設定する。
    & $module {
        $script:ErrorActionPreference = 'Stop'
        $script:PSNativeCommandUseErrorActionPreference = $true
    }
    foreach ($preference in 'Continue','Stop') {
        & {
            $ErrorActionPreference = $preference
            foreach ($name in '日本誤','missing') {
                $expected = "Waymark: 未登録: $name"
                if ($name -eq '日本誤') { $expected += '（候補: 日本語）' }
                $failure = wm cd $name 2>&1
                Assert-Waymark ($LASTEXITCODE -eq 1 -and $PWD.Path -eq $root) "cd 失敗時の状態 ($preference)"
                Assert-Waymark ("$failure" -ceq $expected) "stderr ($preference): $failure"
                $output = wm c $name
                Assert-Waymark ($LASTEXITCODE -eq 1 -and $PWD.Path -eq $root -and $null -eq $output) "非転送時の状態 ($preference)"
            }
            $failure = wm show missing 2>&1
            Assert-Waymark ($LASTEXITCODE -eq 1 -and "$failure" -ceq 'Waymark: 未登録: missing') 'show の異常終了'
            Assert-Waymark ($ErrorActionPreference -eq $preference) '呼び出し元の設定保持'
        }
    }
    Assert-Waymark ((& $module { $ErrorActionPreference -eq 'Stop' -and $PSNativeCommandUseErrorActionPreference })) 'モジュールの設定保持'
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
    # -Command から実行した場合もモジュールから見える位置に既存コマンドを用意する。
    if (Test-Path Function:\global:wm) { throw 'テスト用の独立したシェルが必要です。' }
    function global:wm { '既存' }
    try {
        Import-Module "$Source\Waymark.psd1"
        Assert-Waymark ((wm) -eq '既存') 'wm 衝突'
        Assert-Waymark ((Invoke-Waymark version) -like 'Waymark *') '完全名'
        Remove-Module Waymark
    } finally {
        Remove-Item -LiteralPath Function:\wm
    }
    Assert-Waymark (!(Test-Path Function:\global:wm)) 'テスト用関数の削除'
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
