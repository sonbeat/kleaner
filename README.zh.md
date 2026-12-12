<p align="center">
  <a href="README.md">Tiếng Việt</a> · <a href="README.en.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt.md">Português</a> · <b>中文</b> · <a href="README.ja.md">日本語</a>
</p>

<p align="center">
  <img src="rust/ui/logo.png" width="112" alt="Kleaner">
</p>

<h1 align="center">Kleaner</h1>

<p align="center">
  <b>面向开发者、Vibe Coding 用户和普通用户的磁盘空间清理软件。</b><br>
  开源，免费使用。
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><img src="https://img.shields.io/github/v/release/sonbeat/kleaner?label=%E6%9C%80%E6%96%B0%E7%89%88%E6%9C%AC&color=7c6dff" alt="最新版本"></a>
  <a href="https://github.com/sonbeat/kleaner/releases"><img src="https://img.shields.io/github/downloads/sonbeat/kleaner/total?label=%E4%B8%8B%E8%BD%BD%E9%87%8F&color=34d399" alt="下载量"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20macOS-2b2b2b" alt="Windows | macOS">
</p>

<p align="center">
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ 下载 Windows 版</b></a>
  &nbsp;&nbsp;·&nbsp;&nbsp;
  <a href="https://github.com/sonbeat/kleaner/releases/latest"><b>⬇ 下载 macOS 版</b></a>
</p>

<p align="center">
  <img src="docs/images/quick.png" width="880" alt="Kleaner">
</p>

## 磁盘满了，装不下新项目？

每个项目都会带一个几百 MB 的 `node_modules` 文件夹。再加上 npm、pip 的缓存、下载过的 AI 模型、Docker、手机模拟器……磁盘悄悄就满了，也没人提醒你。

Kleaner 会找出并列出这些东西。垃圾清掉，你还在用的留下。

## 能清理什么

- **旧项目：** 你不再打开的项目里的 `node_modules` 和构建目录
- **开发缓存：** npm、pip、uv、Gradle、Cargo……删除后需要时会重新下载
- **AI 模型：** HuggingFace、Ollama 中几十 GB 而你已不再使用的模型文件
- **Docker、Xcode、Simulator**
- **系统垃圾：** 临时文件、回收站、旧安装包、浏览器缓存（历史记录和密码会保留）
- **不常用的应用**和 **下载文件夹里的重复文件**

它还能看出一个磁盘上哪些文件夹占用最多，并检查磁盘健康状况。

## 功能

- **快速清理：** 预先扫描常见的垃圾类别。默认移入回收站，也可以打开 **永久删除**。在详情里可以搜索单个文件，并 **排除** 想保留的文件。
- **深度清理：** 分析整个磁盘，建议可以删除的内容，并按组显示（构建产物、缓存、AI 模型、Docker、视频……）。
- **文件夹树：** 从最大的文件夹往下浏览，自己选择要删的内容。
- **大文件：** 列出 100 MB 以上的个人文件，从大到小，自己选择要删的文件。不含系统和应用文件。
- **应用：** 所有应用，按大小排序。长时间没用的排在最前面，其余在下面。压缩解压工具（Keka、The Unarchiver、WinRAR 等）不列出。
- **磁盘健康：** 每个磁盘的状态和剩余空间。
- **设置：** 浅色、深色或跟随系统；界面缩放 80–110%；6 种语言（Tiếng Việt, English, Deutsch, Français, Español, Português）；检查更新。

| 全盘垃圾 | 大文件 |
|---|---|
| <img src="docs/images/deep.png" alt="深度清理"> | <img src="docs/images/big.png" alt="大文件"> |
| **文件夹树** | **磁盘健康** |
| <img src="docs/images/tree.png" alt="文件夹树"> | <img src="docs/images/health.png" alt="磁盘健康"> |

## 安全吗？

- 只会预先勾选垃圾，以及可以重新下载或重新构建的内容。视频、下载的文件等只会显示出来，由你决定。
- 从不动系统文件。在 Mac 上，iCloud、Dropbox 和 Google Drive 文件夹也受保护。
- 删除前总会显示列表并再次确认。正在使用的文件会被跳过。
- 不需要网络和账号，你的数据不会发送到任何地方。

## 安装

最新版本：**v3.0.4**

| 下载 | 平台 | 大小 |
|---|---|---|
| [Kleaner-3.0.4-Setup.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows，带安装程序 | 13 MB |
| [Kleaner-Portable-3.0.4.exe](https://github.com/sonbeat/kleaner/releases/latest) | Windows，免安装，直接运行 | 34 MB |
| [Kleaner-3.0.4-macOS.dmg](https://github.com/sonbeat/kleaner/releases/latest) | macOS，Intel 和 Apple Silicon | 26 MB |

**系统要求**

- Windows 10、11
- macOS 11 或更新版本，Intel 和 Apple Silicon

Windows 提示 **"Windows 已保护你的电脑"**？点击 **更多信息 → 仍要运行**。安装包还没有付费的代码签名证书，所以 Windows 会警告。它不是病毒。

应用会在有新版本时提醒你。

## 有多轻量

在 Windows 11 上测得，使用 release 版本，并且对 C: 盘做过一次深度分析（深度清理）之后：

- **内存：** 约 70 MB，不会随扫描的文件数量增长。
- **文件大小：** `kleaner.exe` 约 34 MB，安装包压缩后为 13 MB。

只在一台机器上测过一次。尚未在超大磁盘或 Mac 上测试。

## 技术栈

Kleaner 3.0.4 完全使用 Rust 编写。不使用 Electron，也不内置浏览器。

- **[Rust](https://www.rust-lang.org)：** 主要语言，因此内存和 CPU 占用都很低，后台也没有垃圾回收器在运行。
- **[Slint 1.19](https://slint.dev)：** 界面。使用 Skia 在 CPU 上绘制（软件渲染），不需要 GPU，也不需要浏览器。
- **[rayon](https://crates.io/crates/rayon)：** 利用多核并行扫描文件夹。
- **[sha2](https://crates.io/crates/sha2)：** 通过对内容哈希来查找重复文件。
- **[trash](https://crates.io/crates/trash)：** 把文件移入操作系统的回收站。
- **windows-sys：** 读取 NTFS 的 MFT 表以快速扫描磁盘（需要管理员权限），并读取磁盘信息。
- **objc2（macOS）：** 调用 Cocoa 实现透明标题栏，呈现 Mac 风格。

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

## 免费

对所有人免费，包括公司。如果它对你有帮助，欢迎通过应用里的 **Donate** 按钮支持。

如需更名、二次开发后再发布，或者销售：请联系 **sonbeat@kick.vn**。详见[许可证](LICENSE.en.txt)（以越南语的 [LICENSE](LICENSE) 为准）。

---

<sub>想自己构建或贡献清理规则：参见 [rust/README.md](rust/README.md)。</sub>
