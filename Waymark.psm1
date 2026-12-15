$script:Exe = Join-Path $PSScriptRoot 'waymark.exe'
if (-not (Test-Path -LiteralPath $script:Exe)) {
    $script:Exe = Join-Path $PSScriptRoot 'target\release\waymark.exe'
}
function Invoke-Waymark {
    param($Command, $Target)
    $values = @()
    if ($PSBoundParameters.ContainsKey('Command')) { $values += $Command }
    if ($PSBoundParameters.ContainsKey('Target')) { $values += $Target }
    $values += $args
    foreach ($value in $values) {
        if ([string]::IsNullOrEmpty($value)) { throw '空の引数は指定できません。' }
    }
    $previous = [Console]::OutputEncoding
    try {
        [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
        # 5.1 はリダイレクトした stderr を NativeCommandError として扱う。
        # この関数内だけで中断を防ぎ、Rust の stderr と終了コードをそのまま返す。
        $ErrorActionPreference = 'Continue'
        $PSNativeCommandUseErrorActionPreference = $false
        if ($Command -cin 'cd','c') {
            $destination = & $script:Exe @values
            if ($LASTEXITCODE -eq 0) {
                Set-Location -LiteralPath $destination -ErrorAction Stop
            }
        } else {
            & $script:Exe @values
        }
    } finally {
        [Console]::OutputEncoding = $previous
    }
}
$commands = @('Invoke-Waymark')
if (-not (Get-Command wm -ErrorAction SilentlyContinue)) {
    Set-Alias -Name wm -Value Invoke-Waymark -Scope Script
    $commands += 'wm'
    Export-ModuleMember -Function Invoke-Waymark -Alias wm
} else {
    Export-ModuleMember -Function Invoke-Waymark
}
Register-ArgumentCompleter -CommandName $commands -ParameterName Command -ScriptBlock {
    param($commandName,$parameterName,$word)
    'cd','open','add','list','show','remove','rename','edit','export','import','help','version','c','o','ls','rm','mv' |
        Where-Object { $_.StartsWith($word, [StringComparison]::OrdinalIgnoreCase) }
}
Register-ArgumentCompleter -CommandName $commands -ParameterName Target -ScriptBlock {
    param($commandName,$parameterName,$word,$ast,$bound)
    if ($bound.Command -in 'cd','c','open','o','show','remove','rm','rename','mv','edit') {
        Invoke-Waymark list 2>$null | ForEach-Object {
            $name = ($_ -split "\t",2)[0]
            if ($name.StartsWith($word,[StringComparison]::OrdinalIgnoreCase)) { $name }
        }
    }
}
