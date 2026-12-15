# Waymark

PowerShell 向けの軽量なディレクトリブックマークツールです。よく使うフォルダに名前を付け、短いコマンドで移動できます。通常の cd は変更しません。

## 動作環境

Windows PowerShell 5.1 / PowerShell 7.x（Windows）。外部依存なし。

## 導入（開発版）

リポジトリを任意の固定ディレクトリへ clone し、PowerShell で次を実行します。

```powershell
Import-Module ./Waymark.psd1
```

永続的に利用するには、$PROFILE に Waymark.psd1 の絶対パスを指定した Import-Module を追記してください。既存の wm コマンドがある場合は、完全名 Invoke-Waymark を利用できます。

## 使用方法

| コマンド | 動作 |
| --- | --- |
| `wm dev` | 登録先へ移動 |
| `wm` | 一覧表示 |
| `wm -Add dev` | 現在地を登録 |
| `wm -Add dev 'D:\Development'` | 指定先を登録 |
| `wm -Remove dev` | 登録解除 |
| `wm -Rename dev src` | 名前変更 |
| `wm -Edit src 'D:\Projects'` | 登録先変更 |
| `wm -Open src` | Explorer で開く |
| `wm -Help` | ヘルプ |

登録データは %APPDATA%\Waymark\bookmarks.json に保存します。名前は大文字小文字を区別しません。パスは実在するファイルシステム上のディレクトリに限定します。

## 開発状況

初期実装（0.1.0）。Windows PowerShell 5.1 / 7.x での実機検証は未完了です。

## 開発方針

[AGENTS.md](AGENTS.md) を参照してください。

## ライセンス

[LICENSE](LICENSE) を参照してください。
