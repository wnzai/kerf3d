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
  <strong>Deutsch</strong> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a>
</p>

<h3>Die lokale Open-Source-Alternative zu Claude 3D Builds — in purem Rust + 281 KB WASM.</h3>

<p>
  <strong>Claude 3D Builds</strong> (veröffentlicht am 21. Dezember 2026) ist an kostenpflichtige <code>claude.ai</code>-Abos und Cloud-Sitzungen gebunden.<br/>
  <strong>Kerf3D</strong> bringt ein vollständiges <strong>Design → Try → Build</strong> parametrisches 3D-CAD-, Druckbarkeits- und Lastanalyse-Studio direkt in deinen Browser, als Single-Binary-CLI und als Agent-MCP — 100 % offline, ohne Vendor-Lock-in, mit jedem beliebigen LLM (BYOK).
</p>

<p>
  <a href="https://github.com/wnzai/kerf3d/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wnzai/kerf3d/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <a href="https://github.com/wnzai/kerf3d/releases"><img src="https://img.shields.io/github/v/release/wnzai/kerf3d?style=flat-square&color=E84C1E" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-17171A?style=flat-square" alt="MIT License" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Pure%20Rust%20%2B%20WASM-281%20KB%20gz-E84C1E?style=flat-square" alt="281 KB WASM" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Live%20Web%20Studio-Open%20Now%20%E2%86%92-197A56?style=flat-square" alt="Live Web Studio" /></a>
</p>

<p><strong><a href="https://wnzai.github.io/kerf3d/">→ Live Web Studio öffnen (Kein Login · Läuft lokal via WASM)</a></strong></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/demo-dark.gif" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/demo-light.gif" />
  <img alt="Kerf3D Demo" src="docs/assets/demo-light.gif" width="920" />
</picture>

</div>

---

## Vergleich

| Funktion | **Kerf3D** | **Claude 3D Builds** | **wrong-nebula/sculta** |
| :--- | :---: | :---: | :---: |
| **Visuelles Design → Try → Build Studio** | ✅ WebGL2 + WASM | ✅ Cloud-Web-UI | ❌ Nur CLI |
| **100 % Offline & Local-First** | ✅ Browser-WASM & Single-Binary | ❌ Nur Cloud | ✅ Lokal |
| **Multi-Modell BYOK-KI** | ✅ OpenAI / Anthropic / Gemini / Ollama / OpenRouter | ❌ Nur Claude | ❌ Keine |
| **Druckbarkeit & Von-Mises-Lastanalyse** | ✅ Wasserdicht, Überhänge, Standfestigkeit, Heatmap | ✅ Cloud-Vorschau | ⚠️ Basis-Checks |
| **CAD- & Slicer-Exporte** | ✅ `.3MF`, Binary `.STL`, ISO `.STEP`, `.OBJ` | ✅ `.STL` / `.3MF` | ⚠️ Nur Mesh |
| **CLI + Agent MCP** | ✅ `kerf3d` CLI + stdio MCP | ❌ Keine | ⚠️ Nur CLI |
| **Lizenz** | **MIT · Kostenlos** | Bezahlplan | Open Source |

## Schnellstart

```bash
cargo install --path crates/kerf-cli
kerf3d studio --port 7830
kerf3d build shelf-bracket --param arm_length_mm=140 --out bracket.step
kerf3d inspect shelf-bracket --material petg --load-kg 14.0
kerf3d bench
```

- **WASM-Größe**: `812.498 B` roh / **`280.760 B` (~281 KB) gzip**. Alle 6 Presets bauen in `0,11–15,08 ms` vollständig wasserdicht (0 offene Kanten).
- **Grenzen**: Die Lastberechnung nutzt ein analytisches Euler-Bernoulli-Balken- und Querschnittsmodell (isotrop, keine nichtlineare FDM-Schicht-FEA); `.step` exportiert ISO 10303-21 AP214 `FACETED_BREP`-Volumenkörper.

## Verwandte Open-Source-Projekte

[wnzai/magpie-rust](https://github.com/wnzai/magpie-rust) · [wnzai/unrattle](https://github.com/wnzai/unrattle) · [wnzai/curtain](https://github.com/wnzai/curtain) · [wnzai/portaplug](https://github.com/wnzai/portaplug) · [wnzai/parachute](https://github.com/wnzai/parachute)
