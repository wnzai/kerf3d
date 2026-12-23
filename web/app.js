import initWasm, {
  list_presets_json,
  build_preset_json,
  build_recipe_toml_json,
  import_mesh_bytes_json,
  analyze_recipe_json,
  analyze_mesh_bytes_json,
  export_recipe_bytes,
  export_imported_bytes,
  llm_system_prompt,
} from './pkg/kerf_wasm.js';
import { CadViewport } from './viewport.js';
import { I18N } from './i18n.js';

const PROVIDER_DEFAULTS = {
  openai: {
    endpoint: 'https://api.openai.com/v1/chat/completions',
    model: 'gpt-4o-mini',
    label: 'OpenAI',
  },
  anthropic: {
    endpoint: 'https://api.anthropic.com/v1/messages',
    model: 'claude-3-5-sonnet-latest',
    label: 'Anthropic',
  },
  gemini: {
    endpoint: 'https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent',
    model: 'gemini-2.5-flash',
    label: 'Gemini',
  },
  openrouter: {
    endpoint: 'https://openrouter.ai/api/v1/chat/completions',
    model: 'anthropic/claude-3.5-sonnet',
    label: 'OpenRouter',
  },
  ollama: {
    endpoint: 'http://127.0.0.1:11434/api/chat',
    model: 'qwen2.5-coder:7b',
    label: 'Ollama',
  },
};

const state = {
  ready: false,
  lang: 'en',
  theme: 'light',
  mode: 'design', // design | try | build
  presets: [],
  sourceKind: 'preset', // preset | custom_toml | imported
  presetId: 'planetary-gear',
  recipeToml: '',
  params: {},
  importedFilename: null,
  importedBytes: null,
  payload: null,
  analysis: null,
  lastBuildMs: 0,
  simOptions: {
    material: 'pla',
    load_kg: 5.0,
    load_axis: '-z',
    overhang_deg: 45.0,
  },
  heatMode: 'none', // none | stress | overhang
  sliceOpen: false,
  sliceAxis: 0,
  sliceFrac: 0.52,
  explode: 0.0,
  viewport: null,
};

const $ = (id) => document.getElementById(id);

function t(key) {
  return (I18N[state.lang] && I18N[state.lang][key]) || I18N.en[key] || key;
}

function presetLabel(id) {
  return (I18N[state.lang]?.presets?.[id]) || id;
}

function applyI18n() {
  document.documentElement.lang = state.lang === 'zh' ? 'zh-CN' : 'en';
  document.querySelectorAll('[data-i18n]').forEach((el) => {
    const k = el.getAttribute('data-i18n');
    el.textContent = t(k);
  });
  $('btn-lang').textContent = state.lang === 'en' ? '中文' : 'EN';
  $('viewport-stage').setAttribute('data-drop-hint', t('drop_hint'));
  $('ai-prompt').placeholder = t('ai_placeholder');
  renderPresetStrip();
  if (state.analysis) {
    renderTelemetry();
    renderTryPane();
  }
}

function applyTheme(theme) {
  state.theme = theme === 'dark' ? 'dark' : 'light';
  document.documentElement.setAttribute('data-theme', state.theme);
  $('btn-theme').textContent = state.theme === 'dark' ? '☀' : '◐';
  if (state.viewport) {
    state.viewport.setTheme(state.theme === 'dark');
  }
  try {
    localStorage.setItem('kerf3d_theme', state.theme);
  } catch (_) {}
}

function setMode(mode) {
  state.mode = mode;
  document.querySelectorAll('.mode-btn').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.mode === mode);
  });
  document.querySelectorAll('.mode-pane').forEach((pane) => {
    pane.classList.toggle('active', pane.id === `pane-${mode}`);
  });

  const railTry = $('rail-try');
  railTry.classList.toggle('hidden', mode !== 'try');

  if (mode === 'try') {
    // Auto-engage stress heatmap in Try mode if currently solid so users see instant feedback
    if (state.heatMode === 'none') {
      setHeatMode('stress');
    } else {
      updateHeatmapLegend();
    }
  } else {
    setHeatMode('none');
  }
  updateMotionRail();
}

function setHeatMode(mode) {
  state.heatMode = mode;
  document.querySelectorAll('.heat-btn').forEach((b) => {
    b.classList.toggle('active', b.dataset.heat === mode);
  });
  if (state.viewport) {
    state.viewport.setHeatMode(mode);
  }
  updateHeatmapLegend();
}

