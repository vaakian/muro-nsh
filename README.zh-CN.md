<div align="center">

# Muro (NSH)

**为照片和视频打造的原生媒体墙。**
像在工作室的墙上贴照片一样，随处摆放、层层叠放、旋转缩放，再一键整理。

[下载 macOS 版](https://github.com/vaakian/muro-nsh/releases/latest) · [更新日志](CHANGELOG.md) · [English](README.md)

![Muro：一面照片墙和素材库抽屉](docs/wall.png)

</div>

Muro (NSH) 是用 Rust 在 [Native Shell](https://github.com/longbridge/nsh) 上重写的 [Muro](https://github.com/vaakian/muro)：界面全部是 AppKit 视图，用系统的液态玻璃、菜单和窗口，没有 Web 视图。

## 功能

**自由画布**
- 照片、视频和 GIF 可以放在无限大的墙上任意位置：从素材库抽屉拖进来、双击，或者从访达直接拖入文件。
- 拖动、从角上缩放、用旋钮旋转（按住 Shift 以 15° 吸附）、翻转。
- 调整层级：移到最前、移到最后，或者一次一层。
- 相框：无、圆角、拍立得、圆形，或带深阴影的悬浮。
- 名称：不显示、悬停时显示或始终显示，压在图片上或写在拍立得的白边里。
- 锁定位置、复制一份、拷贝粘贴，也能跨墙粘贴。
- 单击、Shift/⌘ 单击或框选。拖动时对齐参考线会吸附到其他项目的边和中线。
- 每一步都能撤销和重做。整理和撤销之后项目会滑到新位置，拖动之后不会。
- 双指、按住空格拖动或鼠标中键平移；捏合或 ⌘ 滚动缩放。

**一键整理**

![整理弹窗](docs/arrange.png)

- **布局**：网格、瀑布流、行、直线、列、圆形、扇形、堆叠、散落。
- **整理**：分开重叠的项目、摆正、倾斜、统一宽度或高度、缩小或放大。
- 选中的项目可以**对齐和均匀分布**。
- **排序**：按放置顺序、名称、日期、类型、大小、**颜色**，或随机。

有选中项目时只整理选中的，否则整理整面墙。

**素材库与浏览**

![查看器和信息面板](docs/viewer.png)

- 添加文件夹：Muro 在后台扫描、建立索引，并把缩略图缓存在磁盘上。支持 JPEG、PNG、WebP、HEIC、GIF、MP4、MOV 等格式。
- 素材库抽屉可以浏览全部媒体、照片、视频、收藏或单个文件夹，能搜索和排序。已经在墙上的会打 ✓。
- 视频和 GIF 在墙上直接播放。悬停可以播放或暂停，也可以按 K（或选中视频后轻按空格）。悬停在选中的视频上能听到声音。
- 全屏查看器：缩放、平移、胶片条、系统视频控件、信息面板，以及带 Ken Burns 运镜的幻灯片放映。
- **HDR 照片**（带增益图，Apple 的或 ISO 21496-1 的，或 PQ、HLG 色彩）在支持的屏幕上会以超过白色的亮度显示在查看器里，并标出 HDR。
- 想建多少面墙都行。命令面板（⌘K）能找到所有操作。

**融入系统**

![设置](docs/settings.png)

- **设置**（⌘,）是一个独立窗口，和其他 Mac 应用一样：语言、外观、名称、新项目的相框、吸附、点阵、墙上的视频、幻灯片时长、素材库文件夹和缩略图缓存。
- **English 和简体中文**：默认跟随系统语言，切换即时生效。
- **浅色、深色或跟随系统**。
- **液态玻璃**：侧边栏、素材库抽屉、墙上的工具条、弹窗、命令面板和查看器的控件。
- **侧边栏可以收起**成一条窄栏，只显示墙的封面和素材库图标（⌘\\）。

![简体中文界面](docs/zh.png)

## 安装

从 [Releases](https://github.com/vaakian/muro-nsh/releases/latest) 下载最新的 `.dmg`，打开后把 **Muro** 拖进“应用程序”。Apple 芯片和 Intel 芯片的 Mac 都能运行。

应用使用临时签名且未经公证，第一次打开时 macOS 可能会拒绝。右键点击 Muro → **打开**，或者运行：

```sh
xattr -dr com.apple.quarantine /Applications/Muro.app
```

Muro 不依赖额外工具。如果装了 [FFmpeg](https://ffmpeg.org)（`brew install ffmpeg`），会用它生成视频封面、读取视频尺寸。

## 快捷键

| 操作 | 按键 |
| --- | --- |
| 命令面板 | ⌘K |
| 设置 | ⌘, |
| 新建墙 · 添加文件夹 · 重新扫描 | ⌘N · ⌘O · ⌘R |
| 素材库抽屉 · 收起侧边栏 | ⇧⌘L · ⌘\ |
| 撤销 · 重做 | ⌘Z · ⇧⌘Z |
| 全选 · 取消选择 | ⌘A · Esc |
| 复制一份 · 拷贝 · 剪切 · 粘贴 | ⌘D · ⌘C · ⌘X · ⌘V |
| 从墙上移除 | ⌫ |
| 上移一层 · 下移一层 | ] · [ |
| 移到最前 · 移到最后 | ⌘] · ⌘[ |
| 旋转 15° · 翻转 | R / ⇧R · H |
| 相框（无 … 悬浮） | ⌥1 – ⌥5 |
| 锁定 / 解锁 | ⌘L |
| 名称：不显示 / 悬停 / 始终 | ⌥⌘N |
| 微移 | 方向键（Shift：×10） |
| 放大 · 缩小 · 100% | = · − · ⌘0 |
| 显示全部 · 显示选中 | ⇧1 · ⇧2 |
| 平移 | 按住空格拖动、双指 |
| 拖动时不吸附 | 拖动时按住 ⌘ |
| 在查看器中打开 · 放映 | Return · P |
| 播放 / 暂停视频 | K · 轻按空格（已选中） |
| 查看器：切换 · 第一项 · 最后一项 | ← → · Home · End |
| 查看器：幻灯片 · 收藏 · 信息 · 关闭 | P · F · I · Esc |
| 查看器：缩放 · 适合窗口 | = − · ⌘0、双击 |

## 从源码构建

需要 macOS 和 Rust 1.97 或更新版本。

```sh
git clone https://github.com/vaakian/muro-nsh && cd muro-nsh
cargo run -- ~/Pictures        # 运行，并把一个文件夹加入素材库
cargo test                     # 单元测试和无界面 UI 测试
scripts/bundle.sh host         # 生成 dist/Muro.app、.zip 和 .dmg
scripts/bundle.sh universal    # 同上，同时支持 Apple 芯片和 Intel
```

推送 `vX.Y.Z` 标签后，GitHub Actions 会自动构建发布。

## 代码结构

| 文件 | 作用 |
| --- | --- |
| `src/lib.rs` | 应用、窗口、菜单和快捷键 |
| `src/state.rs` | 应用状态和所有操作 |
| `src/model.rs` | 媒体、墙、摆放、设置，以及 JSON 存储 |
| `src/library.rs` | 文件夹扫描、索引、图片和视频信息读取 |
| `src/thumbs.rs` | 缩略图：磁盘缓存、`sips`、快速查看和 FFmpeg |
| `src/wall.rs` | 墙：视角、选择、拖动、吸附、缩放、旋转和工具条 |
| `src/arrange.rs` | “整理”背后的纯布局算法 |
| `src/drawer.rs` | 素材库抽屉 |
| `src/viewer.rs` | 全屏查看器和信息面板 |
| `src/hdr.rs` | HDR 照片：用 ImageIO 识别，用 `NSImageView` 显示 |
| `src/prefs.rs` | 设置窗口 |
| `src/sidebar.rs`、`src/settings.rs` | 侧边栏和收起后的窄栏 |
| `src/palette.rs` | 命令面板 |
| `src/i18n.rs`、`locales/` | English 和简体中文 |
| `src/ui/` | 控件、玻璃效果、图标和动效 |

界面、设计变量和动效的约定写在 [DESIGN.md](DESIGN.md)。
