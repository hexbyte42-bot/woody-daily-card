#!/usr/bin/env node
// Offline candidate dither engine runner. Executes the ACTUAL web.html
// pipeline (preprocess / preset weights / brick / metrics) inside a VM,
// then runs orthogonal candidate microstructures and Yliluoma mixing.
// No hardware or network access.
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';

const args = Object.fromEntries(process.argv.slice(2).reduce((a, v, i, arr) => {
  if (v.startsWith('--')) a.push([v.slice(2), arr[i + 1]]);
  return a;
}, []));
const webHtml = fs.readFileSync(args.web, 'utf8');
const webJs = webHtml.split('<script>\n')[1].split('</script>')[0];
const manifest = JSON.parse(fs.readFileSync(args.manifest, 'utf8'));
const outDir = args.out;
fs.mkdirSync(outDir, { recursive: true });

// LAB_ENGINE is evaluated inside the web.html VM context so it shares
// nearest(), PAL, BAYER8, satW, style, adjRate and riskLevel directly.
const LAB_ENGINE = `
const LAB_PAIRS = [];
for (let i = 0; i < 4; i++) for (let j = i + 1; j < 4; j++) LAB_PAIRS.push([i, j]);
const LAB_LIN = PAL.map(p => p.map(v => Math.pow(v / 255, 2.2)));
const LAB_SRGB_LUT = new Float64Array(4096);
for (let i = 0; i < 4096; i++) LAB_SRGB_LUT[i] = 255 * Math.pow(i / 4095, 1 / 2.2);
function linToSrgb(v) { return LAB_SRGB_LUT[Math.max(0, Math.min(4095, Math.round(v * 4095)))]; }

function labPack(codes) {
  const out = new ImageData(W, H);
  const cnt = [0, 0, 0, 0];
  for (let i = 0; i < W * H; i++) {
    const c = codes[i]; cnt[c]++;
    const p = PAL[c]; out.data[i * 4] = p[0]; out.data[i * 4 + 1] = p[1]; out.data[i * 4 + 2] = p[2]; out.data[i * 4 + 3] = 255;
  }
  const a = adjRate(codes);
  return { name: '', codes, image: out,
    nonwhite: (W * H - cnt[1]) / (W * H), vAdj: a.vAdj, hAdj: a.hAdj,
    edge: a.vAdj + a.hAdj, peakVAdj: a.peakVAdj,
    risk: riskLevel(a.vAdj, a.hAdj, a.peakVAdj),
    kPct: cnt[0] * 100 / (W * H), wPct: cnt[1] * 100 / (W * H),
    yPct: cnt[2] * 100 / (W * H), rPct: cnt[3] * 100 / (W * H) };
}

// Vertical-direction error diffusion (hdiff rotated 90 degrees):
// outer x (columns left->right), inner y (top->bottom every column).
// Kernel in (dx,dy): (0,+1)=.48, (0,+2)=.20, (+1,0)=.07 (sum 0.75).
// Horizontal hysteresis on the left neighbour when horizontal source
// edgeDiff < 80. Keeps our safety clamps (+-64, blue error x0.5).
function ditherVdiff(src, hyst) {
  const buf = new Float32Array(src);
  const codes = new Uint8Array(W * H);
  const K = [[0, 1, 0.48], [0, 2, 0.20], [1, 0, 0.07]];
  for (let x = 0; x < W; x++) for (let y = 0; y < H; y++) {
    const idx = y * W + x;
    const r = clamp255(buf[idx * 3]), g = clamp255(buf[idx * 3 + 1]), b = clamp255(buf[idx * 3 + 2]);
    let h = 1.0;
    if (x > 0) {
      const p = idx - 1;
      const ed = Math.abs(src[idx * 3] - src[p * 3]) + Math.abs(src[idx * 3 + 1] - src[p * 3 + 1]) + Math.abs(src[idx * 3 + 2] - src[p * 3 + 2]);
      if (ed < 80) h = hyst;
    }
    const prev = x > 0 ? codes[idx - 1] : -1;
    const code = nearest(r, g, b, prev, h);
    codes[idx] = code;
    const pal = PAL[code];
    const er = clamp64(r - pal[0]), eg = clamp64(g - pal[1]), eb = clamp64(b - pal[2]) * 0.5;
    for (const [dx, dy, w] of K) {
      const nx = x + dx, ny = y + dy;
      if (nx >= W || ny >= H) continue;
      const n = (ny * W + nx) * 3;
      buf[n] += er * w; buf[n + 1] += eg * w; buf[n + 2] += eb * w;
    }
  }
  return labPack(codes);
}

// Scalar perturbation brick of bw pixels wide x bh pixels tall, using
// Bayer8[(y/bh)&7][(x/bw)&7] (2x1 -> x>>1, 4x1 -> x>>2).
function ditherScalarBlock(src, bw, bh, amp) {
  const codes = new Uint8Array(W * H);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const i = y * W + x;
    const t = (BAYER8[(y / bh | 0) & 7][(x / bw | 0) & 7] / 64 - 0.5) * 2 * amp;
    codes[i] = nearest(clamp255(src[i * 3] + t), clamp255(src[i * 3 + 1] + t), clamp255(src[i * 3 + 2] + t));
  }
  return labPack(codes);
}

// Yliluoma two-colour mixing in linear light (Gamma 2.2):
// For each of the C(4,2)=6 pairs solve exact projection alpha in [0,1]
// in linear RGB. Cost uses Euclidean linear residual + k*pairDistance
// + preset yellow/red saturation weights via satL*wMix*(dSat/255)^2.
// Threshold chosen via an ordered Bayer tile for block bw x bh:
// bayerVal/64 < alpha -> c2, else c1. Zero error diffusion => zero worms.
function ditherYliluoma(src, bw, bh, k, satL) {
  const codes = new Uint8Array(W * H);
  const pairs = style === 'ink' ? [[0, 1]] : LAB_PAIRS;
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const i = y * W + x, idx = i * 3;
    const r = clamp255(src[idx]), g = clamp255(src[idx + 1]), b = clamp255(src[idx + 2]);
    const xl = Math.pow(r / 255, 2.2), gl = Math.pow(g / 255, 2.2), bl = Math.pow(b / 255, 2.2);
    const hiIn = Math.max(r, g, b), loIn = Math.min(r, g, b);
    const satIn = (hiIn - loIn) * 255 / Math.max(hiIn, 32);
    let bestCost = Infinity, bestC1 = 0, bestC2 = 1, bestA = 0;
    for (const [c1, c2] of pairs) {
      const p1 = LAB_LIN[c1], p2 = LAB_LIN[c2];
      const d0 = p2[0] - p1[0], d1 = p2[1] - p1[1], d2 = p2[2] - p1[2];
      const dd = d0 * d0 + d1 * d1 + d2 * d2;
      let a = dd > 0 ? ((xl - p1[0]) * d0 + (gl - p1[1]) * d1 + (bl - p1[2]) * d2) / dd : 0;
      a = Math.max(0, Math.min(1, a));
      const m0 = p1[0] + d0 * a, m1 = p1[1] + d1 * a, m2 = p1[2] + d2 * a;
      const e0 = xl - m0, e1 = gl - m1, e2 = bl - m2;
      const dMix = Math.sqrt(e0 * e0 + e1 * e1 + e2 * e2);
      const dPair = Math.sqrt(d0 * d0 + d1 * d1 + d2 * d2);
      let cost = dMix + k * dPair;
      if (satL > 0) {
        const sr = linToSrgb(m0), sg = linToSrgb(m1), sb = linToSrgb(m2);
        const hiM = Math.max(sr, sg, sb), loM = Math.min(sr, sg, sb);
        const satM = (hiM - loM) * 255 / Math.max(hiM, 32);
        const ds = (satIn - satM) / 255;
        const wMix = (1 - a) * satW[c1] + a * satW[c2];
        cost += satL * wMix * ds * ds;
      }
      if (cost < bestCost - 1e-12) { bestCost = cost; bestC1 = c1; bestC2 = c2; bestA = a; }
    }
    const tv = BAYER8[(y / bh | 0) & 7][(x / bw | 0) & 7] / 64;
    codes[i] = tv < bestA ? bestC2 : bestC1;
  }
  return labPack(codes);
}

globalThis.__lab = {
  run(src) {
    return [
      labPack(ditherBrick(src, 10).codes),      // current default
      ditherVdiff(src, 0.76),                       // vdiff hyst .76
      ditherVdiff(src, 0.86),                       // vdiff hyst .86 (stronger horizontal lock)
      ditherScalarBlock(src, 2, 1, 14),             // 2x1 horizontal scalar brick +-14
      ditherScalarBlock(src, 4, 1, 20),             // 4x1 horizontal scalar brick +-20
      ditherYliluoma(src, 2, 1, 0.05, 0.0),         // Yliluoma 2x1, linear pair contrast only
      ditherYliluoma(src, 2, 1, 0.05, 0.5),         // Yliluoma 2x1 + preset sat constraint
      ditherYliluoma(src, 2, 4, 0.08, 0.4),         // Yliluoma 2x4 compromise (lower both flips)
    ];
  },
  names: ['base-brick10', 'vdiff-h76', 'vdiff-h86', 'h2x1-b14', 'h4x1-b20',
          'yli-2x1-k05', 'yli-2x1-s05', 'yli-2x4-s04'],
};
`;