function updateHeatmapLegend() {
  const legend = $('heatmap-legend');
  if (state.heatMode === 'none' || !state.analysis) {
    legend.classList.add('hidden');
    return;
  }
  legend.classList.remove('hidden');
  const bar = $('legend-bar');
  const c = state.analysis.combined;
  if (state.heatMode === 'stress') {
    bar.classList.remove('overhang-bar');
    $('legend-label').textContent = 'VON MISES MPa';
    $('legend-yield').textContent = `YIELD ${c.load.yield_mpa.toFixed(0)}`;
    const peak = c.load.peak_stress_mpa;
    $('legend-min').textContent = '0.0';
    $('legend-mid').textContent = (peak * 0.5).toFixed(1);
    $('legend-max').textContent = `${peak.toFixed(1)} MPa`;
  } else {
    bar.classList.add('overhang-bar');
    $('legend-label').textContent = `OVERHANG >${c.overhang.threshold_deg.toFixed(0)}°`;
    $('legend-yield').textContent = `${c.overhang.overhang_ratio_pct.toFixed(1)}%`;
    $('legend-min').textContent = 'SAFE';
    $('legend-mid').textContent = '';
    $('legend-max').textContent = 'SUPPORT';
  }
}

function renderPresetStrip() {
  const strip = $('preset-strip');
  strip.innerHTML = '';
  for (const p of state.presets) {
    const btn = document.createElement('button');
    btn.className = 'preset-pill' + (state.sourceKind === 'preset' && state.presetId === p.id ? ' active' : '');
    btn.textContent = presetLabel(p.id);
    btn.title = p.title;
    btn.dataset.preset = p.id;
    btn.addEventListener('click', () => selectPreset(p.id));
    strip.appendChild(btn);
  }
}

function selectPreset(presetId, overrides = {}, fitCamera = true) {
  const t0 = performance.now();
  const payloadStr = build_preset_json(presetId, JSON.stringify(overrides));
  const payload = JSON.parse(payloadStr);
  const analysisStr = analyze_recipe_json(
    payload.recipe_toml,
    JSON.stringify(payload.resolved_params),
    JSON.stringify(state.simOptions)
  );
  const analysis = JSON.parse(analysisStr);
  state.lastBuildMs = performance.now() - t0;

  state.sourceKind = 'preset';
  state.presetId = presetId;
  state.recipeToml = payload.recipe_toml;
  state.params = { ...payload.resolved_params };
  state.importedFilename = null;
  state.importedBytes = null;
  state.payload = payload;
  state.analysis = analysis;

  // Reset explode & motion smoothly when switching presets
  if (fitCamera) {
    state.explode = 0;
    $('slider-explode').value = '0';
    $('val-explode').textContent = '0%';
    state.viewport.setExplode(0);
    state.viewport.setMotionPlaying(false);
    state.viewport.setMotionPhase(0);
    $('btn-motion-play').textContent = t('motion_play');
    $('btn-motion-play').classList.remove('active');
    $('slider-motion').value = '0';
  }

  state.viewport.loadScene(payload, analysis, fitCamera);
  state.viewport.setLoadInfo({
    loadKg: state.simOptions.load_kg,
    loadAxis: state.simOptions.load_axis,
  });

  renderPresetStrip();
  renderAllPanels();
}

function rebuildCurrentRecipe(fitCamera = false) {
  if (state.sourceKind === 'imported') {
    reanalyzeOnly();
    return;
  }
  const t0 = performance.now();
  const payloadStr = build_recipe_toml_json(state.recipeToml, JSON.stringify(state.params));
  const payload = JSON.parse(payloadStr);
  const analysisStr = analyze_recipe_json(
    state.recipeToml,
    JSON.stringify(payload.resolved_params),
    JSON.stringify(state.simOptions)
  );
  const analysis = JSON.parse(analysisStr);
  state.lastBuildMs = performance.now() - t0;

  state.payload = payload;
  state.analysis = analysis;
  state.params = { ...payload.resolved_params };
  state.viewport.loadScene(payload, analysis, fitCamera);
  state.viewport.setLoadInfo({
    loadKg: state.simOptions.load_kg,
    loadAxis: state.simOptions.load_axis,
  });
  renderAllPanels(false);
}

function reanalyzeOnly() {
  const t0 = performance.now();
  let analysisStr;
  if (state.sourceKind === 'imported' && state.importedBytes) {
    analysisStr = analyze_mesh_bytes_json(
      state.importedFilename,
      state.importedBytes,
      JSON.stringify(state.simOptions)
    );
  } else {
    analysisStr = analyze_recipe_json(
      state.recipeToml,
      JSON.stringify(state.params),
      JSON.stringify(state.simOptions)
    );
  }
  state.analysis = JSON.parse(analysisStr);
  state.lastBuildMs = performance.now() - t0;
  state.viewport.updateAnalysis(state.analysis);
  state.viewport.setLoadInfo({
    loadKg: state.simOptions.load_kg,
    loadAxis: state.simOptions.load_axis,
  });
  renderTelemetry();
  renderTryPane();
  renderBuildPane();
  updateHeatmapLegend();
}

