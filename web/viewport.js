// ============================================================================
// Kerf3D Studio — Pure WebGL2 Z-Up CAD Viewport + 2D Engineering HUD
// Zero external dependencies (no Three.js bloat)
// ============================================================================

const MESH_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNorm;
layout(location = 2) in float aStress;
layout(location = 3) in float aOverhang;

uniform mat4 uProj;
uniform mat4 uView;
uniform mat4 uModel;
uniform mat3 uNormalMat;

out vec3 vWorldPos;
out vec3 vWorldNorm;
out float vStress;
out float vOverhang;

void main() {
  vec4 wp = uModel * vec4(aPos, 1.0);
  vWorldPos = wp.xyz;
  vWorldNorm = normalize(uNormalMat * aNorm);
  vStress = aStress;
  vOverhang = aOverhang;
  gl_Position = uProj * uView * wp;
}
`;

const MESH_FS = `#version 300 es
precision highp float;

in vec3 vWorldPos;
in vec3 vWorldNorm;
in float vStress;
in float vOverhang;

uniform vec3 uBaseColor;
uniform vec3 uCamPos;
uniform int uHeatMode; // 0 = solid, 1 = stress, 2 = overhang
uniform int uClipAxis; // 0 = off, 1 = X, 2 = Y, 3 = Z
uniform float uClipPos;
uniform float uDarkMode;

out vec4 fragColor;

vec3 thermalRamp(float t) {
  float x = clamp(t, 0.0, 1.0);
  vec3 c0 = vec3(0.165, 0.435, 0.498); // #2A6F7F cool slate-teal
  vec3 c1 = vec3(0.231, 0.663, 0.612); // #3BA99C cyan-jade
  vec3 c2 = vec3(0.910, 0.714, 0.243); // #E8B63E drafting gold
  vec3 c3 = vec3(0.941, 0.392, 0.137); // #F06423 signal orange
  vec3 c4 = vec3(0.851, 0.118, 0.165); // #D91E2A vermilion peak
  if (x < 0.30) return mix(c0, c1, x / 0.30);
  if (x < 0.56) return mix(c1, c2, (x - 0.30) / 0.26);
  if (x < 0.80) return mix(c2, c3, (x - 0.56) / 0.24);
  return mix(c3, c4, (x - 0.80) / 0.20);
}

void main() {
  float clipDist = -1.0;
  if (uClipAxis == 1) clipDist = vWorldPos.x - uClipPos;
  else if (uClipAxis == 2) clipDist = vWorldPos.y - uClipPos;
  else if (uClipAxis == 3) clipDist = vWorldPos.z - uClipPos;

  if (uClipAxis > 0 && clipDist > 0.0) {
    discard;
  }

  // Interior exposed by cross-section slicer: crisp hatched architectural section cut
  if (!gl_FrontFacing) {
    float stripe = step(0.5, fract((vWorldPos.x + vWorldPos.y + vWorldPos.z) * 0.28));
    vec3 cutA = mix(vec3(0.91, 0.30, 0.12), vec3(1.00, 0.36, 0.16), uDarkMode);
    vec3 cutB = cutA * 0.78;
    fragColor = vec4(mix(cutB, cutA, stripe), 1.0);
    return;
  }

  vec3 N = normalize(vWorldNorm);
  vec3 V = normalize(uCamPos - vWorldPos);

  vec3 albedo = uBaseColor;
  if (uHeatMode == 1) {
    albedo = thermalRamp(vStress);
  } else if (uHeatMode == 2) {
    if (vOverhang > 0.5) {
      float hatch = step(0.45, fract((vWorldPos.x + vWorldPos.y + vWorldPos.z) * 0.35));
      albedo = mix(vec3(0.82, 0.19, 0.08), vec3(0.98, 0.35, 0.14), hatch);
    } else {
      albedo = mix(vec3(0.76, 0.75, 0.72), vec3(0.28, 0.31, 0.36), uDarkMode);
    }
  }

  // Three-point studio + hemisphere lighting tuned for precision CAD readability
  vec3 Lkey  = normalize(vec3(0.58, -0.64, 0.84));
  vec3 Lfill = normalize(vec3(-0.78, 0.44, 0.38));
  vec3 Lrim  = normalize(vec3(-0.22, 0.86, 0.36));

  float diffKey  = max(dot(N, Lkey), 0.0);
  float diffFill = max(dot(N, Lfill), 0.0);
  float diffRim  = max(dot(N, Lrim), 0.0);

  // Subtle satin Blinn-Phong specular
  vec3 H = normalize(Lkey + V);
  float spec = pow(max(dot(N, H), 0.0), 42.0) * mix(0.22, 0.30, uDarkMode);
  float fresnel = pow(1.0 - max(dot(N, V), 0.0), 3.0) * mix(0.08, 0.18, uDarkMode);

  // Hemisphere ambient (warm sky / drafting bed bounce)
  float hemi = 0.5 + 0.5 * N.z;
  vec3 skyCol = mix(vec3(0.96, 0.95, 0.92), vec3(0.32, 0.36, 0.44), uDarkMode);
  vec3 gndCol = mix(vec3(0.68, 0.65, 0.60), vec3(0.14, 0.16, 0.20), uDarkMode);
  vec3 ambient = mix(gndCol, skyCol, hemi) * mix(0.44, 0.46, uDarkMode);

  vec3 keyTint  = vec3(1.00, 0.98, 0.94) * diffKey * mix(0.68, 0.78, uDarkMode);
  vec3 fillTint = vec3(0.84, 0.90, 1.00) * diffFill * mix(0.22, 0.28, uDarkMode);
  vec3 rimTint  = vec3(0.95, 0.97, 1.00) * (diffRim * 0.14 + fresnel);

  vec3 color = albedo * (ambient + keyTint + fillTint) + vec3(spec) + rimTint * mix(0.35, 0.55, uDarkMode);

  // Crisp highlight band along active cross-section cut edge
  if (uClipAxis > 0 && abs(clipDist) < 0.75) {
    color = mix(vec3(1.0, 0.36, 0.16), color, abs(clipDist) / 0.75);
  }

  // Subtle sRGB gamma lift for clean studio contrast
  color = pow(clamp(color, 0.0, 1.0), vec3(0.95));
  fragColor = vec4(color, 1.0);
}
`;

const LINE_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec4 aColor;

uniform mat4 uProj;
uniform mat4 uView;

out vec4 vColor;
out vec3 vWorldPos;

void main() {
  vColor = aColor;
  vWorldPos = aPos;
  gl_Position = uProj * uView * vec4(aPos, 1.0);
}
`;

