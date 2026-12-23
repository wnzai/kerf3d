<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/logo-light.svg" />
  <img alt="Kerf3D" src="docs/assets/logo-light.svg" width="260" />
</picture>

<p>
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <strong>한국어</strong> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a>
</p>

<h3>Claude 3D Builds의 로컬 우선 오픈소스 대안 — 순수 Rust + 281 KB WASM.</h3>

<p>
  2026년 12월 21일 출시된 <strong>Claude 3D Builds</strong>는 유료 <code>claude.ai</code> 구독과 클라우드에 종속되어 있습니다.<br/>
  <strong>Kerf3D</strong>는 완전한 <strong>Design → Try → Build</strong> 파라메트릭 3D CAD, 출력성 및 구조 하중 분석 스튜디오를 브라우저 WASM, 단일 바이너리 CLI, 에이전트 MCP로 100% 오프라인 제공합니다.
</p>

<p>
  <a href="https://github.com/wnzai/kerf3d/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wnzai/kerf3d/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <a href="https://github.com/wnzai/kerf3d/releases"><img src="https://img.shields.io/github/v/release/wnzai/kerf3d?style=flat-square&color=E84C1E" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-17171A?style=flat-square" alt="MIT License" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Pure%20Rust%20%2B%20WASM-281%20KB%20gz-E84C1E?style=flat-square" alt="281 KB WASM" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Live%20Web%20Studio-Open%20Now%20%E2%86%92-197A56?style=flat-square" alt="Live Web Studio" /></a>
</p>

<p><strong><a href="https://wnzai.github.io/kerf3d/">→ Live Web Studio 열기 (로그인 불필요 · 브라우저 WASM 실행)</a></strong></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/demo-dark.gif" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/demo-light.gif" />
  <img alt="Kerf3D Demo" src="docs/assets/demo-light.gif" width="920" />
</picture>

</div>

---

## 비교

| 기능 | **Kerf3D** | **Claude 3D Builds** | **wrong-nebula/sculta** |
| :--- | :---: | :---: | :---: |
| **Design → Try → Build 스튜디오** | ✅ WebGL2 + WASM | ✅ 클라우드 웹 UI | ❌ CLI 전용 |
| **100% 오프라인 / 로컬 실행** | ✅ 브라우저 WASM & 단일 바이너리 | ❌ 클라우드 전용 | ✅ 로컬 |
| **멀티 모델 BYOK AI** | ✅ OpenAI / Anthropic / Gemini / Ollama / OpenRouter | ❌ Claude 종속 | ❌ 없음 |
| **출력성 & 폰 미세스 응력 히트맵** | ✅ 수밀성, 오버행, 전도 안정성, 응력장 | ✅ 클라우드 미리보기 | ⚠️ 기본 검사 |
| **CAD / 슬라이서 내보내기** | ✅ `.3MF`, Binary `.STL`, ISO `.STEP`, `.OBJ` | ✅ `.STL` / `.3MF` | ⚠️ 메쉬 전용 |
| **단일 바이너리 CLI + MCP** | ✅ `kerf3d` CLI + stdio MCP | ❌ 없음 | ⚠️ CLI 전용 |
| **라이선스** | **MIT · 무료 오픈소스** | 유료 플랜 | 오픈소스 |

## 빠른 시작

```bash
cargo install --path crates/kerf-cli
kerf3d studio --port 7830
kerf3d build desk-hook --param desk_thickness_mm=32 --out hook.3mf
kerf3d inspect shelf-bracket --material petg --load-kg 14.0
kerf3d bench
```

- **WASM 크기**: 원본 `812,498 B` / gzip **`280,760 B` (~281 KB)**. 6개 내장 프리셋 모두 `0.11–15.08 ms` 내에 100% 수밀 메쉬로 생성됩니다.
- **한계 명시**: 하중 해석은 등방성 균질 재료를 가정한 오일러-베르누이 보 및 그린 정리 단면 모델이며 비선형 FDM 이방성 FEA가 아닙니다. `.step`은 ISO 10303-21 AP214 `FACETED_BREP` 형식입니다.

## 관련 오픈소스 프로젝트

[wnzai/magpie-rust](https://github.com/wnzai/magpie-rust) · [wnzai/unrattle](https://github.com/wnzai/unrattle) · [wnzai/curtain](https://github.com/wnzai/curtain) · [wnzai/portaplug](https://github.com/wnzai/portaplug) · [wnzai/parachute](https://github.com/wnzai/parachute)
