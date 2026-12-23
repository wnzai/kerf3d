<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/logo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/logo-light.svg" />
  <img alt="Kerf3D" src="docs/assets/logo-light.svg" width="260" />
</picture>

<p>
  <strong>English</strong> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a>
</p>

<h3>Local-first, open-source alternative to Claude 3D Builds — in pure Rust + 281 KB WASM.</h3>

<p>
  Anthropic launched <strong>Claude 3D Builds</strong> on December 21, 2026 — locked behind paid <code>claude.ai</code> subscriptions and cloud sessions.<br/>
  <strong>Kerf3D</strong> brings the complete <strong>Design → Try → Build</strong> parametric 3D CAD, printability &amp; structural load studio directly to your browser, single-binary CLI, and coding-agent MCP — 100% offline, zero vendor lock-in, bring any LLM.
</p>

<p>
  <a href="https://github.com/wnzai/kerf3d/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wnzai/kerf3d/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <a href="https://github.com/wnzai/kerf3d/releases"><img src="https://img.shields.io/github/v/release/wnzai/kerf3d?style=flat-square&color=E84C1E" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-17171A?style=flat-square" alt="MIT License" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Pure%20Rust%20%2B%20WASM-281%20KB%20gz-E84C1E?style=flat-square" alt="281 KB WASM" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Live%20Web%20Studio-Open%20Now%20%E2%86%92-197A56?style=flat-square" alt="Live Web Studio" /></a>
</p>

<p>
  <strong><a href="https://wnzai.github.io/kerf3d/">→ Launch Live Web Studio (No Login, Runs 100% in Browser WASM)</a></strong>
</p>

<br/>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/demo-dark.gif" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/demo-light.gif" />
  <img alt="Kerf3D Interactive WebGL2 CAD Studio Demo" src="docs/assets/demo-light.gif" width="920" />
</picture>

</div>

---

## Why Kerf3D?

| Capability | **Kerf3D** | **Claude 3D Builds** | **wrong-nebula/sculta** |
| :--- | :---: | :---: | :---: |
| **Visual Design → Try → Build Studio** | ✅ WebGL2 + WASM | ✅ Cloud Web UI | ❌ CLI / script only |
| **100% Offline & Local-First** | ✅ Browser WASM & single binary | ❌ Cloud-only (`claude.ai`) | ✅ Local |
| **Multi-Model BYOK AI** | ✅ OpenAI, Anthropic, Gemini, Ollama, OpenRouter | ❌ Claude-only lock-in | ❌ Manual / external |
| **Printability & Von Mises Load Audit** | ✅ Watertight, overhangs, tip-over, stress heatmap | ✅ Cloud preview | ⚠️ Basic mesh checks |
| **Verified CAD & Slicer Exports** | ✅ `.3MF`, Binary `.STL`, ISO `.STEP`, `.OBJ` | ✅ `.STL` / `.3MF` | ⚠️ Mesh exports |
| **Single-Binary CLI + Agent MCP** | ✅ `kerf3d` CLI + stdio JSON-RPC MCP | ❌ None | ⚠️ CLI only |
| **License & Cost** | **MIT · Free & Open Source** | Paid `claude.ai` plan | Open Source |

---

## Visual Showcase

<table>
  <tr>
    <td width="50%">
      <img src="docs/assets/showcase-light.png" alt="Kerf3D Light Mode Design Studio — Exploded Planetary Gearbox" />
      <p align="center"><strong>01 DESIGN (Drafting Vellum)</strong> — Live parametric sliders, exploded 5-part planetary gearbox, millimeter caliper dimensions, and BYOK AI copilot.</p>
    </td>
    <td width="50%">
      <img src="docs/assets/showcase-dark.png" alt="Kerf3D Dark Mode Try Studio — Von Mises Stress Heatmap" />
      <p align="center"><strong>02 TRY (Machined Graphite)</strong> — Real-time Von Mises structural stress heatmap, load force vector, safety factor, overhang &amp; tip-over audit.</p>
    </td>
  </tr>
</table>

<p align="center">
  <img src="docs/assets/studio-light-build.png" alt="Kerf3D Build Mode — BOM and Verified Exports" width="88%" /><br/>
  <strong>03 BUILD</strong> — Per-part BOM, filament &amp; cost breakdown, articulated hinge preview, and 1-click client-side <code>.3MF</code> / <code>.STL</code> / <code>.STEP</code> / <code>.OBJ</code> exports.
</p>

---

## Quickstart

