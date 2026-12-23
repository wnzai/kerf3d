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
  <strong>Français</strong> ·
  <a href="README.es.md">Español</a>
</p>

<h3>L'alternative open-source locale à Claude 3D Builds — en Rust pur + 281 Ko WASM.</h3>

<p>
  Lancé le 21 décembre 2026, <strong>Claude 3D Builds</strong> est réservé aux abonnements payants <code>claude.ai</code> dans le cloud.<br/>
  <strong>Kerf3D</strong> offre un studio complet <strong>Design → Try → Build</strong> de CAO 3D paramétrique, d'audit d'imprimabilité et de simulation de charge dans votre navigateur, en binaire CLI autonome et en serveur MCP — 100 % hors ligne, sans verrouillage fournisseur, avec le LLM de votre choix (BYOK).
</p>

<p>
  <a href="https://github.com/wnzai/kerf3d/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/wnzai/kerf3d/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <a href="https://github.com/wnzai/kerf3d/releases"><img src="https://img.shields.io/github/v/release/wnzai/kerf3d?style=flat-square&color=E84C1E" alt="Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-17171A?style=flat-square" alt="MIT License" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Pure%20Rust%20%2B%20WASM-281%20KB%20gz-E84C1E?style=flat-square" alt="281 KB WASM" /></a>
  <a href="https://wnzai.github.io/kerf3d/"><img src="https://img.shields.io/badge/Live%20Web%20Studio-Open%20Now%20%E2%86%92-197A56?style=flat-square" alt="Live Web Studio" /></a>
</p>

<p><strong><a href="https://wnzai.github.io/kerf3d/">→ Ouvrir le Studio Web (Sans compte · 100 % WASM local)</a></strong></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/demo-dark.gif" />
  <source media="(prefers-color-scheme: light)" srcset="docs/assets/demo-light.gif" />
  <img alt="Kerf3D Demo" src="docs/assets/demo-light.gif" width="920" />
</picture>

</div>

---

## Comparatif

| Capacité | **Kerf3D** | **Claude 3D Builds** | **wrong-nebula/sculta** |
| :--- | :---: | :---: | :---: |
| **Studio visuel Design → Try → Build** | ✅ WebGL2 + WASM | ✅ Cloud Web | ❌ CLI seul |
| **100 % hors ligne / local** | ✅ Navigateur WASM & binaire unique | ❌ Cloud uniquement | ✅ Local |
| **IA multi-modèles BYOK** | ✅ OpenAI / Anthropic / Gemini / Ollama / OpenRouter | ❌ Claude uniquement | ❌ Non |
| **Imprimabilité & contrainte Von Mises** | ✅ Étanchéité, porte-à-faux, stabilité, carte thermique | ✅ Aperçu cloud | ⚠️ Basique |
| **Exports CAO & trancheurs** | ✅ `.3MF`, `.STL` binaire, ISO `.STEP`, `.OBJ` | ✅ `.STL` / `.3MF` | ⚠️ Maillage |
| **CLI + Serveur MCP** | ✅ `kerf3d` CLI + MCP stdio | ❌ Non | ⚠️ CLI seul |
| **Licence** | **MIT · Gratuit** | Abonnement payant | Open Source |

## Démarrage rapide

```bash
cargo install --path crates/kerf-cli
kerf3d studio --port 7830
kerf3d build desk-hook --param desk_thickness_mm=32 --out hook.3mf
kerf3d inspect shelf-bracket --material petg --load-kg 14.0
kerf3d bench
```

- **Taille WASM** : `812 498 o` brut / **`280 760 o` (~281 Ko) gzip**. Les 6 préréglages se génèrent en `0,11–15,08 ms` avec étanchéité 100 %.
- **Limites assumées** : le solveur de charge utilise un modèle analytique de poutre Euler-Bernoulli et d'intégrale de section par théorème de Green (matériau isotrope, pas d'éléments finis non linéaires FDM) ; l'export `.step` génère des solides ISO 10303-21 AP214 `FACETED_BREP`.

## Projets Open-Source Associés

[wnzai/magpie-rust](https://github.com/wnzai/magpie-rust) · [wnzai/unrattle](https://github.com/wnzai/unrattle) · [wnzai/curtain](https://github.com/wnzai/curtain) · [wnzai/portaplug](https://github.com/wnzai/portaplug) · [wnzai/parachute](https://github.com/wnzai/parachute)
