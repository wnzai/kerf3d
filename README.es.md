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
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <strong>Español</strong>
</p>

<h3>La alternativa open-source local a Claude 3D Builds — en Rust puro + 281 KB WASM.</h3>

<p>
  Lanzado el 21 de diciembre de 2026, <strong>Claude 3D Builds</strong> está limitado a suscripciones de pago en <code>claude.ai</code>.<br/>
  <strong>Kerf3D</strong> trae el estudio completo <strong>Design → Try → Build</strong> de CAD 3D paramétrico, auditoría de imprimibilidad y análisis de carga estructural directamente a tu navegador, CLI de un solo binario y servidor MCP — 100 % sin conexión, sin bloqueo de proveedor y con cualquier LLM (BYOK).
</p>

<p>
  <a href="https://github.com/wnzai/kerf3d/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wnzai/kerf3d/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <a href="https://github.com/wnzai/kerf3d/releases"><img src="https://img.shields.io/github/v/release/wnzai/kerf3d?style=flat-square&color=E84C1E" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-17171A?style=flat-square" alt="MIT License" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Pure%20Rust%20%2B%20WASM-281%20KB%20gz-E84C1E?style=flat-square" alt="281 KB WASM" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Live%20Web%20Studio-Open%20Now%20%E2%86%92-197A56?style=flat-square" alt="Live Web Studio" /></a>
</p>

<p><strong><a href="https://wnzai.github.io/kerf3d/">→ Abrir Web Studio en vivo (Sin registro · 100 % WASM local)</a></strong></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/demo-dark.gif" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/demo-light.gif" />
  <img alt="Kerf3D Demo" src="docs/assets/demo-light.gif" width="920" />
</picture>

</div>

---

## Comparativa

| Capacidad | **Kerf3D** | **Claude 3D Builds** | **wrong-nebula/sculta** |
| :--- | :---: | :---: | :---: |
| **Estudio visual Design → Try → Build** | ✅ WebGL2 + WASM | ✅ Web en la nube | ❌ Solo CLI |
| **100 % Offline / Local-First** | ✅ Navegador WASM y binario único | ❌ Solo nube | ✅ Local |
| **IA multimodelo BYOK** | ✅ OpenAI / Anthropic / Gemini / Ollama / OpenRouter | ❌ Solo Claude | ❌ No |
| **Imprimibilidad y tensión Von Mises** | ✅ Estanqueidad, voladizos, estabilidad, mapa térmico | ✅ Vista nube | ⚠️ Básico |
| **Exportación CAD y laminadores** | ✅ `.3MF`, `.STL` binario, ISO `.STEP`, `.OBJ` | ✅ `.STL` / `.3MF` | ⚠️ Solo mallas |
| **CLI + Servidor MCP** | ✅ `kerf3d` CLI + MCP stdio | ❌ No | ⚠️ Solo CLI |
| **Licencia** | **MIT · Gratis** | Plan de pago | Open Source |

## Inicio rápido

```bash
cargo install --path crates/kerf-cli
kerf3d studio --port 7830
kerf3d build desk-hook --param desk_thickness_mm=32 --out hook.3mf
kerf3d inspect shelf-bracket --material petg --load-kg 14.0
kerf3d bench
```

- **Tamaño WASM**: `812,498 B` sin comprimir / **`280,760 B` (~281 KB) gzip**. Los 6 preajustes se generan en `0.11–15.08 ms` con 100 % de estanqueidad.
- **Limitaciones**: el cálculo estructural emplea un modelo analítico de viga Euler-Bernoulli e integración de sección transversal por teorema de Green (material isótropo, no FEA no lineal FDM); `.step` exporta sólidos ISO 10303-21 AP214 `FACETED_BREP`.

## Proyectos Open-Source Relacionados

[wnzai/magpie-rust](https://github.com/wnzai/magpie-rust) · [wnzai/unrattle](https://github.com/wnzai/unrattle) · [wnzai/curtain](https://github.com/wnzai/curtain) · [wnzai/portaplug](https://github.com/wnzai/portaplug) · [wnzai/parachute](https://github.com/wnzai/parachute)