const sb = {
  console,
  Float32Array, Float64Array, Uint8Array, Int32Array, Uint8ClampedArray,
  ImageData: class { constructor(w, h) { this.width = w; this.height = h; this.data = new Uint8ClampedArray(w * h * 4); } },
  document: {
    getElementById(id) {
      return { id, value: '', textContent: '', style: {}, dataset: {}, files: [],
        classList: { toggle() {} }, addEventListener() {}, getContext() {
          return { fillRect() {}, save() {}, restore() {}, translate() {}, rotate() {}, scale() {}, drawImage() {}, putImageData() {} };
        } };
    },
    createElement() { return this.getElementById('tmp'); },
  },
  sessionStorage: { getItem() { return null; }, setItem() {} },
  setTimeout: () => 0, clearTimeout() {},
  __emit(name, codes, summary) {
    fs.writeFileSync(path.join(outDir, name + '.codes'), Buffer.from(codes));
    manifestResults.push(summary);
  },
};
// Fixed non-mutating DOM mock per element (cleaner than shared tmp object).
const els = new Map();
sb.document.getElementById = (id) => {
  if (!els.has(id)) els.set(id, { id, value: '', textContent: '', style: {}, dataset: {}, files: [],
    classList: { toggle() {} }, addEventListener() {}, getContext() {
      return { fillRect() {}, save() {}, restore() {}, translate() {}, rotate() {}, scale() {}, drawImage() {}, putImageData() {} };
    } });
  return els.get(id);
};
sb.document.createElement = () => sb.document.getElementById('tmp-' + Math.random());

const manifestResults = [];
vm.createContext(sb);
vm.runInContext(webJs + '\n' + LAB_ENGINE + '\n;globalThis.__web={applyPreset,preprocess};', sb);

for (const item of manifest.items) {
  sb.__web.applyPreset(item.preset);
  const rgba = new Uint8ClampedArray(fs.readFileSync(item.rgbaPath));
  const src = sb.__web.preprocess(rgba);
  const results = sb.__lab.run(src);
  results.forEach((r, idx) => {
    const candidate = sb.__lab.names[idx];
    const outName = `${item.name}__${candidate}`;
    const summary = {
      photo: item.name, candidate, preset: item.preset, file: outName + '.codes',
      nonwhite: r.nonwhite, vAdj: r.vAdj, hAdj: r.hAdj, edge: r.edge, peakVAdj: r.peakVAdj,
      risk: r.risk, kPct: r.kPct, wPct: r.wPct, yPct: r.yPct, rPct: r.rPct,
    };
    sb.__emit(outName, r.codes, summary);
  });
}
fs.writeFileSync(path.join(outDir, 'results.json'), JSON.stringify(manifestResults, null, 2));
console.log(`offline dither lab: wrote ${manifestResults.length} candidate results`);