async function importMeshFile(file) {
  const buf = new Uint8Array(await file.arrayBuffer());
  const t0 = performance.now();
  const payload = JSON.parse(import_mesh_bytes_json(file.name, buf));
  const analysis = JSON.parse(
    analyze_mesh_bytes_json(file.name, buf, JSON.stringify(state.simOptions))
  );
  state.lastBuildMs = performance.now() - t0;

  state.sourceKind = 'imported';
  state.importedFilename = file.name;
  state.importedBytes = buf;
  state.recipeToml = '';
  state.params = {};
  state.payload = payload;
  state.analysis = analysis;

  state.viewport.loadScene(payload, analysis, true);
  state.viewport.setLoadInfo({
    loadKg: state.simOptions.load_kg,
    loadAxis: state.simOptions.load_axis,
  });
  renderPresetStrip();
  renderAllPanels();
}

function renderAllPanels(rebuildSliders = true) {
  renderModelHeader();
  if (rebuildSliders) renderParamSliders();
  $('toml-editor').value = state.recipeToml || '# Imported raw mesh — TOML recipe N/A';
  renderTelemetry();
  renderTryPane();
  renderBuildPane();
  updateHeatmapLegend();
  updateMotionRail();
}

function renderModelHeader() {
  const p = state.payload;
  if (!p) return;
  $('model-title').textContent = p.title || p.name;
  $('part-badge').textContent = `${p.parts.length} ${p.parts.length === 1 ? 'PART' : 'PARTS'}`;
  const d = p.dimensions_mm;
  $('model-dims').textContent = `${d[0].toFixed(1)} × ${d[1].toFixed(1)} × ${d[2].toFixed(1)} mm`;
  $('model-note').textContent =
    state.sourceKind === 'imported' ? t('imported_note') : (p.description || '');
}

function renderParamSliders() {
  const list = $('param-list');
  list.innerHTML = '';
  const schema = state.payload?.params_schema || {};
  const keys = Object.keys(schema);
  if (keys.length === 0) {
    list.innerHTML = `<div style="font-size:11.5px;color:var(--ink-muted)">${t('imported_note')}</div>`;
    return;
  }

  for (const key of keys) {
    const def = schema[key];
    const val = state.params[key] ?? def.default;

    const row = document.createElement('div');
    row.className = 'param-row';

    const top = document.createElement('div');
    top.className = 'param-top';
    const nameEl = document.createElement('span');
    nameEl.className = 'param-name';
    nameEl.textContent = def.label || key;

    const valWrap = document.createElement('span');
    valWrap.className = 'param-value';
    const valNum = document.createElement('span');
    valNum.textContent = formatParamVal(val, def.step);
    const unitEl = document.createElement('span');
    unitEl.className = 'param-unit';
    unitEl.textContent = def.unit === 'count' ? '' : (def.unit || 'mm');
    valWrap.appendChild(valNum);
    valWrap.appendChild(unitEl);

    top.appendChild(nameEl);
    top.appendChild(valWrap);

    const slider = document.createElement('input');
    slider.type = 'range';
    slider.className = 'cad-slider';
    slider.min = String(def.min);
    slider.max = String(def.max);
    slider.step = String(def.step || 1);
    slider.value = String(val);
    slider.dataset.paramKey = key;

    slider.addEventListener('input', () => {
      const next = parseFloat(slider.value);
      state.params[key] = next;
      valNum.textContent = formatParamVal(next, def.step);
      rebuildCurrentRecipe(false);
    });

    row.appendChild(top);
    row.appendChild(slider);
    list.appendChild(row);
  }
}

function formatParamVal(v, step) {
  if (!step || step >= 1) return Math.round(v).toString();
  if (step >= 0.1) return v.toFixed(1);
  return v.toFixed(2);
}

function renderTelemetry() {
  const c = state.analysis?.combined;
  if (!c) return;
  const dot = $('tel-dot');
  dot.classList.toggle('bad', !c.is_watertight);
  $('tel-watertight').textContent = c.is_watertight ? t('tel_watertight') : t('tel_open');
  $('tel-euler').textContent = `χ=${c.euler_characteristic}`;
  $('tel-tris').textContent = `${c.triangle_count.toLocaleString()} ${t('tel_tris')}`;
  $('tel-ms').textContent = `${state.lastBuildMs.toFixed(1)} ms WASM`;
}

