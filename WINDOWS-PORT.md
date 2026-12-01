# Windows port of Arto (unofficial) / Arto の Windows 移植(非公式)

## English

This branch is an **unofficial Windows port** of [Arto](https://github.com/arto-app/Arto), made from upstream v0.25.8 (2026-06), before upstream gained official Windows builds (v0.31.0, 2026-07).
**Most users should use upstream's official Windows release instead:** https://github.com/arto-app/Arto/releases

### Changes (one commit each)

1. Build with `dx bundle --release --windows --package-types nsis` (`desktop/justfile`). A plain `cargo build` leaves `asset!()` placeholders unresolved, so the JS/CSS never load.
2. `renderer/src/crypto-polyfill.ts`: WebView2 lacks `crypto.randomUUID` in non-secure contexts, which broke Mermaid.
3. On Windows, closing the last window quits the app (the macOS-style "hide" has no Dock to restore from).
4. PlantUML rendering through a PlantUML server (`plantumlServer` setting, default `http://localhost:8080`).
5. User `custom.css` with live reload, a Preferences > Theme entry and a template.

Changes 4 and 5 were proposed upstream: custom.css in https://github.com/arto-app/Arto/issues/437 and PlantUML in https://github.com/arto-app/Arto/issues/438.

### Build on Windows

Requirements: Rust (MSVC toolchain), Visual Studio C++ Build Tools, Windows SDK, Node 22 with corepack, and the Dioxus CLI:

```powershell
cargo install dioxus-cli@0.7.5 --locked

cd renderer
corepack pnpm install
corepack pnpm run build

cd ..\desktop
dx bundle --release --windows --package-types nsis
```

- PlantUML server: `docker run -d -p 8080:8080 plantuml/plantuml-server:jetty`
- `custom.css` location: `%APPDATA%\arto\custom.css` (next to `config.json`)

### License

MIT, same as upstream. Credit goes to the upstream author and contributors of Arto; the upstream `LICENSE` is kept unchanged.

---

## 日本語

このブランチは、[Arto](https://github.com/arto-app/Arto) v0.25.8(2026-06)をもとにした**非公式の Windows 移植**です。upstream に公式 Windows ビルドが入る(v0.31.0、2026-07)前に作成しました。
**ほとんどの方は upstream の公式 Windows リリースを使うことをおすすめします:** https://github.com/arto-app/Arto/releases

### 変更点(1 変更 = 1 コミット)

1. `dx bundle --release --windows --package-types nsis` でビルド(`desktop/justfile`)。素の `cargo build` では `asset!()` のプレースホルダーが解決されず、JS/CSS が読み込まれないため。
2. `renderer/src/crypto-polyfill.ts`:WebView2 では非セキュアコンテキストで `crypto.randomUUID` が無く、Mermaid が動かなかったため。
3. Windows では最後のウィンドウを閉じるとアプリを終了(macOS 式の「隠す」は復帰用の Dock が無いため)。
4. PlantUML サーバー経由の PlantUML 描画(`plantumlServer` 設定、既定 `http://localhost:8080`)。
5. ユーザーの `custom.css`(ライブリロード、設定 > テーマ からの導線、テンプレート付き)。

custom.css と PlantUML は upstream に提案済みです:custom.css は https://github.com/arto-app/Arto/issues/437 、PlantUML は https://github.com/arto-app/Arto/issues/438 。

### Windows でのビルド

必要なもの:Rust(MSVC ツールチェーン)、Visual Studio C++ Build Tools、Windows SDK、Node 22 と corepack、Dioxus CLI。

```powershell
cargo install dioxus-cli@0.7.5 --locked

cd renderer
corepack pnpm install
corepack pnpm run build

cd ..\desktop
dx bundle --release --windows --package-types nsis
```

- PlantUML サーバー:`docker run -d -p 8080:8080 plantuml/plantuml-server:jetty`
- `custom.css` の場所:`%APPDATA%\arto\custom.css`(`config.json` と同じ場所)

### ライセンス

upstream と同じ MIT。Arto の作者とコントリビューターに敬意を表します。upstream の `LICENSE` はそのまま残しています。