### 1. Live Browser Studio (Zero Install)
Open **[https://wnzai.github.io/kerf3d/](https://wnzai.github.io/kerf3d/)** — the full pure-Rust CAD kernel loads as a `281 KB` gzipped WebAssembly binary and runs locally in your browser. Drag-and-drop any `.stl`, `.obj`, or `.3mf` file directly onto the viewport to audit or convert it.

### 2. Local Single-Binary Studio & CLI
Download a prebuilt binary from [GitHub Releases](https://github.com/wnzai/kerf3d/releases), or build from source:

```bash
cargo install --path crates/kerf-cli
```

Launch the embedded offline Web Studio (zero Node.js, zero external assets):

```bash
kerf3d studio --port 7830
# Serving at http://127.0.0.1:7830
```

Use the CLI for deterministic builds, audits, and benchmarks:

```bash
# List all 6 built-in parametric presets
kerf3d presets

# Build a custom-sized desk hook directly to multi-part 3MF or ISO STEP
kerf3d build desk-hook --param desk_thickness_mm=32 --param wall_mm=8 --out hook.3mf
kerf3d build shelf-bracket --param arm_length_mm=140 --param rib_thickness_mm=8 --out bracket.step

# Inspect printability, watertightness, overhangs, stability & 14 kg PETG load
kerf3d inspect shelf-bracket --material petg --load-kg 14.0 --overhang-deg 45

# Inspect any existing .stl, .obj, or .3mf file on disk
kerf3d inspect ./part.stl --material pla --load-kg 5.0 --json

# Run reproducible release benchmarks across all 6 presets
kerf3d bench
```

### 3. MCP Server for Coding Agents (Claude Code, Codex, Cursor, OpenCode)
`kerf3d mcp` exposes a stdio JSON-RPC 2.0 MCP server with `list_presets`, `build_model`, `inspect_model`, and `export_model`:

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

### 4. BYOK Multi-Model AI Copilot
In **01 DESIGN → BYOK AI COPILOT → Provider**, configure any provider — **OpenAI**, **Anthropic**, **Google Gemini**, **OpenRouter**, or local **Ollama**. API keys stay exclusively in your browser's `localStorage`; Kerf3D sends its compact TOML recipe schema directly to your chosen endpoint and compiles the returned parametric recipe locally in WASM.

---

## Reproducible Benchmarks & Measured Sizes

Measured on Apple Silicon (`cargo run --release -p kerf-cli -- bench`, 5 iterations per preset):

| Preset | Parts | Triangles | Watertight (0 open / 0 nm) | Build (ms) | Audit (ms) | Binary STL | 3MF (ZIP) | ISO STEP |
| :--- | ---: | ---: | :---: | ---: | ---: | ---: | ---: | ---: |
| `desk-hook` | 1 | 260 | ✅ YES | 0.11 ms | 0.72 ms | 13,084 B | 3,509 B | 35,147 B |
| `phone-stand` | 1 | 830 | ✅ YES | 5.08 ms | 0.89 ms | 41,584 B | 9,588 B | 114,246 B |
| `planetary-gear` | 5 | 2,864 | ✅ YES | 0.37 ms | 2.44 ms | 143,284 B | 27,149 B | 406,949 B |
| `hinge-box` | 3 | 3,044 | ✅ YES | 15.08 ms | 1.83 ms | 152,284 B | 29,311 B | 428,203 B |
| `cable-comb` | 1 | 1,208 | ✅ YES | 3.03 ms | 0.76 ms | 60,484 B | 12,532 B | 167,822 B |
| `shelf-bracket` | 1 | 1,088 | ✅ YES | 0.30 ms | 0.67 ms | 54,484 B | 9,702 B | 149,447 B |

- **WASM Core (`web/pkg/kerf_wasm_bg.wasm`)**: `812,498 bytes` raw · **`280,760 bytes` (~281 KB) gzipped** — zero C/C++ dependencies, pure Rust.

### Honest Engineering Limitations
- **Structural Load Model**: `simulate_load` uses an analytical Euler-Bernoulli cantilever beam and Green's-theorem cross-section slice model assuming isotropic homogeneous material. It does **not** perform full 3D nonlinear FEA, nor does it model FDM layer-line anisotropy, infill porosity, or localized fastener stress concentrations. Treat safety factors as rapid design-iteration guidance, not aerospace certification.
- **STEP Export Geometry**: `.step` exports conform to ISO 10303-21 AP214 using closed-shell `FACETED_BREP` solids (parsed cleanly by FreeCAD and OpenCASCADE), rather than analytic NURBS B-spline fillets.
- **BYOK AI Recipe Quality**: AI-generated TOML recipes depend on your selected model; Kerf3D validates syntax, watertightness, and printability deterministically on every build so broken generations are caught immediately.

---

## Architecture

```text
kerf3d/
├── crates/
│   ├── kerf-core/   # Pure-Rust math, primitives, BSP CSG + T-junction healing, TOML/JSON recipes,
│   │                # 6 presets, printability/load audit, Binary STL / OBJ / 3MF / AP214 STEP I/O
│   ├── kerf-wasm/   # wasm-bindgen bindings compiled to 281 KB gz WASM
│   └── kerf-cli/    # `kerf3d` binary: presets, build, inspect, bench, stdio MCP, embedded `studio`
├── web/             # Zero-npm vanilla WebGL2 Swiss Industrial Studio + compiled web/pkg/
└── docs/assets/     # Real headless-captured screenshots, Light/Dark GIFs, SVG logos
```

---

## Contributing

Contributions, new parametric TOML presets, slicer tests, and geometry improvements are welcome!

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown -p kerf-wasm
```

---

## Related Open-Source Projects

| Project | Description |
| :--- | :--- |
| **[wnzai/magpie-rust](https://github.com/wnzai/magpie-rust)** | High-performance Rust tooling & developer utilities |
| **[wnzai/unrattle](https://github.com/wnzai/unrattle)** | Fast, calm local-first diagnostic & workflow utility |
| **[wnzai/curtain](https://github.com/wnzai/curtain)** | Lightweight privacy & display control utility |
| **[wnzai/portaplug](https://github.com/wnzai/portaplug)** | Portable plugin & local connectivity utility |
| **[wnzai/parachute](https://github.com/wnzai/parachute)** | Safety-first local backup & recovery utility |

## Star History

<div align="center">
  <a href="https://star-history.com/#wnzai/kerf3d&Date">
    <img src="https://api.star-history.com/svg?repos=wnzai/kerf3d&type=Date" alt="Star History Chart" width="680" />
  </a>
</div>