function renderTryPane() {
  const c = state.analysis?.combined;
  if (!c) return;

  const sf = c.load.safety_factor;
  $('try-sf').textContent = sf >= 100 ? '99+×' : `${sf.toFixed(2)}×`;
  const stamp = $('try-verdict');
  stamp.textContent = c.load.verdict;
  stamp.className = `verdict-stamp ${c.load.verdict}`;

  $('try-peak').textContent = `${c.load.peak_stress_mpa.toFixed(2)} MPa`;
  $('try-yield').textContent = `${c.load.yield_mpa.toFixed(0)} MPa`;
  const ratio = Math.min(100, (c.load.peak_stress_mpa / Math.max(1, c.load.yield_mpa)) * 100);
  const fill = $('try-stress-fill');
  fill.style.width = `${ratio.toFixed(1)}%`;
  fill.style.background =
    c.load.verdict === 'FAIL'
      ? 'var(--fail)'
      : c.load.verdict === 'WARN'
      ? 'var(--warn)'
      : 'var(--ok)';

  $('try-deflection').textContent = `${c.load.est_deflection_mm.toFixed(2)} mm`;

  // Printability matrix
  const wt = $('aud-watertight');
  wt.textContent = c.is_watertight ? 'PASS' : 'OPEN';
  wt.className = `audit-v ${c.is_watertight ? 'ok' : 'fail'}`;
  $('aud-edges').textContent = `${c.boundary_edges} open · ${c.non_manifold_edges} nm`;

  const st = $('aud-stable');
  st.textContent = c.stability.is_stable ? t('val_stable') : t('val_unstable');
  st.className = `audit-v ${c.stability.is_stable ? 'ok' : 'fail'}`;
  const sign = c.stability.stability_margin_mm >= 0 ? '+' : '';
  $('aud-margin').textContent = `${sign}${c.stability.stability_margin_mm.toFixed(1)} mm margin`;

  const oh = $('aud-overhang');
  oh.textContent = `${c.overhang.overhang_ratio_pct.toFixed(1)}%`;
  oh.className = `audit-v ${c.overhang.needs_supports ? 'warn' : 'ok'}`;
  $('aud-overhang-sub').textContent = `${c.overhang.overhang_area_mm2.toFixed(0)} mm² · ${
    c.overhang.needs_supports ? t('val_supports') : t('val_no_supports')
  }`;

  $('aud-euler').textContent = `χ = ${c.euler_characteristic}`;
  $('aud-area').textContent = `${(c.surface_area_mm2 / 100).toFixed(1)} cm²`;

  $('try-limitations').textContent = c.load.limitations;
}

function renderBuildPane() {
  const c = state.analysis?.combined;
  if (!c) return;
  $('build-mat-tag').textContent = c.material.material_name;
  $('bld-mass').textContent = `${c.material.mass_g.toFixed(1)} g`;
  $('bld-filament').textContent = `${c.material.filament_m.toFixed(2)} m`;
  const mins = Math.round(c.material.est_print_min);
  $('bld-time').textContent = mins >= 60 ? `${Math.floor(mins / 60)}h ${mins % 60}m` : `${mins} min`;
  $('bld-cost').textContent = `$${c.material.est_cost_usd.toFixed(2)}`;

  const tbody = $('bom-body');
  tbody.innerHTML = '';
  const payloadParts = state.payload?.parts || [];
  for (let i = 0; i < state.analysis.parts.length; i++) {
    const ap = state.analysis.parts[i];
    const pp = payloadParts[i];
    const tr = document.createElement('tr');
    const d = ap.dimensions_mm;
    tr.innerHTML = `
      <td><span class="swatch" style="background:${pp?.color || '#E06D3B'}"></span>${escapeHtml(ap.name)}</td>
      <td class="num">${d[0].toFixed(0)}×${d[1].toFixed(0)}×${d[2].toFixed(0)}</td>
      <td class="num">${(ap.volume_mm3 / 1000).toFixed(1)}</td>
      <td class="num">${ap.material.mass_g.toFixed(1)}</td>
    `;
    tbody.appendChild(tr);
  }
}

function syncViewportRailVisibility() {
  const rail = $('viewport-rail');
  if (!rail) return;
  const anyVisible = Array.from(rail.querySelectorAll('.rail-section')).some(
    (el) => !el.classList.contains('hidden')
  );
  rail.classList.toggle('hidden', !anyVisible);
}

function updateMotionRail() {
  const hasMotion = (state.payload?.parts || []).some((p) => !!p.motion);
  $('rail-motion').classList.toggle('hidden', !hasMotion);
  $('rail-explode').classList.toggle('hidden', (state.payload?.parts?.length || 0) <= 1);
  syncViewportRailVisibility();
}

