<p align="center">
  <a href="README.md">Tiếng Việt</a> · <a href="README.en.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt.md">Português</a> · <a href="README.zh.md">中文</a> · <b>日本語</b>
</p>

<p align="center">
  <img src="rust/ui/logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>開発者、バイブコーダー、一般ユーザーのためのディスク空き容量を増やすソフトウェア。</b><br>
  オープンソース、無料で利用できます。
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=%E6%9C%80%E6%96%B0%E3%83%90%E3%83%BC%E3%82%B8%E3%83%A7%E3%83%B3&color=7c6dff" alt="最新バージョン"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=%E3%83%80%E3%82%A6%E3%83%B3%E3%83%AD%E3%83%BC%E3%83%89%E6%95%B0&color=34d399" alt="ダウンロード数"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ Windows 版をダウンロード</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ macOS 版をダウンロード</b></a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## ディスクがいっぱいで新しいプロジェクトを入れられない？

プロジェクトごとに数百 MB の `node_modules` フォルダが増えていきます。さらに npm や pip のキャッシュ、ダウンロードした AI モデル、Docker、スマホのエミュレーターなどが加わり、ディスクは静かにいっぱいになっていきますが、誰も教えてくれません。

Kleaner はそれらをすべて見つけて一覧にします。ゴミは消し、今も使うものは残します。

## 掃除できるもの

- **古いプロジェクト：** もう触っていないプロジェクトの `node_modules` やビルドフォルダー
- **開発用キャッシュ：** npm、pip、uv、Gradle、Cargo など。消しても、必要になれば再ダウンロードされます
- **AI モデル：** HuggingFace、Ollama の、もう使っていない数十 GB のモデルファイル
- **Docker、Xcode、Simulator**
- **システムのゴミ：** 一時ファイル、ごみ箱、古いインストーラー、ブラウザーのキャッシュ（履歴とパスワードは残ります）
- **使っていないアプリ**と**ダウンロードフォルダー内の重複ファイル**

また、ディスク上でどのフォルダーが最も容量を使っているかを表示し、ディスクの健康状態も確認できます。

## 機能

- **クイッククリーン：** よくあるゴミのグループを先に検索します。既定ではごみ箱へ移動し、**完全に削除** をオンにすることもできます。詳細ではファイルを検索し、残したいものを **除外** できます。
- **詳細クリーン：** ディスク全体を分析し、削除できるものを提案します。ビルド、キャッシュ、AI モデル、Docker、動画などのグループ別に表示します。
- **フォルダーツリー：** 大きいフォルダーから順に見ていき、削除したいものを選べます。
- **大きなファイル：** 100 MB 以上の個人ファイルを大きい順に表示し、削除するものを自分で選べます。システムやアプリのファイルは含みません。
- **アプリ：** すべてのアプリをサイズ順に表示します。長く使っていないアプリは上に、それ以外は下に並びます。解凍ソフト（Keka、The Unarchiver、WinRAR など）は一覧に含まれません。
- **ディスクの健康状態：** 各ディスクの状態と空き容量。
- **設定：** ライト、ダーク、またはシステムに合わせる。画面の拡大率 80〜110%。言語は 6 種類（Tiếng Việt, English, Deutsch, Français, Español, Português）。アップデートの確認。

| ディスク全体のゴミ | 大きなファイル |
|---|---|
| <img src="docs/images/deep.png" alt="詳細クリーンアップ"> | <img src="docs/images/big.png" alt="大きなファイル"> |
| **フォルダツリー** | **ディスクの健康状態** |
| <img src="docs/images/tree.png" alt="フォルダツリー"> | <img src="docs/images/health.png" alt="ディスクの健康状態"> |

## 安全ですか？

- 事前に選ばれるのはゴミと、再ダウンロードやビルドし直せるものだけです。動画やダウンロードしたファイルなどは、表示されるだけで、削除するかどうかは自分で決めます。
- システムファイルには一切触れません。Mac では iCloud、Dropbox、Google Drive のフォルダーも保護されます。
- 削除の前には必ず一覧を表示し、もう一度確認します。使用中のファイルはスキップされます。
- ネットワークもアカウントも不要で、あなたのデータはどこにも送信されません。

## インストール

最新バージョン：**v3.0.4**

| ダウンロード | プラットフォーム | サイズ |
|---|---|---|
| [Kleaner-3.0.4-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows、インストーラー付き | 13 MB |
| [Kleaner-Portable-3.0.4.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows、インストール不要、そのまま起動 | 34 MB |
| [Kleaner-3.0.4-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest) | macOS、Intel と Apple Silicon | 26 MB |

**動作環境**

- Windows 10、11
- macOS 11 以降、Intel と Apple Silicon

Windows に **「Windows によって PC が保護されました」** と表示されますか？ **詳細情報 → 実行** をクリックしてください。インストーラーにはまだ有料のコード署名証明書がないため、Windows が警告します。ウイルスではありません。

新しいバージョンが出ると、アプリが知らせます。

## どれくらい軽いか

Windows 11 で、リリースビルドを使い、C: ドライブの詳細分析（詳細クリーン）を行った後に測定しました。

- **メモリ：** 約 70 MB。スキャンしたファイル数が増えても大きくはなりません。
- **ファイルサイズ：** `kleaner.exe` は約 34 MB。インストーラーは圧縮すると 13 MB です。

1 台のマシンで 1 回測定したものです。非常に大きなディスクや Mac では、まだ測定していません。

## 使用技術

Kleaner 3.0.4 は完全に Rust で書かれています。Electron は使わず、ブラウザーも内蔵していません。

- **[Rust](https://www.rust-lang.org)：** 主言語です。そのため、メモリと CPU の使用量が少なく、バックグラウンドでガベージコレクターも動きません。
- **[Slint 1.19](https://slint.dev)：** 画面です。Skia で CPU 上に描画します（ソフトウェアレンダラー）。GPU もブラウザーも不要です。
- **[rayon](https://crates.io/crates/rayon)：** 複数のコアでフォルダーを並列にスキャンします。
- **[sha2](https://crates.io/crates/sha2)：** 内容のハッシュで重複ファイルを見つけます。
- **[trash](https://crates.io/crates/trash)：** 項目を OS のごみ箱へ移動します。
- **windows-sys：** 高速なディスクスキャンのために NTFS の MFT テーブルを読み（管理者権限が必要）、ディスク情報も読み取ります。
- **objc2（macOS）：** 透明なタイトルバーのために Cocoa を呼び出し、Mac らしい見た目にします。

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

## 無料

企業を含め、すべての人に無料で提供しています。役に立ったら、アプリ内の **Donate** ボタンから支援してください。

名称変更、改変後の再配布や販売については **sonbeat@kick.vn** までご連絡ください。詳細は[ライセンス](LICENSE.en.txt)を参照してください（ベトナム語の [LICENSE](LICENSE) が優先されます）。

---

<sub>自分でビルドしたり、掃除ルールに貢献したい場合は [rust/README.md](rust/README.md) を参照してください。</sub>
