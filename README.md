<div align="center">

<img src="src-tauri/icons/128x128.png" width="88" alt="LightPaste icon" />

# LightPaste

### 复制过的，都值得被找回。

一个 Spotlight 风格的桌面剪贴板历史工具。  
**轻盈搜索 · 文本与图片 · 本地加密 · 收藏与标签**

![macOS](https://img.shields.io/badge/macOS-Apple_Silicon_%26_Intel-111827?style=flat-square&logo=apple)
![Windows](https://img.shields.io/badge/Windows-x64-2563eb?style=flat-square)
![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?style=flat-square&logo=tauri)
![Rust](https://img.shields.io/badge/Rust-1.88%2B-ce422b?style=flat-square&logo=rust)
![Local First](https://img.shields.io/badge/Privacy-Local_First-35876b?style=flat-square)

[快速开始](#-快速开始) · [功能](#-少一点界面多一点效率) · [安全说明](#-加密但不夸大安全) · [开发](#-本地开发)

</div>

---

## ✨ 少一点界面，多一点效率

按下 **⌥ Option + 空格**，找回刚才复制的内容。

```text
╭─────────────────────────────────────────────────────╮
│  ⌕  搜索内容或 #标签                              ··· │
├─────────────────────────────────────────────────────┤
│  T  接口文档                                        │
│     常用请求说明                  #工作  #开发       │
│  ▧  设计截图                             ◉  ◇  ···  │
│     图片 · 1920 × 1080                             │
│  T  随手记下的灵感                                  │
╰─────────────────────────────────────────────────────╯
```

*上图为交互示意，不是实际截图。*

| 能力 | 体验 |
| :--- | :--- |
| **剪贴板历史** | 后台记录文本、图片；内容去重，再次复制更新最近时间 |
| **即时检索** | 搜索内容、标题与标签；`#工作` 或 `项目 #工作` 组合查询 |
| **标签整理** | 条目旁直接打标签；列表显示标签，点击即可筛选 |
| **永久收藏** | 收藏不受保留天数或普通历史条数上限影响 |
| **图片确认** | 列表缩略图；点击打开独立大预览窗口，支持缩放与调整窗口大小 |
| **本地加密** | 文本、PNG 图片、标签与设置使用 AES-256-GCM 保存 |
| **键盘优先** | 呼出即搜索，↑↓ 选择，Enter 激活，Esc 退出；快捷键直接按键录制 |
| **原生浮窗** | macOS HUD 毛玻璃；Windows 尝试 Mica / acrylic，不支持时实色回退 |

不需要账号。不上传剪贴板。不加入遥测。

## 🚀 快速开始

目前提供源码构建。仓库中的 CI 可生成平台构建产物；正式下载发布尚未配置。

1. 启动 LightPaste，应用驻留托盘。
2. 正常复制文本或图片。
3. 按快捷键呼出并搜索。
4. Enter 或双击复制，返回目标应用粘贴。

| 操作 | 快捷键 / 入口 |
| :--- | :--- |
| macOS 呼出 / 隐藏 | **Option + 空格** |
| Windows 呼出 / 隐藏 | **Ctrl + Shift + V** |
| 选择结果 | ↑ / ↓ |
| 激活选中条目 | Enter |
| 关闭菜单、预览或面板 | Esc |
| 图片大图预览 | 点击缩略图或眼睛按钮 |
| 条目打标签 | 条目右侧标签按钮 |
| 分类、收藏筛选、暂停、设置 | 右上角 **···** 或条目右键 |
| 更改快捷键 | 设置中点击快捷键框，再按组合键 |

标签含空格时使用 `#"标签 名"`。收藏仅会在手动删除或确认清空全部历史时移除。取消收藏后，重新适用普通历史清理规则。

> macOS 自动粘贴是可选功能，需要辅助功能权限；目标窗口不可确认时降级为复制。成功自动粘贴路径仍需进一步实机验收。Windows 当前默认提供复制后手动粘贴。

## 🔐 加密，但不夸大安全

LightPaste 每次安装生成随机 **256 位密钥**，独立保存在本地 `vault.key`，历史保存在 `history.db`。每次加密使用随机 nonce 和认证加密。

**数据库和密钥一起泄露，历史仍可被解密。** 当前方案不使用系统钥匙串，也不要求解锁密码；文件权限不能防御当前账户权限下的恶意程序。运行时显示与检索需要在内存中解密。

- macOS：私有目录 `0700`、密钥文件 `0600`。
- Windows：受保护的允许名单 DACL，限定当前用户与 SYSTEM。
- 密钥损坏或丢失时明确报错，不自动覆盖密钥或清空历史。
- 备份时必须同时保管数据库与密钥；丢失密钥无法恢复内容。
- 清空是逻辑删除，不保证 SSD、系统快照或备份中的物理安全擦除。
- 剪贴板可能含密码或令牌；首版没有应用排除规则，请按需暂停记录。

数据位置：macOS `~/Library/Application Support/app.lightpaste.desktop/`；Windows 当前用户 AppData 下 `app.lightpaste.desktop`。

## 🛠 本地开发

**要求：** Node.js 24+、Rust 1.88+。macOS 安装 Command Line Tools；Windows 安装 Visual Studio C++ Build Tools 与 WebView2。

```bash
git clone https://github.com/hTangle/LightPaste.git
cd LightPaste
npm ci
npm run tauri dev
```

```bash
# 前端测试与构建
npm test -- --run
npm run build

# Rust 核心与桌面检查
cargo test --manifest-path src-tauri/Cargo.toml --features desktop
cargo clippy --manifest-path src-tauri/Cargo.toml --features desktop --all-targets -- -D warnings

# 原生打包
npm run tauri build
```

macOS：`npm run tauri build -- --bundles app,dmg`。  
Windows：`npm run tauri build -- --bundles nsis`。  
产物位于 `src-tauri/target/release/bundle/`，不提交到源码仓库。

浏览器 `npm run dev` 不能监听系统剪贴板。测试专用页面 `/src/test/preview.html` 使用明确的虚构夹具，不进入生产入口。

### 验证与已知边界

- macOS Apple Silicon / Intel、Windows x64 均有构建验证；交叉编译不等于 Windows 或最低系统版本实机验收。
- macOS 真实后台采集、文本/图片回写、暂停、标签/收藏、WebView IPC、独立大预览窗口已做隔离 smoke 测试。
- 默认普通历史保留 **30 天 / 最多 5000 条**，收藏不自动清理。
- 文本上限 **1 MiB**，图片上限 **20 MiB / 40MP**；系统图片解码可能先分配内存，读取阶段不保证严格内存上限。
- 当前不包含云同步、OCR、富文本、文件历史、开机启动或自动更新。
- 构建未使用正式发布证书签名 / 公证，Gatekeeper 或 SmartScreen 可能提示。

更多测试说明见 [docs/testing.md](docs/testing.md)。

---

<div align="center">

**Built with Tauri · React · Rust**

参考 [PasteNow](https://pastenow.app/) 与 [GoPaste](https://github.com/GoPaste/GoPaste) 的产品理念，代码独立实现，未复制其品牌素材。

[反馈问题](https://github.com/hTangle/LightPaste/issues) · [查看源码](https://github.com/hTangle/LightPaste)

</div>