function escapeHtml(s) {
  return String(s).replace(/[&<>"']/g, (c) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  }[c]));
}

// ============================================================================
// Client-Side Verified Exports (.3mf, .stl, .step, .obj, .json)
// ============================================================================
function generateExportBlob(format) {
  const baseName = (state.payload?.name || 'kerf3d_model').replace(/[^a-zA-Z0-9_-]/g, '_');
  if (format === 'json') {
    const jsonText = JSON.stringify(state.analysis, null, 2);
    return {
      filename: `${baseName}_audit.json`,
      blob: new Blob([jsonText], { type: 'application/json' }),
      bytes: jsonText.length,
    };
  }
  let bytes;
  if (state.sourceKind === 'imported' && state.importedBytes) {
    bytes = export_imported_bytes(state.importedFilename, state.importedBytes, format);
  } else {
    bytes = export_recipe_bytes(state.recipeToml, JSON.stringify(state.params), format);
  }
  const mime =
    format === '3mf'
      ? 'application/vnd.ms-package.3dmanufacturing-3dmodel+xml'
      : format === 'stl'
      ? 'application/octet-stream'
      : 'text/plain;charset=utf-8';
  return {
    filename: `${baseName}.${format}`,
    blob: new Blob([bytes], { type: mime }),
    bytes: bytes.length,
  };
}

function triggerExport(format) {
  try {
    const t0 = performance.now();
    const { filename, blob, bytes } = generateExportBlob(format);
    const ms = performance.now() - t0;
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    const st = $('export-status');
    st.className = 'status-msg ok';
    st.textContent = `Exported ${filename} (${bytes.toLocaleString()} B in ${ms.toFixed(1)} ms)`;
    return { filename, bytes };
  } catch (err) {
    const st = $('export-status');
    st.className = 'status-msg error';
    st.textContent = `Export failed: ${err}`;
    throw err;
  }
}

// ============================================================================
// BYOK Multi-Model AI Copilot (OpenAI / Anthropic / Gemini / OpenRouter / Ollama)
// ============================================================================
function loadAiConfig() {
  const provider = localStorage.getItem('kerf3d_ai_provider') || 'openai';
  const def = PROVIDER_DEFAULTS[provider] || PROVIDER_DEFAULTS.openai;
  $('ai-provider').value = provider;
  $('ai-endpoint').value = localStorage.getItem(`kerf3d_ai_ep_${provider}`) || def.endpoint;
  $('ai-model').value = localStorage.getItem(`kerf3d_ai_model_${provider}`) || def.model;
  $('ai-key').value = localStorage.getItem(`kerf3d_ai_key_${provider}`) || '';
  updateAiPill();
}

function saveAiConfig() {
  const provider = $('ai-provider').value;
  try {
    localStorage.setItem('kerf3d_ai_provider', provider);
    localStorage.setItem(`kerf3d_ai_ep_${provider}`, $('ai-endpoint').value.trim());
    localStorage.setItem(`kerf3d_ai_model_${provider}`, $('ai-model').value.trim());
    localStorage.setItem(`kerf3d_ai_key_${provider}`, $('ai-key').value.trim());
  } catch (_) {}
  updateAiPill();
}

function updateAiPill() {
  const provider = $('ai-provider').value;
  const def = PROVIDER_DEFAULTS[provider] || PROVIDER_DEFAULTS.openai;
  const hasKey = !!$('ai-key').value.trim();
  $('ai-provider-pill').textContent = `${def.label} · ${provider === 'ollama' ? 'local' : hasKey ? 'key set' : 'no key'}`;
}

function extractTomlFromLlm(text) {
  const fence = text.match(/```(?:toml)?\s*([\s\S]*?)```/i);
  return (fence ? fence[1] : text).trim();
}

async function runByokGenerate() {
  const prompt = $('ai-prompt').value.trim();
  const status = $('ai-status');
  if (!prompt) {
    status.className = 'status-msg error';
    status.textContent = 'Enter a design prompt first.';
    return;
  }

  saveAiConfig();
  const provider = $('ai-provider').value;
  const endpoint = $('ai-endpoint').value.trim();
  const model = $('ai-model').value.trim();
  const key = $('ai-key').value.trim();

  if (provider !== 'ollama' && !key) {
    $('ai-config-drawer').classList.remove('hidden');
    status.className = 'status-msg error';
    status.textContent = 'Add your provider API key above (stored locally in browser only).';
    return;
  }

  const sysPrompt = llm_system_prompt();
  const userMsg = `Current Kerf3D TOML recipe:\n\`\`\`toml\n${state.recipeToml}\n\`\`\`\n\nUser request: ${prompt}\n\nReturn ONLY the complete valid Kerf3D TOML recipe.`;

  const btn = $('btn-ai-generate');
  btn.disabled = true;
  status.className = 'status-msg';
  status.textContent = `Requesting ${PROVIDER_DEFAULTS[provider]?.label || provider}...`;

  try {
    let rawText = '';
    if (provider === 'anthropic') {
      const res = await fetch(endpoint, {
        method: 'POST',
        headers: {
          'content-type': 'application/json',
          'x-api-key': key,
          'anthropic-version': '2023-06-01',
          'anthropic-dangerous-direct-browser-access': 'true',
        },
        body: JSON.stringify({
          model,
          max_tokens: 2048,
          system: sysPrompt,
          messages: [{ role: 'user', content: userMsg }],
        }),
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data.error?.message || `HTTP ${res.status}`);
      rawText = data.content?.map((c) => c.text || '').join('\n') || '';
    } else if (provider === 'gemini') {
      const sep = endpoint.includes('?') ? '&' : '?';
      const res = await fetch(`${endpoint}${sep}key=${encodeURIComponent(key)}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({
          systemInstruction: { parts: [{ text: sysPrompt }] },
          contents: [{ role: 'user', parts: [{ text: userMsg }] }],
        }),
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data.error?.message || `HTTP ${res.status}`);
      rawText = data.candidates?.[0]?.content?.parts?.map((p) => p.text || '').join('\n') || '';
    } else if (provider === 'ollama') {
      const res = await fetch(endpoint, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({
          model,
          stream: false,
          messages: [
            { role: 'system', content: sysPrompt },
            { role: 'user', content: userMsg },
          ],
        }),
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
      rawText = data.message?.content || '';
    } else {
      // OpenAI / OpenRouter compatible
      const res = await fetch(endpoint, {
        method: 'POST',
        headers: {
          'content-type': 'application/json',
          authorization: `Bearer ${key}`,
        },
        body: JSON.stringify({
          model,
          messages: [
            { role: 'system', content: sysPrompt },
            { role: 'user', content: userMsg },
          ],
        }),
      });
      const data = await res.json();
      if (!res.ok) throw new Error(data.error?.message || `HTTP ${res.status}`);
      rawText = data.choices?.[0]?.message?.content || '';
    }

    const toml = extractTomlFromLlm(rawText);
    applyCustomToml(toml);
    status.className = 'status-msg ok';
    status.textContent = 'Compiled AI recipe cleanly in WASM.';
  } catch (err) {
    status.className = 'status-msg error';
    status.textContent = `AI error: ${err.message || err}`;
  } finally {
    btn.disabled = false;
  }
}

function applyCustomToml(tomlStr) {
  const t0 = performance.now();
  const payload = JSON.parse(build_recipe_toml_json(tomlStr, '{}'));
  const analysis = JSON.parse(
    analyze_recipe_json(tomlStr, JSON.stringify(payload.resolved_params), JSON.stringify(state.simOptions))
  );
  state.lastBuildMs = performance.now() - t0;

  state.sourceKind = 'custom_toml';
  state.recipeToml = tomlStr;
  state.params = { ...payload.resolved_params };
  state.payload = payload;
  state.analysis = analysis;

  state.viewport.loadScene(payload, analysis, true);
  renderPresetStrip();
  renderAllPanels(true);
}

// ============================================================================
// Wire UI Events & Initialize WASM
// ============================================================================
function wireEvents() {
  // Mode buttons
  document.querySelectorAll('.mode-btn').forEach((btn) => {
    btn.addEventListener('click', () => setMode(btn.dataset.mode));
  });

  // Theme & Language
  $('btn-theme').addEventListener('click', () => {
    applyTheme(state.theme === 'dark' ? 'light' : 'dark');
  });
  $('btn-lang').addEventListener('click', () => {
    state.lang = state.lang === 'en' ? 'zh' : 'en';
    applyI18n();
  });

  // File import + Drag & Drop
  $('btn-import').addEventListener('click', () => $('file-import-input').click());
  $('file-import-input').addEventListener('change', (e) => {
    const file = e.target.files?.[0];
    if (file) importMeshFile(file);
    e.target.value = '';
  });

  const stage = $('viewport-stage');
  stage.addEventListener('dragover', (e) => {
    e.preventDefault();
    stage.classList.add('drag-over');
  });
  stage.addEventListener('dragleave', () => stage.classList.remove('drag-over'));
  stage.addEventListener('drop', (e) => {
    e.preventDefault();
    stage.classList.remove('drag-over');
    const file = e.dataTransfer?.files?.[0];
    if (file) importMeshFile(file);
  });

  // Camera presets
  document.querySelectorAll('[data-cam]').forEach((btn) => {
    btn.addEventListener('click', () => state.viewport.setCameraPreset(btn.dataset.cam));
  });

  // DIM & MEASURE & SLICE toggles
  $('btn-dim').addEventListener('click', () => {
    const active = !$('btn-dim').classList.contains('active');
    $('btn-dim').classList.toggle('active', active);
    state.viewport.setShowDims(active);
  });

  $('btn-measure').addEventListener('click', () => {
    const active = !$('btn-measure').classList.contains('active');
    $('btn-measure').classList.toggle('active', active);
    state.viewport.setMeasureMode(active);
    const pill = $('measure-pill');
    pill.classList.toggle('hidden', !active);
    pill.textContent = t('measure_prompt');
  });

  $('btn-slice-toggle').addEventListener('click', () => {
    state.sliceOpen = !state.sliceOpen;
    $('btn-slice-toggle').classList.toggle('active', state.sliceOpen);
    $('rail-slice').classList.toggle('hidden', !state.sliceOpen);
    if (!state.sliceOpen) {
      state.sliceAxis = 0;
      document.querySelectorAll('.slice-axis').forEach((b) => b.classList.toggle('active', b.dataset.axis === '0'));
      state.viewport.setClip(0, state.sliceFrac);
    }
    syncViewportRailVisibility();
  });

  document.querySelectorAll('.slice-axis').forEach((btn) => {
    btn.addEventListener('click', () => {
      state.sliceAxis = parseInt(btn.dataset.axis, 10);
      document.querySelectorAll('.slice-axis').forEach((b) => b.classList.toggle('active', b === btn));
      state.viewport.setClip(state.sliceAxis, state.sliceFrac);
    });
  });

  $('slider-slice').addEventListener('input', (e) => {
    const pct = parseInt(e.target.value, 10);
    state.sliceFrac = pct / 100;
    $('val-slice').textContent = `${pct}%`;
    state.viewport.setClip(state.sliceAxis, state.sliceFrac);
  });

  // Explode slider
  $('slider-explode').addEventListener('input', (e) => {
    const pct = parseInt(e.target.value, 10);
    state.explode = pct / 100;
    $('val-explode').textContent = `${pct}%`;
    state.viewport.setExplode(state.explode);
  });

  // TRY Heatmap & Motion rail
  document.querySelectorAll('.heat-btn').forEach((btn) => {
    btn.addEventListener('click', () => setHeatMode(btn.dataset.heat));
  });

  $('btn-motion-play').addEventListener('click', () => {
    const playing = !state.viewport.motionPlaying;
    state.viewport.setMotionPlaying(playing);
    $('btn-motion-play').classList.toggle('active', playing);
    $('btn-motion-play').textContent = playing ? t('motion_pause') : t('motion_play');
  });

  $('slider-motion').addEventListener('input', (e) => {
    state.viewport.setMotionPlaying(false);
    $('btn-motion-play').classList.remove('active');
    $('btn-motion-play').textContent = t('motion_play');
    state.viewport.setMotionPhase(parseInt(e.target.value, 10) / 100);
  });

  // Reset Params
  $('btn-reset-params').addEventListener('click', () => {
    if (state.sourceKind === 'preset') {
      selectPreset(state.presetId, {}, false);
    }
  });

  // TOML editor toggle & apply
  $('btn-toml-toggle').addEventListener('click', () => {
    const drawer = $('toml-drawer');
    const hidden = drawer.classList.toggle('hidden');
    $('btn-toml-toggle').textContent = hidden ? 'Expand' : 'Collapse';
  });

  $('btn-apply-toml').addEventListener('click', () => {
    const st = $('toml-status');
    try {
      applyCustomToml($('toml-editor').value);
      st.className = 'status-msg ok';
      st.textContent = 'Applied OK';
    } catch (err) {
      st.className = 'status-msg error';
      st.textContent = String(err);
    }
  });

  // BYOK AI Copilot
  $('btn-ai-toggle').addEventListener('click', () => {
    $('ai-config-drawer').classList.toggle('hidden');
  });
  $('ai-provider').addEventListener('change', () => {
    const p = $('ai-provider').value;
    const def = PROVIDER_DEFAULTS[p] || PROVIDER_DEFAULTS.openai;
    $('ai-endpoint').value = localStorage.getItem(`kerf3d_ai_ep_${p}`) || def.endpoint;
    $('ai-model').value = localStorage.getItem(`kerf3d_ai_model_${p}`) || def.model;
    $('ai-key').value = localStorage.getItem(`kerf3d_ai_key_${p}`) || '';
    saveAiConfig();
  });
  for (const id of ['ai-endpoint', 'ai-model', 'ai-key']) {
    $(id).addEventListener('change', saveAiConfig);
  }
  $('btn-ai-generate').addEventListener('click', runByokGenerate);

  // TRY Mode simulation controls
  document.querySelectorAll('#material-chips .chip-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      state.simOptions.material = btn.dataset.mat;
      document.querySelectorAll('#material-chips .chip-btn').forEach((b) => b.classList.toggle('active', b === btn));
      reanalyzeOnly();
    });
  });

  $('slider-load-kg').addEventListener('input', (e) => {
    const kg = parseFloat(e.target.value);
    state.simOptions.load_kg = kg;
    $('val-load-kg').textContent = kg.toFixed(1);
    reanalyzeOnly();
  });

  document.querySelectorAll('#axis-chips .chip-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      state.simOptions.load_axis = btn.dataset.loadAxis;
      document.querySelectorAll('#axis-chips .chip-btn').forEach((b) => b.classList.toggle('active', b === btn));
      reanalyzeOnly();
    });
  });

  $('slider-overhang-deg').addEventListener('input', (e) => {
    const deg = parseFloat(e.target.value);
    state.simOptions.overhang_deg = deg;
    $('val-overhang-deg').textContent = deg.toFixed(0);
    reanalyzeOnly();
  });

  // BUILD Mode exports
  document.querySelectorAll('[data-export]').forEach((btn) => {
    btn.addEventListener('click', () => triggerExport(btn.dataset.export));
  });
}

async function boot() {
  state.viewport = new CadViewport($('gl-canvas'), $('hud-canvas'), (pts) => {
    const pill = $('measure-pill');
    if (pts.length === 1) {
      pill.textContent = `P1 (${pts[0][0].toFixed(1)}, ${pts[0][1].toFixed(1)}, ${pts[0][2].toFixed(1)}) → click P2`;
    } else if (pts.length === 2) {
      const dx = Math.abs(pts[1][0] - pts[0][0]);
      const dy = Math.abs(pts[1][1] - pts[0][1]);
      const dz = Math.abs(pts[1][2] - pts[0][2]);
      const d = Math.hypot(dx, dy, dz);
      pill.textContent = `Δ ${d.toFixed(2)} mm (X ${dx.toFixed(1)} · Y ${dy.toFixed(1)} · Z ${dz.toFixed(1)})`;
    }
  });

  wireEvents();
  loadAiConfig();

  const savedTheme = localStorage.getItem('kerf3d_theme');
  if (savedTheme === 'dark' || savedTheme === 'light') {
    applyTheme(savedTheme);
  }

  await initWasm();
  state.presets = JSON.parse(list_presets_json());
  state.ready = true;
  applyI18n();
  selectPreset('planetary-gear', {}, true);

  // Clean scriptable API for automated headless QA & visual capture
  window.__kerfStudio = {
    isReady: () => state.ready,
    getState: () => ({
      presetId: state.presetId,
      mode: state.mode,
      theme: state.theme,
      lang: state.lang,
      heatMode: state.heatMode,
      partCount: state.payload?.parts?.length || 0,
      triangles: state.analysis?.combined?.triangle_count || 0,
      watertight: state.analysis?.combined?.is_watertight || false,
      peakStress: state.analysis?.combined?.load?.peak_stress_mpa || 0,
      safetyFactor: state.analysis?.combined?.load?.safety_factor || 0,
    }),
    selectPreset: (id, overrides = {}) => selectPreset(id, overrides, true),
    setParam: (key, val) => {
      state.params[key] = val;
      rebuildCurrentRecipe(false);
      renderParamSliders();
    },
    setMode: (m) => setMode(m),
    setTheme: (th) => applyTheme(th),
    setLang: (l) => {
      state.lang = l;
      applyI18n();
    },
    setHeatMode: (hm) => setHeatMode(hm),
    setLoad: (kg, material, axis) => {
      if (kg !== undefined) {
        state.simOptions.load_kg = kg;
        $('slider-load-kg').value = String(kg);
        $('val-load-kg').textContent = kg.toFixed(1);
      }
      if (material) {
        state.simOptions.material = material;
        document.querySelectorAll('#material-chips .chip-btn').forEach((b) =>
          b.classList.toggle('active', b.dataset.mat === material)
        );
      }
      if (axis) {
        state.simOptions.load_axis = axis;
        document.querySelectorAll('#axis-chips .chip-btn').forEach((b) =>
          b.classList.toggle('active', b.dataset.loadAxis === axis)
        );
      }
      reanalyzeOnly();
    },
    setExplode: (f) => {
      state.explode = f;
      const pct = Math.round(f * 100);
      $('slider-explode').value = String(pct);
      $('val-explode').textContent = `${pct}%`;
      state.viewport.setExplode(f);
      state.viewport.renderFrame();
    },
    setSlice: (axis, frac) => {
      state.sliceOpen = axis > 0;
      state.sliceAxis = axis;
      state.sliceFrac = frac;
      $('btn-slice-toggle').classList.toggle('active', state.sliceOpen);
      $('rail-slice').classList.toggle('hidden', !state.sliceOpen);
      document.querySelectorAll('.slice-axis').forEach((b) => b.classList.toggle('active', parseInt(b.dataset.axis, 10) === axis));
      $('slider-slice').value = String(Math.round(frac * 100));
      $('val-slice').textContent = `${Math.round(frac * 100)}%`;
      state.viewport.setClip(axis, frac);
      syncViewportRailVisibility();
      state.viewport.renderFrame();
    },
    setMotionPhase: (phase) => {
      state.viewport.setMotionPlaying(false);
      state.viewport.setMotionPhase(phase);
      $('slider-motion').value = String(Math.round((phase % 1) * 100));
      state.viewport.renderFrame();
    },
    setCamera: (az, el, distScale = null) => {
      state.viewport.setCameraOrbit(az, el, distScale);
      state.viewport.renderFrame();
    },
    setShowDims: (v) => {
      $('btn-dim').classList.toggle('active', v);
      state.viewport.setShowDims(v);
      state.viewport.renderFrame();
    },
    testExportBytes: (fmt) => {
      const { filename, bytes } = generateExportBlob(fmt);
      return { filename, bytes };
    },
  };
}

boot().catch((err) => {
  console.error('Kerf3D boot failed:', err);
  $('model-title').textContent = 'WASM Init Failed';
  $('model-note').textContent = String(err);
});
