$script:Store = Join-Path (Join-Path $env:APPDATA 'Waymark') 'bookmarks.json'

function Read-Waymarks {
    $items = @{}
    if (Test-Path -LiteralPath $script:Store) {
        $raw = Get-Content -LiteralPath $script:Store -Raw -Encoding UTF8 -ErrorAction Stop
        $data = ConvertFrom-Json -InputObject $raw -ErrorAction Stop
        if ($null -eq $data -or $data -isnot [pscustomobject]) {
            throw 'ブックマークの保存形式が不正です。'
        }
        foreach ($p in $data.PSObject.Properties) {
            if ($p.Value -isnot [string]) { throw 'ブックマークの値が不正です。' }
            $items[$p.Name] = $p.Value
        }
    }
    return $items
}

function Save-Waymarks($Items) {
    $dir = Split-Path -Parent $script:Store
    [void][IO.Directory]::CreateDirectory($dir)
    $tmp = Join-Path $dir ([guid]::NewGuid().ToString() + '.tmp')
    try {
        [IO.File]::WriteAllText($tmp, (ConvertTo-Json -InputObject $Items), (New-Object System.Text.UTF8Encoding($false)))
        if ([IO.File]::Exists($script:Store)) {
            [IO.File]::Replace($tmp, $script:Store, $null)
        } else {
            [IO.File]::Move($tmp, $script:Store)
        }
    } finally {
        if ([IO.File]::Exists($tmp)) { [IO.File]::Delete($tmp) }
    }
}

function Resolve-WaymarkPath([string]$Path) {
    $item = Get-Item -LiteralPath $Path -ErrorAction Stop
    if (-not $item.PSIsContainer -or $item.PSProvider.Name -ne 'FileSystem') {
        throw 'ファイルシステム上のディレクトリを指定してください。'
    }
    return $item.FullName
}

function Invoke-Waymark {
    [CmdletBinding(DefaultParameterSetName='Jump', SupportsShouldProcess)]
    param(
        [Parameter(Position=0, ParameterSetName='Jump')]
        [string]$Name,
        [Parameter(Mandatory, ParameterSetName='Add')][string]$Add,
        [Parameter(Mandatory, ParameterSetName='Remove')][string]$Remove,
        [Parameter(Mandatory, ParameterSetName='Rename')][string]$Rename,
        [Parameter(Mandatory, ParameterSetName='Edit')][string]$Edit,
        [Parameter(Mandatory, ParameterSetName='Open')][string]$Open,
        [Parameter(Mandatory, ParameterSetName='Help')][switch]$Help,
        [Parameter(Position=0, ParameterSetName='Add')]
        [Parameter(Mandatory, Position=0, ParameterSetName='Edit')]
        [string]$Path,
        [Parameter(Mandatory, Position=0, ParameterSetName='Rename')][string]$NewName
    )
    if ($Help) {
        'wm [name] | -Add name [path] | -Remove name | -Rename name newName | -Edit name path | -Open name | -Help'
        return
    }
    $items = Read-Waymarks
    $mode = $PSCmdlet.ParameterSetName
    if ($mode -eq 'Jump' -and -not $Name) {
        $items.GetEnumerator() | Sort-Object Key | ForEach-Object {
            [pscustomobject]@{ Name = $_.Key; Path = $_.Value }
        }
        return
    }
    $key = switch ($mode) {
        'Jump' { $Name }; 'Add' { $Add }; 'Remove' { $Remove }
        'Rename' { $Rename }; 'Edit' { $Edit }; 'Open' { $Open }
    }
    if ($key -notmatch '^[\p{L}\p{N}_-]+$') { throw '登録名には文字・数字・ハイフン・アンダースコアを使用できます。' }
    if ($mode -ne 'Add' -and -not $items.ContainsKey($key)) { throw "未登録: $key" }
    switch ($mode) {
        'Jump' { Set-Location -LiteralPath (Resolve-WaymarkPath $items[$key]) -ErrorAction Stop; return }
        'Open' { Invoke-Item -LiteralPath (Resolve-WaymarkPath $items[$key]) -ErrorAction Stop; return }
        'Add' {
            if (-not $Path) { $Path = (Get-Location).Path }
            $target = Resolve-WaymarkPath $Path
            if ($items.ContainsKey($key) -and -not $PSCmdlet.ShouldContinue("登録済みの $key を上書きしますか？", 'Waymark')) { return }
            $items[$key] = $target
        }
        'Remove' { $items.Remove($key) }
        'Rename' {
            if ($NewName -notmatch '^[\p{L}\p{N}_-]+$') { throw '新しい登録名が不正です。' }
            if ($items.ContainsKey($NewName) -and $NewName -ine $key) { throw "登録済み: $NewName" }
            $target = $items[$key]
            $items.Remove($key)
            $items[$NewName] = $target
        }
        'Edit' { $items[$key] = Resolve-WaymarkPath $Path }
    }
    if ($PSCmdlet.ShouldProcess($key, $mode)) { Save-Waymarks $items }
}

foreach ($param in @('Name','Remove','Rename','Edit','Open','Add')) {
    Register-ArgumentCompleter -CommandName Invoke-Waymark,wm -ParameterName $param -ScriptBlock {
        param($commandName, $parameterName, $wordToComplete, $commandAst, $fakeBoundParameters)
        try {
            (Read-Waymarks).Keys | Sort-Object | Where-Object {
                $_.StartsWith($wordToComplete, [StringComparison]::OrdinalIgnoreCase)
            } | ForEach-Object {
                [System.Management.Automation.CompletionResult]::new($_, $_, 'ParameterValue', $_)
            }
        } catch {}
    }
}
if (-not (Get-Command wm -ErrorAction SilentlyContinue)) {
    Set-Alias -Name wm -Value Invoke-Waymark
} else {
    Write-Warning 'wm は既に存在します。Invoke-Waymark を使用してください。'
}
Export-ModuleMember -Function Invoke-Waymark -Alias wm
