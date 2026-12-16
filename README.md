# Waymark 0.3.0

Windows 用のディレクトリブックマークです。Rust 製の waymark.exe が名前解決、保存、Explorer 起動を担当します。PowerShell モジュールが引数を転送し、Tab 補完と親シェルでの移動を提供します。通常の `cd` はそのまま使えます。

## 導入

Windows x64 の Windows PowerShell 5.1 または PowerShell 7.x で利用できます。

### CLI インストーラー（推奨）

Release の Setup EXE と SHA-256 を取得し、Get-FileHash で照合してから実行します。

```powershell
.\Waymark-Setup-0.3.0-windows-x64.exe
.\Waymark-Setup-0.3.0-windows-x64.exe status
```

新しい PowerShell で `wm version` を実行してください。両方の PowerShell のユーザーモジュール領域に導入します。管理者権限や Rust は不要です。更新・修復・削除は同じ Setup EXE の `update`、`repair`、`uninstall` を使用します。非対話操作には `--silent` を指定します。登録データは削除しません。Windows 設定のインストールされているアプリからも削除できます。Setup はユーザーの LocalAppData に永続配置されます。削除後も Setup 自体は残ります。WinGet 公式登録はアーカイブしています。GitHub Releases を主配布先として維持します。未署名の EXE・モジュールは端末のポリシーによって実行が制限されます。

### 配布 ZIP から導入

`Get-FileHash .\Waymark-0.3.0-windows-x64.zip -Algorithm SHA256` で信頼できる配布元のチェックサムと照合し、ZIP を展開してください。展開先で以下を実行します。Rust は不要です。スクリプトは未署名のため、組織や端末の実行ポリシーによっては実行できません。

### ソースから導入

Rust 1.89 以降の安定版と対応するリンカーを用意し、リポジトリのルートで `cargo build --release --locked` を実行してください。

### 共通の導入手順

```powershell
.\install.ps1
Import-Module Waymark -Force
wm version
wm add work
wm list
wm cd work
```

ユーザーのドキュメント配下の WindowsPowerShell\Modules または PowerShell\Modules に導入します。両方で使用する場合は各シェルでインストールしてください。プロファイルは変更しません。既存の `wm` がある場合は `Invoke-Waymark cd work` のように完全名で呼び出せます。ビルド後はインストールせずに `Import-Module .\Waymark.psd1` でも試せます。

削除するときは対象シェルで `Remove-Module Waymark`（読み込み済みの場合）、続いて `.\uninstall.ps1` を実行します。登録データは残ります。両スクリプトは `-ModuleRoot` でモジュールの親ディレクトリを指定できます。

## コマンド

| 操作 | 短縮形 | 動作 |
| --- | --- | --- |
| `wm cd <name/path>` | c | 親シェルで移動 |
| `wm open [name/path]` | o | Explorer で開く。省略時は現在地 |
| `wm add <name> [path]` | | 登録。省略時は現在地 |
| `wm list` | ls | 登録名とパスをタブ区切りで一覧表示 |
| `wm show <name>` | | 保存されたパスを表示 |
| `wm remove <name>` | rm | 登録のみ削除 |
| `wm rename <old> <new>` | mv | 改名。別の登録との衝突時は中止 |
| `wm edit <name> <path>` | | 登録先を変更 |
| `wm export <file>` | | 新規ファイルへ出力。既存ファイルは保護 |
| `wm import <file>` | | JSON を現在の登録に統合 |
| `wm help` | `wm -h`, `wm --help` | 使い方を表示 |
| `wm version` | `wm -v`, `wm --version` | バージョンを表示 |

ヘルプとバージョン表示はどの形式でも終了コード 0 を返します。add、remove、rename、edit は保存後に結果を1行で表示します。PowerShell の `wm cd` と `wm open` は成功時に何も表示しません。

未登録名を指定すると、入力と登録名がともに3文字以上で、1文字の追加・削除・置換または隣り合う2文字の入れ替えで一致する候補を最大3件表示します。たとえば `wm cd wrok` に対して `work` が候補に出ても移動しません。名前を確認し、`wm cd work` と入力し直してください。

登録名には文字、数字、ハイフン、アンダースコアを使用できます。大文字小文字は区別しません。`cd` と `open` の単独の名前は必ず登録名として検索します。同名の子フォルダーには `.\` を付けます。履歴からの推測は行いません。

```powershell
wm add 資料 'D:\共有 資料\[開発]'
wm cd 資料
wm cd .\資料
wm open '\\server\share\会議 資料'
wm export .\backup.json
```

実ネットワーク上の UNC パスは未検証です。インポート時にも共有先へのアクセスが発生するため、信頼できる JSON のみ使用してください。

登録、編集、インポート、移動、Explorer 起動の際にディレクトリの存在を確認します。移動先が消えた場合も show、edit、remove で管理できます。exe 単体の cd は移動先を標準出力へ返します。

## 保存と移行

旧版と同じ `%APPDATA%\Waymark\bookmarks.json` を読み込みます。UTF-8 の JSON オブジェクトで、キーが登録名、値が絶対パスです。旧版の `wm dev` は `wm cd dev`、`wm -Add dev` は `wm add dev` に変わりました。旧版との同時書き込みは避けてください。

add と import で同名の登録を置き換える場合は y または yes で確認します。拒否や入力エラーがあれば操作全体を取り消します。確認中も bookmarks.lock の排他ロックを保持します。保存は同じディレクトリの一時ファイルに書き込み、同期後に置換します。

JSON の構文エラー、キーの重複、不正な名前や相対パスなどを検出すると処理を中止します。破損ファイルを別名で退避し、正常なバックアップを `wm import .\backup.json` で復元してください。

## 開発

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
powershell.exe -NoProfile -File .\tests\integration.ps1
pwsh.exe -NoProfile -File .\tests\integration.ps1
```

リポジトリで `.\package.ps1` を実行すると、Windows x64 用 ZIP と SHA-256 ファイルを target 配下に生成します。

[変更履歴](CHANGELOG.md) · [ライセンス](LICENSE)

CLI インストーラーのビルドと制約は [docs/installer.md](docs/installer.md)、リリース手順と Artifact Attestations は [docs/release.md](docs/release.md) を参照してください。WinGet の旧実装は [archive/winget/README.md](archive/winget/README.md) に保管しています。