const LINE_FS = `#version 300 es
precision highp float;
in vec4 vColor;
in vec3 vWorldPos;
uniform float uFadeRadius;
out vec4 fragColor;

void main() {
  float d = length(vWorldPos.xy);
  float fade = uFadeRadius > 0.0 ? clamp(1.0 - smoothstep(uFadeRadius * 0.48, uFadeRadius, d), 0.0, 1.0) : 1.0;
  fragColor = vec4(vColor.rgb, vColor.a * fade);
}
`;

const SHADOW_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec2 aQuad;
uniform mat4 uProj;
uniform mat4 uView;
uniform vec2 uCenter;
uniform vec2 uRadius;
out vec2 vUv;
void main() {
  vUv = aQuad;
  vec3 wp = vec3(uCenter.x + aQuad.x * uRadius.x, uCenter.y + aQuad.y * uRadius.y, -0.08);
  gl_Position = uProj * uView * vec4(wp, 1.0);
}
`;

const SHADOW_FS = `#version 300 es
precision highp float;
in vec2 vUv;
uniform float uAlpha;
out vec4 fragColor;
void main() {
  float r = length(vUv);
  float a = smoothstep(1.0, 0.15, r) * uAlpha;
  fragColor = vec4(0.05, 0.06, 0.08, a);
}
`;

// ============================================================================
// Minimal Column-Major Mat4 / Vec3 Helpers
// ============================================================================
function mat4Identity() {
  const m = new Float32Array(16);
  m[0] = m[5] = m[10] = m[15] = 1;
  return m;
}

function mat4Multiply(a, b) {
  const out = new Float32Array(16);
  for (let c = 0; c < 4; c++) {
    for (let r = 0; r < 4; r++) {
      out[c * 4 + r] =
        a[0 * 4 + r] * b[c * 4 + 0] +
        a[1 * 4 + r] * b[c * 4 + 1] +
        a[2 * 4 + r] * b[c * 4 + 2] +
        a[3 * 4 + r] * b[c * 4 + 3];
    }
  }
  return out;
}

function mat4Translate(x, y, z) {
  const m = mat4Identity();
  m[12] = x;
  m[13] = y;
  m[14] = z;
  return m;
}

function mat4RotateAxis(axis, rad) {
  let [x, y, z] = axis;
  const len = Math.hypot(x, y, z) || 1;
  x /= len; y /= len; z /= len;
  const s = Math.sin(rad);
  const c = Math.cos(rad);
  const t = 1 - c;
  const m = mat4Identity();
  m[0] = x * x * t + c;     m[4] = x * y * t - z * s; m[8]  = x * z * t + y * s;
  m[1] = y * x * t + z * s; m[5] = y * y * t + c;     m[9]  = y * z * t - x * s;
  m[2] = z * x * t - y * s; m[6] = z * y * t + x * s; m[10] = z * z * t + c;
  return m;
}

function mat4Perspective(fovyRad, aspect, near, far) {
  const f = 1.0 / Math.tan(fovyRad * 0.5);
  const nf = 1.0 / (near - far);
  const out = new Float32Array(16);
  out[0] = f / aspect;
  out[5] = f;
  out[10] = (far + near) * nf;
  out[11] = -1;
  out[14] = 2 * far * near * nf;
  return out;
}

function mat4LookAt(eye, target, up) {
  let zx = eye[0] - target[0], zy = eye[1] - target[1], zz = eye[2] - target[2];
  let len = Math.hypot(zx, zy, zz) || 1;
  zx /= len; zy /= len; zz /= len;

  let xx = up[1] * zz - up[2] * zy;
  let xy = up[2] * zx - up[0] * zz;
  let xz = up[0] * zy - up[1] * zx;
  len = Math.hypot(xx, xy, xz);
  if (len < 1e-6) {
    xx = 1; xy = 0; xz = 0;
  } else {
    xx /= len; xy /= len; xz /= len;
  }

  const yx = zy * xz - zz * xy;
  const yy = zz * xx - zx * xz;
  const yz = zx * xy - zy * xx;

  const out = new Float32Array(16);
  out[0] = xx; out[4] = xy; out[8]  = xz; out[12] = -(xx * eye[0] + xy * eye[1] + xz * eye[2]);
  out[1] = yx; out[5] = yy; out[9]  = yz; out[13] = -(yx * eye[0] + yy * eye[1] + yz * eye[2]);
  out[2] = zx; out[6] = zy; out[10] = zz; out[14] = -(zx * eye[0] + zy * eye[1] + zz * eye[2]);
  out[3] = 0;  out[7] = 0;  out[11] = 0;  out[15] = 1;
  return out;
}

function mat3NormalFromMat4(m) {
  // For rigid transforms (rotations + translations), upper-left 3x3 is exact normal matrix
  return new Float32Array([
    m[0], m[1], m[2],
    m[4], m[5], m[6],
    m[8], m[9], m[10],
  ]);
}

function transformPoint(m, p) {
  return [
    m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
    m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
    m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
  ];
}

function projectToScreen(vp, p, w, h) {
  const x = vp[0] * p[0] + vp[4] * p[1] + vp[8] * p[2] + vp[12];
  const y = vp[1] * p[0] + vp[5] * p[1] + vp[9] * p[2] + vp[13];
  const z = vp[2] * p[0] + vp[6] * p[1] + vp[10] * p[2] + vp[14];
  const cw = vp[3] * p[0] + vp[7] * p[1] + vp[11] * p[2] + vp[15];
  if (cw <= 1e-5) return null;
  const ndcX = x / cw;
  const ndcY = y / cw;
  return {
    x: (ndcX * 0.5 + 0.5) * w,
    y: (1.0 - (ndcY * 0.5 + 0.5)) * h,
    z: z / cw,
  };
}

function hexToRgb(hex) {
  const clean = (hex || '#E06D3B').replace('#', '');
  const n = parseInt(clean.length === 6 ? clean : 'E06D3B', 16);
  return [((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255];
}

function compileShader(gl, type, src) {
  const sh = gl.createShader(type);
  gl.shaderSource(sh, src);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
    throw new Error('Shader compile error: ' + gl.getShaderInfoLog(sh));
  }
  return sh;
}

function linkProgram(gl, vsSrc, fsSrc) {
  const prog = gl.createProgram();
  gl.attachShader(prog, compileShader(gl, gl.VERTEX_SHADER, vsSrc));
  gl.attachShader(prog, compileShader(gl, gl.FRAGMENT_SHADER, fsSrc));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    throw new Error('Program link error: ' + gl.getProgramInfoLog(prog));
  }
  return prog;
}

export class CadViewport {
  constructor(glCanvas, hudCanvas, onMeasureUpdate) {
    this.glCanvas = glCanvas;
    this.hudCanvas = hudCanvas;
    this.hudCtx = hudCanvas.getContext('2d');
    this.onMeasureUpdate = onMeasureUpdate;

    const gl = glCanvas.getContext('webgl2', {
      antialias: true,
      alpha: false,
      preserveDrawingBuffer: true,
    });
    if (!gl) {
      throw new Error('WebGL2 is required for Kerf3D Studio');
    }
    this.gl = gl;

    this.meshProg = linkProgram(gl, MESH_VS, MESH_FS);
    this.lineProg = linkProgram(gl, LINE_VS, LINE_FS);
    this.shadowProg = linkProgram(gl, SHADOW_VS, SHADOW_FS);

    this.meshLoc = {
      uProj: gl.getUniformLocation(this.meshProg, 'uProj'),
      uView: gl.getUniformLocation(this.meshProg, 'uView'),
      uModel: gl.getUniformLocation(this.meshProg, 'uModel'),
      uNormalMat: gl.getUniformLocation(this.meshProg, 'uNormalMat'),
      uBaseColor: gl.getUniformLocation(this.meshProg, 'uBaseColor'),
      uCamPos: gl.getUniformLocation(this.meshProg, 'uCamPos'),
      uHeatMode: gl.getUniformLocation(this.meshProg, 'uHeatMode'),
      uClipAxis: gl.getUniformLocation(this.meshProg, 'uClipAxis'),
      uClipPos: gl.getUniformLocation(this.meshProg, 'uClipPos'),
      uDarkMode: gl.getUniformLocation(this.meshProg, 'uDarkMode'),
    };
    this.lineLoc = {
      uProj: gl.getUniformLocation(this.lineProg, 'uProj'),
      uView: gl.getUniformLocation(this.lineProg, 'uView'),
      uFadeRadius: gl.getUniformLocation(this.lineProg, 'uFadeRadius'),
    };
    this.shadowLoc = {
      uProj: gl.getUniformLocation(this.shadowProg, 'uProj'),
      uView: gl.getUniformLocation(this.shadowProg, 'uView'),
      uCenter: gl.getUniformLocation(this.shadowProg, 'uCenter'),
      uRadius: gl.getUniformLocation(this.shadowProg, 'uRadius'),
      uAlpha: gl.getUniformLocation(this.shadowProg, 'uAlpha'),
    };

    // Scene & visual state
    this.parts = [];
    this.sceneBounds = { min: [-30, -30, 0], max: [30, 30, 30], center: [0, 0, 15], radius: 45 };
    this.darkMode = false;
    this.heatMode = 0; // 0 solid, 1 stress, 2 overhang
    this.clipAxis = 0; // 0 off, 1 X, 2 Y, 3 Z
    this.clipFrac = 0.52;
    this.explode = 0.0;
    this.motionPhase = 0.0;
    this.motionPlaying = false;
    this.showDims = true;
    this.measureMode = false;
    this.measurePts = [];
    this.loadInfo = null; // { loadKg, loadAxis }

    // Z-up Spherical Orbit Camera
    this.azimuth = -0.68;
    this.elevation = 0.48;
    this.distance = 170;
    this.target = [0, 0, 20];
    this.lastVP = mat4Identity();
    this.lastEye = [100, -100, 80];

    this._initShadowQuad();
    this._rebuildGrid();
    this._bindPointerControls();
    this.resize();
    this._startLoop();
  }

  _initShadowQuad() {
    const gl = this.gl;
    this.shadowVao = gl.createVertexArray();
    gl.bindVertexArray(this.shadowVao);
    const buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(
      gl.ARRAY_BUFFER,
      new Float32Array([-1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, 1]),
      gl.STATIC_DRAW
    );
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  _rebuildGrid() {
    const gl = this.gl;
    if (this.gridVao) gl.deleteVertexArray(this.gridVao);
    if (this.gridBuf) gl.deleteBuffer(this.gridBuf);

    const data = [];
    const extent = 220;
    const step = 10;
    const minor = this.darkMode ? [0.24, 0.27, 0.34, 0.38] : [0.64, 0.61, 0.56, 0.42];
    const major = this.darkMode ? [0.36, 0.40, 0.48, 0.65] : [0.46, 0.43, 0.38, 0.58];

    const pushLine = (x0, y0, z0, x1, y1, z1, col) => {
      data.push(x0, y0, z0, ...col, x1, y1, z1, ...col);
    };

    for (let v = -extent; v <= extent; v += step) {
      if (v === 0) continue;
      const col = v % 50 === 0 ? major : minor;
      pushLine(v, -extent, -0.02, v, extent, -0.02, col);
      pushLine(-extent, v, -0.02, extent, v, -0.02, col);
    }
    // Primary axes: X vermilion, Y emerald, Z cobalt
    pushLine(-extent, 0, 0.0, extent, 0, 0.0, [0.91, 0.30, 0.12, 0.85]);
    pushLine(0, -extent, 0.0, 0, extent, 0.0, [0.16, 0.68, 0.48, 0.85]);
    pushLine(0, 0, 0.0, 0, 0, 48.0, [0.22, 0.48, 0.90, 0.90]);

    this.gridVertCount = data.length / 7;
    this.gridVao = gl.createVertexArray();
    gl.bindVertexArray(this.gridVao);
    this.gridBuf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.gridBuf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(data), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 28, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 28, 12);
    gl.bindVertexArray(null);
  }

  setTheme(isDark) {
    this.darkMode = isDark;
    this._rebuildGrid();
  }

  setHeatMode(modeName) {
    this.heatMode = modeName === 'stress' ? 1 : modeName === 'overhang' ? 2 : 0;
  }

  setClip(axis, frac) {
    this.clipAxis = axis;
    this.clipFrac = frac;
  }

  setExplode(frac) {
    this.explode = Math.max(0, Math.min(1, frac));
  }

  setShowDims(v) {
    this.showDims = v;
  }

  setMeasureMode(v) {
    this.measureMode = v;
    if (!v) this.measurePts = [];
  }

  setMotionPlaying(v) {
    this.motionPlaying = v;
  }

  setMotionPhase(frac) {
    this.motionPhase = frac;
  }

  setLoadInfo(info) {
    this.loadInfo = info;
  }

  setCameraPreset(preset) {
    const c = this.sceneBounds.center;
    const r = Math.max(this.sceneBounds.radius, 25);
    this.target = [c[0], c[1], c[2]];
    this.distance = r * 3.0;
    if (preset === 'top') {
      this.azimuth = -Math.PI / 2;
      this.elevation = 1.48;
    } else if (preset === 'front') {
      this.azimuth = -Math.PI / 2;
      this.elevation = 0.08;
    } else if (preset === 'right') {
      this.azimuth = 0.02;
      this.elevation = 0.08;
    } else {
      // iso / reset
      this.azimuth = -0.68;
      this.elevation = 0.46;
    }
  }

  setCameraOrbit(azimuth, elevation, distanceScale = null) {
    this.azimuth = azimuth;
    this.elevation = Math.max(-1.45, Math.min(1.52, elevation));
    if (distanceScale !== null) {
      this.distance = Math.max(this.sceneBounds.radius, 25) * distanceScale;
    }
  }

  loadScene(payload, analysis, fitCamera = true) {
    const gl = this.gl;
    for (const p of this.parts) {
      gl.deleteVertexArray(p.vao);
      gl.deleteBuffer(p.posBuf);
      gl.deleteBuffer(p.normBuf);
      gl.deleteBuffer(p.stressBuf);
      gl.deleteBuffer(p.overhangBuf);
    }
    this.parts = [];
    this.measurePts = [];

    const bmin = payload.bbox_min;
    const bmax = payload.bbox_max;
    const cx = (bmin[0] + bmax[0]) * 0.5;
    const cy = (bmin[1] + bmax[1]) * 0.5;
    const cz = (bmin[2] + bmax[2]) * 0.5;
    const dx = bmax[0] - bmin[0];
    const dy = bmax[1] - bmin[1];
    const dz = bmax[2] - bmin[2];
    const radius = Math.max(Math.hypot(dx, dy, dz) * 0.5, 18);
    this.sceneBounds = {
      min: bmin,
      max: bmax,
      center: [cx, cy, cz],
      dims: [dx, dy, dz],
      radius,
    };

    const auditById = new Map();
    if (analysis && analysis.parts) {
      for (const ap of analysis.parts) auditById.set(ap.id, ap);
    }

    for (let idx = 0; idx < payload.parts.length; idx++) {
      const part = payload.parts[idx];
      const vertCount = part.positions.length / 3;
      const positions = new Float32Array(part.positions);
      const normals = new Float32Array(part.normals);
      const stressArr = new Float32Array(vertCount);
      const overhangArr = new Float32Array(vertCount);

      const ap = auditById.get(part.id);
      if (ap) {
        this._fillPartAuditBuffers(part, ap, stressArr, overhangArr);
      }

      const vao = gl.createVertexArray();
      gl.bindVertexArray(vao);

      const posBuf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, posBuf);
      gl.bufferData(gl.ARRAY_BUFFER, positions, gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);

      const normBuf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, normBuf);
      gl.bufferData(gl.ARRAY_BUFFER, normals, gl.STATIC_DRAW);
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 0, 0);

      const stressBuf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, stressBuf);
      gl.bufferData(gl.ARRAY_BUFFER, stressArr, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(2);
      gl.vertexAttribPointer(2, 1, gl.FLOAT, false, 0, 0);

      const overhangBuf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, overhangBuf);
      gl.bufferData(gl.ARRAY_BUFFER, overhangArr, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(3);
      gl.vertexAttribPointer(3, 1, gl.FLOAT, false, 0, 0);

      gl.bindVertexArray(null);

      const pc = [
        (part.bbox_min[0] + part.bbox_max[0]) * 0.5,
        (part.bbox_min[1] + part.bbox_max[1]) * 0.5,
        (part.bbox_min[2] + part.bbox_max[2]) * 0.5,
      ];
      this.parts.push({
        id: part.id,
        name: part.name,
        index: idx,
        color: hexToRgb(part.color),
        motion: part.motion,
        origVertexIndices: part.orig_vertex_indices || [],
        positions,
        vertCount,
        center: pc,
        vao,
        posBuf,
        normBuf,
        stressBuf,
        overhangBuf,
      });
    }

    if (fitCamera) {
      this.setCameraPreset('iso');
    }
  }

  updateAnalysis(analysis) {
    if (!analysis || !analysis.parts) return;
    const gl = this.gl;
    const auditById = new Map();
    for (const ap of analysis.parts) auditById.set(ap.id, ap);

    for (const p of this.parts) {
      const ap = auditById.get(p.id);
      if (!ap) continue;
      const stressArr = new Float32Array(p.vertCount);
      const overhangArr = new Float32Array(p.vertCount);
      this._fillPartAuditBuffers(
        { orig_vertex_indices: p.origVertexIndices },
        ap,
        stressArr,
        overhangArr
      );
      gl.bindBuffer(gl.ARRAY_BUFFER, p.stressBuf);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, stressArr);
      gl.bindBuffer(gl.ARRAY_BUFFER, p.overhangBuf);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, overhangArr);
    }
  }

  _fillPartAuditBuffers(part, ap, stressArr, overhangArr) {
    const vStress = ap.load && ap.load.vertex_stress ? ap.load.vertex_stress : [];
    const orig = part.orig_vertex_indices || [];
    for (let i = 0; i < stressArr.length; i++) {
      const oi = orig[i];
      stressArr[i] = oi !== undefined && oi < vStress.length ? vStress[oi] : 0.0;
    }
    const ohSet = new Set(ap.overhang && ap.overhang.overhang_face_indices ? ap.overhang.overhang_face_indices : []);
    for (let i = 0; i < overhangArr.length; i++) {
      overhangArr[i] = ohSet.has(Math.floor(i / 3)) ? 1.0 : 0.0;
    }
  }

  _computePartModelMatrix(part) {
    let m = mat4Identity();

    // 1. Articulation motion from Rust metadata
    if (part.motion) {
      const mo = part.motion;
      if (mo.type === 'spin') {
        const ang = this.motionPhase * Math.PI * 2.0 * (mo.gear_ratio || 1.0);
        const t1 = mat4Translate(mo.pivot[0], mo.pivot[1], mo.pivot[2]);
        const r = mat4RotateAxis(mo.axis, ang);
        const t0 = mat4Translate(-mo.pivot[0], -mo.pivot[1], -mo.pivot[2]);
        m = mat4Multiply(t1, mat4Multiply(r, t0));
      } else if (mo.type === 'hinge') {
        const wave = 0.5 - 0.5 * Math.cos(this.motionPhase * Math.PI * 2.0);
        const deg = mo.min_deg + (mo.max_deg - mo.min_deg) * wave;
        const t1 = mat4Translate(mo.pivot[0], mo.pivot[1], mo.pivot[2]);
        const r = mat4RotateAxis(mo.axis, (deg * Math.PI) / 180.0);
        const t0 = mat4Translate(-mo.pivot[0], -mo.pivot[1], -mo.pivot[2]);
        m = mat4Multiply(t1, mat4Multiply(r, t0));
      } else if (mo.type === 'slide') {
        const wave = 0.5 - 0.5 * Math.cos(this.motionPhase * Math.PI * 2.0);
        const d = (mo.travel_mm || 10) * wave;
        m = mat4Translate(mo.axis[0] * d, mo.axis[1] * d, mo.axis[2] * d);
      }
    }

    // 2. Exploded assembly offset for multi-part scenes
    if (this.explode > 0.001 && this.parts.length > 1) {
      const sc = this.sceneBounds.center;
      const spread = this.sceneBounds.radius * 0.58 * this.explode;
      let ex = 0, ey = 0, ez = 0;

      if (part.id === 'sun_gear') {
        ez = spread * 1.15;
      } else if (part.id.startsWith('planet_')) {
        ez = spread * 0.56;
      } else if (part.id === 'ring_gear') {
        ez = 0;
      } else if (part.id === 'lid') {
        ez = spread * 0.72;
      } else if (part.id === 'hinge_pin') {
        ex = spread * 0.95;
        ez = spread * 0.22;
      } else if (part.index > 0) {
        const vx = part.center[0] - sc[0];
        const vy = part.center[1] - sc[1];
        const vz = part.center[2] - sc[2];
        const vl = Math.hypot(vx, vy, vz);
        if (vl > 1) {
          ex = (vx / vl) * spread * 0.6;
          ey = (vy / vl) * spread * 0.6;
          ez = Math.max(0, (vz / vl) * spread * 0.6 + part.index * spread * 0.18);
        } else {
          ez = part.index * spread * 0.35;
        }
      }
      m = mat4Multiply(mat4Translate(ex, ey, ez), m);
    }

    return m;
  }

  resize() {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const rect = this.glCanvas.getBoundingClientRect();
    const w = Math.max(1, Math.round(rect.width * dpr));
    const h = Math.max(1, Math.round(rect.height * dpr));
    if (this.glCanvas.width !== w || this.glCanvas.height !== h) {
      this.glCanvas.width = w;
      this.glCanvas.height = h;
      this.hudCanvas.width = w;
      this.hudCanvas.height = h;
    }
    this.cssWidth = Math.max(1, rect.width);
    this.cssHeight = Math.max(1, rect.height);
    this.dpr = dpr;
  }

  _bindPointerControls() {
    const el = this.glCanvas;
    let dragging = false;
    let mode = 'orbit';
    let lastX = 0, lastY = 0;
    let downX = 0, downY = 0;

    el.addEventListener('contextmenu', (e) => e.preventDefault());
    el.addEventListener('pointerdown', (e) => {
      dragging = true;
      mode = (e.button === 2 || e.shiftKey) ? 'pan' : 'orbit';
      lastX = downX = e.clientX;
      lastY = downY = e.clientY;
      el.setPointerCapture(e.pointerId);
    });

    el.addEventListener('pointermove', (e) => {
      if (!dragging) return;
      const dx = e.clientX - lastX;
      const dy = e.clientY - lastY;
      lastX = e.clientX;
      lastY = e.clientY;

      if (mode === 'orbit') {
        this.azimuth -= dx * 0.007;
        this.elevation = Math.max(-1.42, Math.min(1.52, this.elevation + dy * 0.007));
      } else {
        const panScale = this.distance * 0.0014;
        const right = [-Math.sin(this.azimuth), Math.cos(this.azimuth), 0];
        this.target[0] -= right[0] * dx * panScale;
        this.target[1] -= right[1] * dx * panScale;
        this.target[2] += dy * panScale;
      }
    });

    el.addEventListener('pointerup', (e) => {
      if (!dragging) return;
      dragging = false;
      const moved = Math.hypot(e.clientX - downX, e.clientY - downY);
      if (moved < 4 && this.measureMode) {
        this._pickMeasurePoint(e.clientX, e.clientY);
      }
    });

    el.addEventListener('wheel', (e) => {
      e.preventDefault();
      const factor = Math.exp(e.deltaY * 0.0012);
      this.distance = Math.max(18, Math.min(1200, this.distance * factor));
    }, { passive: false });

    window.addEventListener('resize', () => this.resize());
  }

  _pickMeasurePoint(clientX, clientY) {
    const rect = this.glCanvas.getBoundingClientRect();
    const nx = ((clientX - rect.left) / rect.width) * 2 - 1;
    const ny = 1 - ((clientY - rect.top) / rect.height) * 2;
    const aspect = rect.width / Math.max(1, rect.height);
    const fov = (36 * Math.PI) / 180;
    const tanHalf = Math.tan(fov * 0.5);

    const eye = this.lastEye;
    const t = this.target;
    let fx = t[0] - eye[0], fy = t[1] - eye[1], fz = t[2] - eye[2];
    let fl = Math.hypot(fx, fy, fz) || 1;
    fx /= fl; fy /= fl; fz /= fl;

    // right = forward x up(0,0,1)
    let rx = fy, ry = -fx, rz = 0;
    let rl = Math.hypot(rx, ry, rz) || 1;
    rx /= rl; ry /= rl;
    // true up = right x forward
    const ux = ry * fz - rz * fy;
    const uy = rz * fx - rx * fz;
    const uz = rx * fy - ry * fx;

    let dx = fx + rx * (nx * aspect * tanHalf) + ux * (ny * tanHalf);
    let dy = fy + ry * (nx * aspect * tanHalf) + uy * (ny * tanHalf);
    let dz = fz + rz * (nx * aspect * tanHalf) + uz * (ny * tanHalf);
    const dl = Math.hypot(dx, dy, dz) || 1;
    dx /= dl; dy /= dl; dz /= dl;

    // Exact Möller–Trumbore raycast across all triangles
    let bestT = Infinity;
    let bestHit = null;
    for (const part of this.parts) {
      const m = this._computePartModelMatrix(part);
      const pos = part.positions;
      for (let i = 0; i < pos.length; i += 9) {
        const v0 = transformPoint(m, [pos[i], pos[i + 1], pos[i + 2]]);
        const v1 = transformPoint(m, [pos[i + 3], pos[i + 4], pos[i + 5]]);
        const v2 = transformPoint(m, [pos[i + 6], pos[i + 7], pos[i + 8]]);
        const e1x = v1[0] - v0[0], e1y = v1[1] - v0[1], e1z = v1[2] - v0[2];
        const e2x = v2[0] - v0[0], e2y = v2[1] - v0[1], e2z = v2[2] - v0[2];
        const px = dy * e2z - dz * e2y;
        const py = dz * e2x - dx * e2z;
        const pz = dx * e2y - dy * e2x;
        const det = e1x * px + e1y * py + e1z * pz;
        if (Math.abs(det) < 1e-8) continue;
        const invDet = 1.0 / det;
        const tx = eye[0] - v0[0], ty = eye[1] - v0[1], tz = eye[2] - v0[2];
        const u = (tx * px + ty * py + tz * pz) * invDet;
        if (u < 0 || u > 1) continue;
        const qx = ty * e1z - tz * e1y;
        const qy = tz * e1x - tx * e1z;
        const qz = tx * e1y - ty * e1x;
        const v = (dx * qx + dy * qy + dz * qz) * invDet;
        if (v < 0 || u + v > 1) continue;
        const hitT = (e2x * qx + e2y * qy + e2z * qz) * invDet;
        if (hitT > 0.1 && hitT < bestT) {
          bestT = hitT;
          bestHit = [eye[0] + dx * hitT, eye[1] + dy * hitT, eye[2] + dz * hitT];
        }
      }
    }

    if (bestHit) {
      if (this.measurePts.length >= 2) this.measurePts = [];
      this.measurePts.push(bestHit);
      if (this.onMeasureUpdate) this.onMeasureUpdate(this.measurePts);
    }
  }

  _startLoop() {
    let lastTs = performance.now();
    const tick = (ts) => {
      const dt = Math.min(0.05, (ts - lastTs) / 1000);
      lastTs = ts;
      if (this.motionPlaying) {
        this.motionPhase = (this.motionPhase + dt * 0.24) % 1.0;
        const slider = document.getElementById('slider-motion');
        if (slider) slider.value = String(Math.round(this.motionPhase * 100));
      }
      this.renderFrame();
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }

  renderFrame() {
    this.resize();
    const gl = this.gl;
    gl.viewport(0, 0, this.glCanvas.width, this.glCanvas.height);

    // Clear with Drafting Vellum (Light) or Machined Graphite (Dark)
    if (this.darkMode) {
      gl.clearColor(0.071, 0.082, 0.102, 1.0); // #12151A
    } else {
      gl.clearColor(0.937, 0.925, 0.894, 1.0); // #EFECE4
    }
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

    const aspect = this.glCanvas.width / Math.max(1, this.glCanvas.height);
    const proj = mat4Perspective((36 * Math.PI) / 180, aspect, 0.5, 2500);
    const cosEl = Math.cos(this.elevation);
    const eye = [
      this.target[0] + this.distance * cosEl * Math.cos(this.azimuth),
      this.target[1] + this.distance * cosEl * Math.sin(this.azimuth),
      this.target[2] + this.distance * Math.sin(this.elevation),
    ];
    this.lastEye = eye;
    const view = mat4LookAt(eye, this.target, [0, 0, 1]);
    this.lastVP = mat4Multiply(proj, view);

    // 1. Soft grounding contact shadow on build plate
    gl.depthMask(false);
    gl.useProgram(this.shadowProg);
    gl.uniformMatrix4fv(this.shadowLoc.uProj, false, proj);
    gl.uniformMatrix4fv(this.shadowLoc.uView, false, view);
    const sc = this.sceneBounds.center;
    const sd = this.sceneBounds.dims || [40, 40, 40];
    gl.uniform2f(this.shadowLoc.uCenter, sc[0], sc[1]);
    gl.uniform2f(this.shadowLoc.uRadius, Math.max(sd[0] * 0.72, 22), Math.max(sd[1] * 0.72, 22));
    gl.uniform1f(this.shadowLoc.uAlpha, this.darkMode ? 0.42 : 0.14);
    gl.bindVertexArray(this.shadowVao);
    gl.drawArrays(gl.TRIANGLES, 0, 6);

    // 2. Millimeter drafting grid + XYZ axes
    gl.useProgram(this.lineProg);
    gl.uniformMatrix4fv(this.lineLoc.uProj, false, proj);
    gl.uniformMatrix4fv(this.lineLoc.uView, false, view);
    gl.uniform1f(this.lineLoc.uFadeRadius, 220.0);
    gl.bindVertexArray(this.gridVao);
    gl.drawArrays(gl.LINES, 0, this.gridVertCount);
    gl.depthMask(true);

    // 3. Render 3D solid parts
    gl.useProgram(this.meshProg);
    gl.uniformMatrix4fv(this.meshLoc.uProj, false, proj);
    gl.uniformMatrix4fv(this.meshLoc.uView, false, view);
    gl.uniform3fv(this.meshLoc.uCamPos, eye);
    gl.uniform1i(this.meshLoc.uHeatMode, this.heatMode);
    gl.uniform1i(this.meshLoc.uClipAxis, this.clipAxis);
    gl.uniform1f(this.meshLoc.uDarkMode, this.darkMode ? 1.0 : 0.0);

    let clipWorld = 0;
    if (this.clipAxis === 1) {
      clipWorld = this.sceneBounds.min[0] + (this.sceneBounds.max[0] - this.sceneBounds.min[0]) * this.clipFrac;
    } else if (this.clipAxis === 2) {
      clipWorld = this.sceneBounds.min[1] + (this.sceneBounds.max[1] - this.sceneBounds.min[1]) * this.clipFrac;
    } else if (this.clipAxis === 3) {
      clipWorld = this.sceneBounds.min[2] + (this.sceneBounds.max[2] - this.sceneBounds.min[2]) * this.clipFrac;
    }
    gl.uniform1f(this.meshLoc.uClipPos, clipWorld);

    // When slicing is active, render both sides so fragment shader draws cross-section hatch
    if (this.clipAxis > 0) {
      gl.disable(gl.CULL_FACE);
    } else {
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.BACK);
    }

    for (const part of this.parts) {
      const model = this._computePartModelMatrix(part);
      const nmat = mat3NormalFromMat4(model);
      gl.uniformMatrix4fv(this.meshLoc.uModel, false, model);
      gl.uniformMatrix3fv(this.meshLoc.uNormalMat, false, nmat);
      gl.uniform3fv(this.meshLoc.uBaseColor, part.color);
      gl.bindVertexArray(part.vao);
      gl.drawArrays(gl.TRIANGLES, 0, part.vertCount);
    }

    gl.bindVertexArray(null);
    this._renderHudOverlay();
  }

  _renderHudOverlay() {
    const ctx = this.hudCtx;
    const w = this.cssWidth;
    const h = this.cssHeight;
    ctx.setTransform(this.dpr, 0, 0, this.dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    if (!this.parts.length) return;
    const bmin = this.sceneBounds.min;
    const bmax = this.sceneBounds.max;

    // 1. Engineering Caliper Bounding-Box Dimension Callouts
    if (this.showDims) {
      const lineCol = this.darkMode ? 'rgba(195, 202, 214, 0.55)' : 'rgba(55, 52, 46, 0.50)';
      const bgCol = this.darkMode ? 'rgba(23, 26, 31, 0.88)' : 'rgba(250, 249, 245, 0.90)';
      const txtCol = this.darkMode ? '#F1F0EA' : '#17171A';
      const pad = 7.0;

      // X dimension along front-bottom edge
      this._drawDimCallout(
        ctx,
        [bmin[0], bmin[1] - pad, bmin[2]],
        [bmax[0], bmin[1] - pad, bmin[2]],
        `${(bmax[0] - bmin[0]).toFixed(1)} mm`,
        lineCol,
        bgCol,
        txtCol
      );
      // Y dimension along right-bottom edge
      this._drawDimCallout(
        ctx,
        [bmax[0] + pad, bmin[1], bmin[2]],
        [bmax[0] + pad, bmax[1], bmin[2]],
        `${(bmax[1] - bmin[1]).toFixed(1)} mm`,
        lineCol,
        bgCol,
        txtCol
      );
      // Z height dimension along right-back vertical edge
      this._drawDimCallout(
        ctx,
        [bmax[0] + pad, bmax[1] + pad * 0.4, bmin[2]],
        [bmax[0] + pad, bmax[1] + pad * 0.4, bmax[2]],
        `H ${(bmax[2] - bmin[2]).toFixed(1)} mm`,
        lineCol,
        bgCol,
        txtCol
      );
    }

    // 2. Load Force Vector Arrow when Stress Heatmap is active
    if (this.heatMode === 1 && this.loadInfo) {
      const { loadKg, loadAxis } = this.loadInfo;
      const cx = (bmin[0] + bmax[0]) * 0.5;
      const cy = (bmin[1] + bmax[1]) * 0.5;
      const cz = (bmin[2] + bmax[2]) * 0.5;
      const dx = bmax[0] - bmin[0];
      const dy = bmax[1] - bmin[1];
      const dz = bmax[2] - bmin[2];
      const span = Math.max(this.sceneBounds.radius * 0.34, 16);

      // Place arrow cleanly onto the loaded cantilever tip inside the frame
      let dir = [0, 0, -1];
      let tip = [bmax[0] - dx * 0.16, cy, bmin[2] + Math.min(dz * 0.32, 18)];
      if (loadAxis === '+z') { dir = [0, 0, 1]; tip = [cx, cy, bmin[2]]; }
      else if (loadAxis === '-y') { dir = [0, -1, 0]; tip = [cx, bmax[1] - dy * 0.1, cz]; }
      else if (loadAxis === '+y') { dir = [0, 1, 0]; tip = [cx, bmin[1] + dy * 0.1, cz]; }
      else if (loadAxis === '+x') { dir = [1, 0, 0]; tip = [bmin[0] + dx * 0.1, cy, cz]; }
      else if (loadAxis === '-x') { dir = [-1, 0, 0]; tip = [bmax[0] - dx * 0.1, cy, cz]; }

      const tail = [tip[0] - dir[0] * span, tip[1] - dir[1] * span, tip[2] - dir[2] * span];
      const pTail = projectToScreen(this.lastVP, tail, w, h);
      const pTip = projectToScreen(this.lastVP, tip, w, h);
      if (pTail && pTip) {
        const accent = this.darkMode ? '#FF5C28' : '#E84C1E';
        ctx.save();
        ctx.strokeStyle = accent;
        ctx.fillStyle = accent;
        ctx.lineWidth = 2.6;
        ctx.beginPath();
        ctx.moveTo(pTail.x, pTail.y);
        ctx.lineTo(pTip.x, pTip.y);
        ctx.stroke();

        // Arrowhead
        const ang = Math.atan2(pTip.y - pTail.y, pTip.x - pTail.x);
        const hl = 11;
        ctx.beginPath();
        ctx.moveTo(pTip.x, pTip.y);
        ctx.lineTo(pTip.x - hl * Math.cos(ang - 0.42), pTip.y - hl * Math.sin(ang - 0.42));
        ctx.lineTo(pTip.x - hl * Math.cos(ang + 0.42), pTip.y - hl * Math.sin(ang + 0.42));
        ctx.closePath();
        ctx.fill();

        // Label badge at arrow tail
        const label = `F = ${loadKg.toFixed(1)} kg (${(loadKg * 9.81).toFixed(0)} N)`;
        ctx.font = '600 11px "JetBrains Mono", ui-monospace, monospace';
        const tw = ctx.measureText(label).width;
        const bx = pTail.x - tw * 0.5 - 7;
        const by = pTail.y - 24;
        ctx.fillStyle = accent;
        ctx.fillRect(bx, by, tw + 14, 20);
        ctx.fillStyle = '#FFFFFF';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(label, pTail.x, by + 10);
        ctx.restore();
      }
    }

    // 3. Two-point Measure Caliper Overlay
    if (this.measurePts.length > 0) {
      const accent = this.darkMode ? '#FF5C28' : '#E84C1E';
      const screenPts = this.measurePts.map((pt) => projectToScreen(this.lastVP, pt, w, h)).filter(Boolean);
      ctx.save();
      ctx.strokeStyle = accent;
      ctx.fillStyle = accent;
      ctx.lineWidth = 2;
      for (const sp of screenPts) {
        ctx.beginPath();
        ctx.arc(sp.x, sp.y, 4.5, 0, Math.PI * 2);
        ctx.fill();
      }
      if (screenPts.length === 2) {
        ctx.setLineDash([5, 3]);
        ctx.beginPath();
        ctx.moveTo(screenPts[0].x, screenPts[0].y);
        ctx.lineTo(screenPts[1].x, screenPts[1].y);
        ctx.stroke();
        ctx.setLineDash([]);
        const a = this.measurePts[0];
        const b = this.measurePts[1];
        const dist = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        const mx = (screenPts[0].x + screenPts[1].x) * 0.5;
        const my = (screenPts[0].y + screenPts[1].y) * 0.5 - 12;
        const txt = `Δ ${dist.toFixed(2)} mm`;
        ctx.font = '600 11px "JetBrains Mono", ui-monospace, monospace';
        const tw = ctx.measureText(txt).width;
        ctx.fillStyle = accent;
        ctx.fillRect(mx - tw * 0.5 - 6, my - 9, tw + 12, 18);
        ctx.fillStyle = '#FFFFFF';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(txt, mx, my);
      }
      ctx.restore();
    }
  }

  _drawDimCallout(ctx, pA, pB, text, lineCol, bgCol, txtCol) {
    const a = projectToScreen(this.lastVP, pA, this.cssWidth, this.cssHeight);
    const b = projectToScreen(this.lastVP, pB, this.cssWidth, this.cssHeight);
    if (!a || !b) return;
    const len = Math.hypot(b.x - a.x, b.y - a.y);
    if (len < 24) return;

    ctx.save();
    ctx.strokeStyle = lineCol;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(a.x, a.y);
    ctx.lineTo(b.x, b.y);
    ctx.stroke();

    // End ticks
    const nx = -(b.y - a.y) / len * 4;
    const ny = (b.x - a.x) / len * 4;
    ctx.beginPath();
    ctx.moveTo(a.x - nx, a.y - ny);
    ctx.lineTo(a.x + nx, a.y + ny);
    ctx.moveTo(b.x - nx, b.y - ny);
    ctx.lineTo(b.x + nx, b.y + ny);
    ctx.stroke();

    const mx = (a.x + b.x) * 0.5;
    const my = (a.y + b.y) * 0.5;
    ctx.font = '500 10px "JetBrains Mono", ui-monospace, monospace';
    const tw = ctx.measureText(text).width;
    ctx.fillStyle = bgCol;
    ctx.strokeStyle = lineCol;
    ctx.fillRect(mx - tw * 0.5 - 5, my - 8, tw + 10, 16);
    ctx.strokeRect(mx - tw * 0.5 - 5, my - 8, tw + 10, 16);
    ctx.fillStyle = txtCol;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(text, mx, my + 0.5);
    ctx.restore();
  }
}
