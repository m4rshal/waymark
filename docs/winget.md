# WinGet 配布

パッケージ ID は m4rshal.Waymark（申請予定）です。ユーザー単位の EXE インストーラーとして扱います。公式登録はまだ行っていません。

## マニフェスト生成

正式配布する EXE を確定してから以下を実行します。

```powershell
.\winget\generate.ps1 -Installer .\target\Waymark-Setup-0.3.0-windows-x64.exe -Validate
```

生成先は target\winget\m\m4rshal\Waymark\0.3.0 です。URL は正式 Release のファイルを指すため、公開前には実際の WinGet インストールはできません。公開済み EXE と SHA-256 の一致を確認し、隔離した Windows 環境で install、list、uninstall を検証します。upgrade は次のバージョンで検証します。

公式提出時は wingetcreate 等でマルチファイル形式に変換し、最新の提出要件に従って検証します。ローカルマニフェストの利用を有効にする必要がある場合は、検証環境でのみ設定してください。

アンインストール情報は HKCU の m4rshal.Waymark キーで管理します。登録済みコマンドは LocalAppData の Setup を指し、元のダウンロードファイルは不要です。ブックマークと永続 Setup はアンインストール後も残ります。

開発版と正式版が同じバージョンでも、異なる Setup は別名で保存されます。正式版導入後は登録済みの QuietUninstallString を使用してください。
