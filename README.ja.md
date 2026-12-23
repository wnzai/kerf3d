<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/logo-light.svg" />
  <img alt="Kerf3D" src="docs/assets/logo-light.svg" width="260" />
</picture>

<p>
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <strong>日本語</strong> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a>
</p>

<h3>Claude 3D Builds のローカルファーストなオープンソース代替 —— Pure Rust + 281 KB WASM。</h3>

<p>
  2026年12月21日に公開された <strong>Claude 3D Builds</strong> は有料の <code>claude.ai</code> プランとクラウドに限定されています。<br/>
  <strong>Kerf3D</strong> は完全な <strong>Design → Try → Build</strong> パラメトリック 3D CAD・造形性検査・構造荷重スタジオを、ブラウザ、単一バイナリ CLI、MCP サーバーとして 100% オフラインかつベンダーロックインなしで提供します。
</p>

<p>
  <a href="https://github.com/wnzai/kerf3d/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wnzai/kerf3d/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <a href="https://github.com/wnzai/kerf3d/releases"><img src="https://img.shields.io/github/v/release/wnzai/kerf3d?style=flat-square&color=E84C1E" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-17171A?style=flat-square" alt="MIT License" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Pure%20Rust%20%2B%20WASM-281%20KB%20gz-E84C1E?style=flat-square" alt="281 KB WASM" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Live%20Web%20Studio-Open%20Now%20%E2%86%92-197A56?style=flat-square" alt="Live Web Studio" /></a>
</p>

<p><strong><a href="https://wnzai.github.io/kerf3d/">→ Live Web Studio を開く（ログイン不要・ブラウザ WASM で完結）</a></strong></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/demo-dark.gif" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/demo-light.gif" />
  <img alt="Kerf3D Demo" src="docs/assets/demo-light.gif" width="920" />
</picture>

</div>

---

## 比較

| 機能 | **Kerf3D** | **Claude 3D Builds** | **wrong-nebula/sculta** |
| :--- | :---: | :---: | :---: |
| **Design → Try → Build スタジオ** | ✅ WebGL2 + WASM | ✅ クラウド Web UI | ❌ CLI のみ |
| **100% オフライン / ローカル実行** | ✅ ブラウザ WASM & 単一バイナリ | ❌ クラウド限定 | ✅ ローカル |
| **マルチモデル BYOK AI** | ✅ OpenAI / Anthropic / Gemini / Ollama / OpenRouter | ❌ Claude 専用 | ❌ なし |
| **造形性・ミーゼス応力ヒートマップ** | ✅ 水密・オーバーハング・転倒安定性・応力解析 | ✅ クラウド表示 | ⚠️ 基本検査 |
| **CAD / スライサー書き出し** | ✅ `.3MF`, Binary `.STL`, ISO `.STEP`, `.OBJ` | ✅ `.STL` / `.3MF` | ⚠️ メッシュのみ |
| **CLI + Agent MCP** | ✅ `kerf3d` CLI + stdio MCP | ❌ なし | ⚠️ CLI のみ |
| **ライセンス** | **MIT · 無料** | 有料プラン | OSS |

## クイックスタート

```bash
cargo install --path crates/kerf-cli
kerf3d studio --port 7830
kerf3d build shelf-bracket --param arm_length_mm=140 --out bracket.3mf
kerf3d inspect shelf-bracket --material petg --load-kg 14.0
kerf3d bench
```

- **WASM サイズ**: `812,498 B`（gzip 後 **`280,760 B` / 約 281 KB**）。全6プリセットが `0.11–15.08 ms` で 100% 水密（境界エッジ 0）に生成されます。
- **制約事項**: 荷重解析は等方性材料を仮定した解析的オイラー・ベルヌーイ梁＋グリーンの定理による断面モデルであり、FDM 層間異方性の非線形 FEA ではありません。`.step` は ISO 10303-21 AP214 `FACETED_BREP` 形式です。

## 関連オープンソースプロジェクト

[wnzai/magpie-rust](https://github.com/wnzai/magpie-rust) · [wnzai/unrattle](https://github.com/wnzai/unrattle) · [wnzai/curtain](https://github.com/wnzai/curtain) · [wnzai/portaplug](https://github.com/wnzai/portaplug) · [wnzai/parachute](https://github.com/wnzai/parachute)
