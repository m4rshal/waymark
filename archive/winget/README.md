# WinGet 配布（アーカイブ）

> **状態：保留 / アーカイブ**
>
> Waymark の主配布経路を GitHub Releases とし、Windows パッケージ形式は MSIX を検証する方針に変更しました。
> WinGet 公式パッケージの新規登録・更新は現在行いません。
> 将来 MSIX または署名済みインストーラーの配布方式が確定した場合に再評価します。

## 過去の実装

パッケージ ID は `m4rshal.Waymark`。ユーザー単位の EXE インストーラーとしてマニフェストを生成していました。

### マニフェスト生成

```powershell
.\winget\generate.ps1 -Installer .\target\Waymark-Setup-0.3.0-windows-x64.exe -Validate
```

生成先は `target\winget\m\m4rshal\Waymark\<version>` です。

## 再開時の注意

- 公式提出時は最新の WinGet manifest schema と提出要件を確認する。
- ローカルマニフェスト機能は検証環境でのみ有効化する。
- ユーザー単位のインストール、無人実行、更新、アンインストールを標準ユーザー環境で再検証する。
- 署名要件と SmartScreen の挙動を確認する。
- 過去の EXE 用マニフェストを、そのまま MSIX 用に流用しない。
