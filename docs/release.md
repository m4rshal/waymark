# Release

Waymark は GitHub Releases を主配布先とします。Windows x64 の Setup EXE と ZIP を GitHub Actions でビルドし、SHA-256 を検証したうえで GitHub Artifact Attestations を付与します。

## リリース手順

1. `Cargo.toml`、`Waymark.psd1` のバージョンを一致させ、`CHANGELOG.md` を更新する。
2. 変更を `main` にマージする。
3. ローカルで通常のテストを実施する。
4. main の対象コミットにバージョンタグを作成して push する。

```powershell
git switch main
git pull --ff-only origin main
git tag vX.Y.Z
git push origin vX.Y.Z
```

タグの push により `.github/workflows/release.yml` が起動します。タグと `Waymark.psd1` のバージョンが一致しない場合は失敗します。

ワークフローは次を実行します。

- Rust fmt / Clippy / test
- Windows PowerShell 5.1 と PowerShell 7 の統合テスト
- Setup EXE と ZIP の生成
- SHA-256 sidecar の再照合
- Setup EXE と ZIP の Artifact Attestation 生成
- GitHub Release の作成、または既存 Release へのアセット登録

リリースアセットは以下の4ファイルです。

- `Waymark-Setup-X.Y.Z-windows-x64.exe`
- `Waymark-Setup-X.Y.Z-windows-x64.exe.sha256`
- `Waymark-X.Y.Z-windows-x64.zip`
- `Waymark-X.Y.Z-windows-x64.zip.sha256`

既に同じタグの Release が存在する場合、アセットは `--clobber` で置き換えられます。既存の正式リリースを再生成する用途には使わず、新しいバージョンタグで実行してください。

## Attestation の検証

GitHub CLI が利用できる環境で、ダウンロードした各成果物を検証します。

```powershell
gh attestation verify .\Waymark-Setup-X.Y.Z-windows-x64.exe -R m4rshal/waymark
gh attestation verify .\Waymark-X.Y.Z-windows-x64.zip -R m4rshal/waymark
```

検証では署名、成果物のダイジェスト、生成元リポジトリ・ワークフロー等を確認できます。

## 重要な制約

- Artifact Attestation は Authenticode 署名ではありません。
- Windows の SmartScreen 警告や「発行元不明」を解消するものではありません。
- Attestation は成果物の出所とビルド来歴を検証する仕組みです。バイナリが安全であること自体を保証しません。
- SHA-256 ファイルも従来どおり配布し、ダウンロード後の照合手段として維持します。
- v0.3.0 以前の既存リリースには遡及して Attestation は付与されません。次回以降のタグ付きリリースが対象です。
