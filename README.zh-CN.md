<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/logo-light.svg" />
  <img alt="Kerf3D" src="docs/assets/logo-light.svg" width="260" />
</picture>

<p>
  <a href="README.md">English</a> ·
  <strong>简体中文</strong> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a>
</p>

<h3>Claude 3D Builds 的本地优先开源替代品 —— 纯 Rust + 281 KB WASM。</h3>

<p>
  Anthropic 于 2026 年 12 月 21 日推出了 <strong>Claude 3D Builds</strong>，但仅限付费 <code>claude.ai</code> 订阅与云端会话。<br/>
  <strong>Kerf3D</strong> 将完整的 <strong>设计 (Design) → 仿真 (Try) → 制造 (Build)</strong> 参数化 3D CAD、可打印性体检与结构承重工作室直接带到浏览器、单文件 CLI 与编程 Agent MCP 中 —— 100% 离线运行、零厂商锁定、支持任意大模型（BYOK）。
</p>

<p>
  <a href="https://github.com/wnzai/kerf3d/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wnzai/kerf3d/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <a href="https://github.com/wnzai/kerf3d/releases"><img src="https://img.shields.io/github/v/release/wnzai/kerf3d?style=flat-square&color=E84C1E" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-17171A?style=flat-square" alt="MIT License" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Pure%20Rust%20%2B%20WASM-281%20KB%20gz-E84C1E?style=flat-square" alt="281 KB WASM" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/%E5%9C%A8%E7%BA%BF%20Web%20%E5%B7%A5%E4%BD%9C%E5%AE%A4-%E7%AB%8B%E5%8D%B3%E4%BD%93%E9%AA%8C%20%E2%86%92-197A56?style=flat-square" alt="Live Web Studio" /></a>
</p>

<p>
  <strong><a href="https://wnzai.github.io/kerf3d/">→ 打开在线 Web 工作室（免登录，纯浏览器 WASM 本地运行）</a></strong>
</p>

<br/>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/demo-dark.gif" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/demo-light.gif" />
  <img alt="Kerf3D WebGL2 CAD Studio 演示" src="docs/assets/demo-light.gif" width="920" />
</picture>

</div>

---

## 为什么选择 Kerf3D？

| 核心能力 | **Kerf3D** | **Claude 3D Builds** | **wrong-nebula/sculta** |
| :--- | :---: | :---: | :---: |
| **可视化 Design → Try → Build 工作台** | ✅ WebGL2 + WASM | ✅ 云端 Web 界面 | ❌ 仅命令行 / 脚本 |
| **100% 离线本地运行** | ✅ 浏览器 WASM & 单文件二进制 | ❌ 仅限云端 (`claude.ai`) | ✅ 本地运行 |
| **多模型 BYOK AI 助手** | ✅ OpenAI / Anthropic / Gemini / Ollama / OpenRouter | ❌ 绑定 Claude | ❌ 无内置 |
| **可打印性与冯·米塞斯承重分析** | ✅ 水密流形、悬垂区、防倾覆、应力云图 | ✅ 云端预览 | ⚠️ 基础网格检查 |
| **切片机与工业 CAD 导出** | ✅ `.3MF`、二进制 `.STL`、ISO `.STEP`、`.OBJ` | ✅ `.STL` / `.3MF` | ⚠️ 仅网格格式 |
| **单文件 CLI + Agent MCP 服务** | ✅ `kerf3d` CLI + stdio JSON-RPC MCP | ❌ 无 | ⚠️ 仅 CLI |
| **许可与成本** | **MIT · 免费开源** | 付费 `claude.ai` 计划 | 开源 |

---

## 界面一览

<table>
  <tr>
    <td width="50%">
      <img src="docs/assets/showcase-light.png" alt="Kerf3D 浅色设计模式 — 行星齿轮箱爆炸图" />
      <p align="center"><strong>01 设计（Drafting Vellum）</strong> —— 实时参数滑块、5 件套行星齿轮爆炸视图、毫米卡尺标注与多模型 AI 助手。</p>
    </td>
    <td width="50%">
      <img src="docs/assets/showcase-dark.png" alt="Kerf3D 深色仿真模式 — 冯·米塞斯应力云图" />
      <p align="center"><strong>02 仿真（Machined Graphite）</strong> —— 实时冯·米塞斯结构应力热力图、载荷矢量箭头、安全系数、悬垂与防倾覆体检。</p>
    </td>
  </tr>
</table>

<p align="center">
  <img src="docs/assets/studio-light-build.png" alt="Kerf3D 制造模式 — BOM 清单与多格式导出" width="88%" /><br/>
  <strong>03 制造</strong> —— 分零件 BOM 明细、耗材克重/时长/成本估算、铰链开合预览，以及浏览器端一键直出 <code>.3MF</code> / <code>.STL</code> / <code>.STEP</code> / <code>.OBJ</code>。
</p>

---

## 快速上手

### 1. 在线浏览器工作室（零安装）
直接访问 **[https://wnzai.github.io/kerf3d/](https://wnzai.github.io/kerf3d/)** —— 仅 `281 KB` (gzip) 的纯 Rust WASM 几何内核在本地浏览器运行，支持将任意 `.stl` / `.obj` / `.3mf` 拖入视口进行体检与格式转换。

### 2. 本地单文件 CLI 与嵌入式 Studio
从 [GitHub Releases](https://github.com/wnzai/kerf3d/releases) 下载预编译二进制，或源码安装：

```bash
cargo install --path crates/kerf-cli
kerf3d studio --port 7830
```

命令行建模、体检与基准测试：

```bash
kerf3d presets
kerf3d build desk-hook --param desk_thickness_mm=32 --param wall_mm=8 --out hook.3mf
kerf3d inspect shelf-bracket --material petg --load-kg 14.0 --overhang-deg 45
kerf3d bench
```

### 3. 编程 Agent MCP 服务（Claude Code / Codex / Cursor / OpenCode）

```json
{
  "mcpServers": {
    "kerf3d": {
      "command": "kerf3d",
      "args": ["mcp"]
    }
  }
}
```

---

## 可复现基准测试与已知局限

Apple Silicon 实测（`cargo run --release -p kerf-cli -- bench`）：

| 预设模型 | 零件数 | 三角面 | 水密流形 (0 开放 / 0 非流形) | 构建耗时 | 体检耗时 | Binary STL | 3MF (ZIP) | ISO STEP |
| :--- | ---: | ---: | :---: | ---: | ---: | ---: | ---: | ---: |
| `desk-hook` | 1 | 260 | ✅ YES | 0.11 ms | 0.72 ms | 13,084 B | 3,509 B | 35,147 B |
| `phone-stand` | 1 | 830 | ✅ YES | 5.08 ms | 0.89 ms | 41,584 B | 9,588 B | 114,246 B |
| `planetary-gear` | 5 | 2,864 | ✅ YES | 0.37 ms | 2.44 ms | 143,284 B | 27,149 B | 406,949 B |
| `hinge-box` | 3 | 3,044 | ✅ YES | 15.08 ms | 1.83 ms | 152,284 B | 29,311 B | 428,203 B |
| `cable-comb` | 1 | 1,208 | ✅ YES | 3.03 ms | 0.76 ms | 60,484 B | 12,532 B | 167,822 B |
| `shelf-bracket` | 1 | 1,088 | ✅ YES | 0.30 ms | 0.67 ms | 54,484 B | 9,702 B | 149,447 B |

- **WASM 体积**：未压缩 `812,498 B`，gzip 后 **`280,760 B`（约 281 KB）**，零 C/C++ 原生依赖。
- **诚实局限说明**：结构承重采用解析欧拉-伯努利悬臂梁 + 格林定理截面积分模型（假设各向同性均质材料），不模拟 FDM 层间各向异性、填充率孔隙或非线性塑性屈服；`.step` 导出为 ISO 10303-21 AP214 闭合壳体 `FACETED_BREP`（FreeCAD 可直接打开），非 NURBS 曲面。

---

## 相关开源项目

| 项目 | 简介 |
| :--- | :--- |
| **[wnzai/magpie-rust](https://github.com/wnzai/magpie-rust)** | 高性能 Rust 开发工具集 |
| **[wnzai/unrattle](https://github.com/wnzai/unrattle)** | 轻量本地优先诊断与工作流工具 |
| **[wnzai/curtain](https://github.com/wnzai/curtain)** | 轻量隐私与屏幕控制工具 |
| **[wnzai/portaplug](https://github.com/wnzai/portaplug)** | 便携插件与本地连接工具 |
| **[wnzai/parachute](https://github.com/wnzai/parachute)** | 安全优先的本地备份与恢复工具 |

## Star History

<div align="center">
  <a href="https://star-history.com/#wnzai/kerf3d&Date">
    <img src="https://api.star-history.com/svg?repos=wnzai/kerf3d&type=Date" alt="Star History Chart" width="680" />
  </a>
</div>
