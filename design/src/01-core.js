// Scene core: tokens, primitives and shape generators. Everything here is plain data, so
// one scene description renders both to HTML (preview) and to Figma layers (plugin).

const BASE = { 'error': '#FFB4AB', 'on-error': '#690005', 'error-container': '#93000A', 'on-error-container': '#FFDAD6', 'scrim': '#000000', 'lime': '#D4F54A', 'on-lime': '#1B2300', 'lime-container': '#3A4700', 'on-lime-container': '#E4FF8A', 'pink': '#FF8FC7', 'on-pink': '#4A0029', 'pink-container': '#6E1248', 'on-pink-container': '#FFD8EA', 'sky': '#7FD8F5', 'on-sky': '#00303F', 'sky-container': '#0B4A60', 'on-sky-container': '#C4EEFF' };
const DARK = Object.assign({}, BASE, { 'primary': '#FF6A2A', 'on-primary': '#1F0800', 'primary-container': '#7C2B00', 'on-primary-container': '#FFDBCF', 'primary-text': '#FFB59B', 'secondary': '#FFB59B', 'on-secondary': '#4A1B08', 'secondary-container': '#452A20', 'on-secondary-container': '#FFDBCF', 'tertiary': '#C4B5FF', 'on-tertiary': '#25156B', 'tertiary-container': '#43359A', 'on-tertiary-container': '#E6DEFF', 'surface': '#14100E', 'surface-dim': '#0E0B09', 'surface-bright': '#3D3531', 'surface-lowest': '#0B0807', 'surface-low': '#1A1512', 'surface-container': '#211B18', 'surface-high': '#2B2421', 'surface-highest': '#362E2A', 'on-surface': '#F6EBE5', 'on-surface-variant': '#CFC0B8', 'outline': '#978A83', 'outline-variant': '#4A403B', 'inverse-surface': '#F6EBE5', 'inverse-on-surface': '#2F2825', 'inverse-primary': '#A83A00' });
const LIGHT = Object.assign({}, DARK, { 'error': '#BA1A1A', 'on-error': '#FFFFFF', 'error-container': '#FFDAD6', 'on-error-container': '#410002', 'lime': '#C4E83A', 'on-lime': '#1B2300', 'lime-container': '#D4F54A', 'on-lime-container': '#161F00', 'pink': '#F06BAE', 'on-pink': '#3D0024', 'pink-container': '#FFD8EA', 'on-pink-container': '#3D0024', 'sky': '#55C2E8', 'on-sky': '#00303F', 'sky-container': '#BDE9FF', 'on-sky-container': '#001F28', 'primary': '#E2500F', 'on-primary': '#FFFFFF', 'primary-container': '#FFB59B', 'on-primary-container': '#3A0E00', 'primary-text': '#A83A00', 'secondary': '#8C4E36', 'on-secondary': '#FFFFFF', 'secondary-container': '#FFDBCF', 'on-secondary-container': '#3A0E00', 'tertiary': '#5B4BC4', 'on-tertiary': '#FFFFFF', 'tertiary-container': '#E6DEFF', 'on-tertiary-container': '#1A0F5C', 'surface': '#FFF8F5', 'surface-dim': '#E8D7CF', 'surface-bright': '#FFF8F5', 'surface-lowest': '#EFE3DC', 'surface-low': '#FFF1EB', 'surface-container': '#FCEAE3', 'surface-high': '#F6E4DC', 'surface-highest': '#F0DED6', 'on-surface': '#231A16', 'on-surface-variant': '#53433D', 'outline': '#85736C', 'outline-variant': '#D8C2BA', 'inverse-surface': '#382E2A', 'inverse-on-surface': '#FFEDE7', 'inverse-primary': '#FFB59B' });
const VIOLET = Object.assign({}, DARK, { 'primary': '#B8A4FF', 'on-primary': '#1E0F66', 'primary-container': '#43359A', 'on-primary-container': '#E6DEFF', 'primary-text': '#D6CBFF', 'secondary': '#FF8FC7', 'on-secondary': '#4A0029', 'secondary-container': '#3A2C63', 'on-secondary-container': '#E6DEFF', 'tertiary': '#FF8FC7', 'on-tertiary': '#4A0029', 'tertiary-container': '#6E1248', 'on-tertiary-container': '#FFD8EA', 'surface': '#120E20', 'surface-dim': '#0D0A18', 'surface-bright': '#3A3454', 'surface-lowest': '#0A0714', 'surface-low': '#191428', 'surface-container': '#201A33', 'surface-high': '#2A2340', 'surface-highest': '#352D4F', 'on-surface': '#EFEAFF', 'on-surface-variant': '#C5BEDB', 'outline': '#8F88A6', 'outline-variant': '#453E5E', 'inverse-surface': '#EFEAFF', 'inverse-on-surface': '#2A2340', 'inverse-primary': '#5B4BC4' });
const ACID = Object.assign({}, DARK, { 'primary': '#D4F54A', 'on-primary': '#1B2300', 'primary-container': '#3A4700', 'on-primary-container': '#E4FF8A', 'primary-text': '#E4FF8A', 'secondary': '#31E0A0', 'on-secondary': '#00382A', 'secondary-container': '#22402F', 'on-secondary-container': '#C8F5D8', 'tertiary': '#31E0A0', 'on-tertiary': '#00382A', 'tertiary-container': '#005139', 'on-tertiary-container': '#9CF7D2', 'surface': '#0D120A', 'surface-dim': '#090D07', 'surface-bright': '#33392C', 'surface-lowest': '#070A05', 'surface-low': '#141A10', 'surface-container': '#1A2115', 'surface-high': '#232B1D', 'surface-highest': '#2D3526', 'on-surface': '#EDF3E2', 'on-surface-variant': '#C2CAB4', 'outline': '#8B947F', 'outline-variant': '#3F4737', 'inverse-surface': '#EDF3E2', 'inverse-on-surface': '#232B1D', 'inverse-primary': '#4E6300' });
const THEMES = { 'M3E Dark': DARK, 'M3E Light': LIGHT, 'Dyn Ultraviolet': VIOLET, 'Dyn Acid': ACID };

const D = 'Unbounded', G = 'Google Sans';
const TYPE = {
  'Display/XXL': [D, 'Black', 120, 116, -3], 'Display/XL': [D, 'Black', 88, 88, -3], 'Display/L': [D, 'Black', 64, 66, -2.5], 'Display/M': [D, 'Bold', 44, 48, -2], 'Display/S': [D, 'Bold', 30, 36, -1.5], 'Display/XS': [D, 'SemiBold', 20, 26, -1], 'Numeric/L': [D, 'Bold', 28, 32, -1], 'Numeric/M': [D, 'SemiBold', 18, 24, -.5],
  'Headline/L': [G, 'Bold', 32, 40, 0], 'Headline/M': [G, 'Bold', 28, 36, 0], 'Headline/S': [G, 'SemiBold', 24, 32, 0], 'Title/L': [G, 'SemiBold', 22, 28, 0], 'Title/M': [G, 'SemiBold', 16, 24, 0], 'Title/S': [G, 'SemiBold', 14, 20, 0], 'Body/L': [G, 'Regular', 16, 24, 0], 'Body/M': [G, 'Regular', 14, 20, 0], 'Body/S': [G, 'Regular', 12, 16, 0], 'Label/L': [G, 'Medium', 14, 20, 0], 'Label/L Em': [G, 'Bold', 14, 20, 0], 'Label/M': [G, 'Medium', 12, 16, .2], 'Label/M Em': [G, 'Bold', 12, 16, .2], 'Label/S': [G, 'Medium', 11, 16, .4], 'Lyric/Active': [G, 'Bold', 44, 52, -1], 'Lyric/Line': [G, 'Bold', 32, 42, -.5],
};

const WEIGHT = { Regular: 400, Medium: 500, SemiBold: 600, Bold: 700, ExtraBold: 800, Black: 900 };

// ─── Primitives ─────────────────────────────────────────────────────────────
// Frame: `dir` 'h'/'v' is auto layout, no `dir` means children sit at their x/y.
const F = (o, ...kids) => Object.assign({ t: 'f' }, o || {}, { kids: kids.flat(9).filter(Boolean) });
const H = (o, ...kids) => F(Object.assign({ dir: 'h' }, o), ...kids);
const Vt = (o, ...kids) => F(Object.assign({ dir: 'v' }, o), ...kids);
const Tx = (s, st, c, o) => Object.assign({ t: 't', s, st, c: c || 'on-surface' }, o || {});
const P = (d, w, h, o) => Object.assign({ t: 'p', d, w, h }, o || {});
const Ic = (ic, sz, c, o) => Object.assign({ t: 'i', ic, sz: sz || 24, c: c || 'on-surface' }, o || {});
const U = (comp, v, ov, o) => Object.assign({ t: 'u', comp, v: v || {}, ov: ov || {} }, o || {});
const Gap = (w, h) => F({ w: w == null ? 1 : w, h: h == null ? 1 : h, n: 'gap' });
const Grow = () => F({ grow: 1, h: 1, n: 'spring' });
const c = (t, o) => ({ c: t, o });
const art = a => ({ art: a });

// ─── Shape generators ───────────────────────────────────────────────────────
const fmt = n => (Math.round(n * 100) / 100).toString();

// Scales points so their bounding box is exactly w×h.
function fit(pts, w, h) {
  const xs = pts.map(p => p[0]), ys = pts.map(p => p[1]);
  const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
  return pts.map(p => [(p[0] - x0) / (x1 - x0) * w, (p[1] - y0) / (y1 - y0) * h]);
}

// Closed Catmull-Rom spline through the points, as cubic Béziers.
function smooth(pts) {
  const n = pts.length;
  let d = `M${fmt(pts[0][0])} ${fmt(pts[0][1])} `;
  for (let i = 0; i < n; i++) {
    const p0 = pts[(i - 1 + n) % n], p1 = pts[i], p2 = pts[(i + 1) % n], p3 = pts[(i + 2) % n];
    const c1 = [p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6];
    const c2 = [p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6];
    d += `C${fmt(c1[0])} ${fmt(c1[1])} ${fmt(c2[0])} ${fmt(c2[1])} ${fmt(p2[0])} ${fmt(p2[1])} `;
  }
  return d + 'Z';
}

function radial(fn, w, h, steps, rot) {
  const pts = [];
  for (let i = 0; i < steps; i++) {
    const a = i / steps * Math.PI * 2;
    const r = fn(a - (rot || 0));
    pts.push([Math.cos(a) * r, Math.sin(a) * r]);
  }
  return smooth(fit(pts, w, h));
}

// Rounded polygon: every corner replaced by a quadratic curve of radius `round`.
function poly(points, w, h, round) {
  const pts = fit(points, w, h), n = pts.length;
  let d = '';
  for (let i = 0; i < n; i++) {
    const a = pts[(i - 1 + n) % n], b = pts[i], e = pts[(i + 1) % n];
    const la = Math.hypot(a[0] - b[0], a[1] - b[1]), le = Math.hypot(e[0] - b[0], e[1] - b[1]);
    const ra = Math.min(round, la / 2), re = Math.min(round, le / 2);
    const s = [b[0] + (a[0] - b[0]) / la * ra, b[1] + (a[1] - b[1]) / la * ra];
    const t = [b[0] + (e[0] - b[0]) / le * re, b[1] + (e[1] - b[1]) / le * re];
    d += `${i ? 'L' : 'M'}${fmt(s[0])} ${fmt(s[1])} Q${fmt(b[0])} ${fmt(b[1])} ${fmt(t[0])} ${fmt(t[1])} `;
  }
  return d + 'Z';
}

const lobes = (n, depth, sharp) => a => {
  let v = 0.5 - 0.5 * Math.cos(n * a);
  if (sharp) v = Math.pow(v, sharp);
  return 1 - depth * v;
};
const ngon = (n, rot) => [...Array(n)].map((_, i) => { const a = i / n * Math.PI * 2 + (rot || -Math.PI / 2); return [Math.cos(a), Math.sin(a)]; });

const SHAPES = {
  cookie4: (w, h, r) => radial(lobes(4, .16), w, h, 48, r),
  cookie6: (w, h, r) => radial(lobes(6, .14), w, h, 60, r),
  cookie7: (w, h, r) => radial(lobes(7, .14), w, h, 70, r),
  cookie9: (w, h, r) => radial(lobes(9, .12), w, h, 90, r),
  cookie12: (w, h, r) => radial(lobes(12, .1), w, h, 96, r),
  clover4: (w, h, r) => radial(lobes(4, .42, .6), w, h, 64, r == null ? Math.PI / 4 : r),
  clover8: (w, h, r) => radial(lobes(8, .26, .8), w, h, 80, r),
  sunny: (w, h, r) => radial(lobes(8, .1), w, h, 64, r),
  vsunny: (w, h, r) => radial(lobes(8, .26), w, h, 64, r),
  flower: (w, h, r) => radial(lobes(8, .22, .5), w, h, 96, r),
  softburst: (w, h, r) => radial(lobes(12, .2), w, h, 96, r),
  burst: (w, h, r) => { const p = []; for (let i = 0; i < 24; i++) { const a = i / 24 * Math.PI * 2 + (r || 0); const q = i % 2 ? .72 : 1; p.push([Math.cos(a) * q, Math.sin(a) * q]); } return poly(p, w, h, Math.min(w, h) * .03); },
  boom: (w, h, r) => { const p = []; for (let i = 0; i < 30; i++) { const a = i / 30 * Math.PI * 2 + (r || 0); const q = i % 2 ? .58 : 1; p.push([Math.cos(a) * q, Math.sin(a) * q]); } return poly(p, w, h, Math.min(w, h) * .02); },
  puffy: (w, h, r) => radial(lobes(5, .3, .5), w, h, 80, r == null ? -Math.PI / 2 : r),
  gem: (w, h) => poly(ngon(6, -Math.PI / 2), w, h, Math.min(w, h) * .14),
  pent: (w, h) => poly(ngon(5), w, h, Math.min(w, h) * .16),
  tri: (w, h) => poly(ngon(3), w, h, Math.min(w, h) * .18),
  diamond: (w, h) => poly(ngon(4), w, h, Math.min(w, h) * .16),
  slant: (w, h) => poly([[.14, 0], [1, 0], [.86, 1], [0, 1]], w, h, Math.min(w, h) * .18),
  fan: (w, h) => `M0 ${fmt(h * .18)} Q0 0 ${fmt(w * .18)} 0 L${fmt(w * .55)} 0 C${fmt(w * .85)} 0 ${fmt(w)} ${fmt(h * .2)} ${fmt(w)} ${fmt(h * .5)} L${fmt(w)} ${fmt(h * .82)} Q${fmt(w)} ${fmt(h)} ${fmt(w * .82)} ${fmt(h)} L${fmt(w * .18)} ${fmt(h)} Q0 ${fmt(h)} 0 ${fmt(h * .82)} Z`,
  heart: (w, h) => { const sx = w / 96, sy = h / 88, X = v => fmt((v - 2) * sx), Y = v => fmt((v - 2) * sy); return `M${X(50)} ${Y(90)} C${X(20)} ${Y(66)} ${X(2)} ${Y(48)} ${X(2)} ${Y(28)} C${X(2)} ${Y(12)} ${X(14)} ${Y(2)} ${X(28)} ${Y(2)} C${X(37)} ${Y(2)} ${X(45)} ${Y(7)} ${X(50)} ${Y(15)} C${X(55)} ${Y(7)} ${X(63)} ${Y(2)} ${X(72)} ${Y(2)} C${X(86)} ${Y(2)} ${X(98)} ${Y(12)} ${X(98)} ${Y(28)} C${X(98)} ${Y(48)} ${X(80)} ${Y(66)} ${X(50)} ${Y(90)} Z`; },
};

// Radii-only shapes stay frames, so Slint can draw them with plain border-radius.
const RSHAPES = {
  circle: (w, h) => Math.min(w, h) / 2,
  pill: (w, h) => Math.min(w, h) / 2,
  squircle: (w, h) => Math.round(Math.min(w, h) * .3),
  r28: () => 28,
  arch: (w, h) => { const t = w / 2, b = Math.round(w * .14); return [t, t, b, b]; },
  semi: (w) => [w / 2, w / 2, 8, 8],
  bun: (w, h) => { const t = Math.min(w, h) * .5, b = Math.min(w, h) * .22; return [t, t, b, b]; },
  leaf: (w, h) => { const q = Math.min(w, h) * .5, m = Math.min(w, h) * .1; return [q, m, q, m]; },
};

// `fill`: token string, {c,o}, {art} or {g}. Extra props go on the node.
function Sh(kind, w, h, fill, o) {
  o = o || {};
  if (RSHAPES[kind]) return F(Object.assign({ w, h, r: RSHAPES[kind](w, h), fill }, o));
  return P(SHAPES[kind](w, h, o.rot0), w, h, Object.assign({ fill }, o));
}

// ─── Waveform & waves ───────────────────────────────────────────────────────
function peaks(count, seed) {
  const out = [];
  for (let i = 0; i < count; i++) {
    const x = i / Math.max(1, count - 1);
    const env = Math.min(1, .35 + 1.3 * Math.min(x * 3, 1) * Math.min((1 - x) * 3.4, 1));
    const a = Math.abs(Math.sin(i * .37 + seed) * Math.cos(i * .11 + seed * 2.1));
    const b = Math.abs(Math.sin(i * 1.73 + seed * .7));
    out.push(Math.max(.1, Math.min(1, env * (.3 + .5 * a + .28 * b))));
  }
  return out;
}

// SoundCloud-like waveform: round-capped bars, the played part in `played`.
function Wave(w, h, seed, frac, played, rest, o) {
  o = o || {};
  const bar = o.bar || 3, gap = o.gap == null ? 2 : o.gap;
  const count = Math.floor((w + gap) / (bar + gap));
  const ps = peaks(count, seed);
  let a = '', b = '';
  ps.forEach((p, i) => {
    const x = i * (bar + gap) + bar / 2, half = Math.max(.2, p * h / 2 - bar / 2);
    const seg = `M${fmt(x)} ${fmt(h / 2 - half)} L${fmt(x)} ${fmt(h / 2 + half)} `;
    if (i / count < frac) a += seg; else b += seg;
  });
  return F(Object.assign({ w, h, n: o.n || 'waveform' }),
    b && P(b.trim(), w, h, { n: 'rest', stroke: { c: rest, w: bar } }),
    a && P(a.trim(), w, h, { n: 'played', stroke: { c: played, w: bar } }));
}

// M3E wavy progress line; the rest of the track is a straight stem.
function WavyLine(w, frac, color, rest, o) {
  o = o || {};
  const h = o.h || 16, weight = o.weight || 4, amp = o.amp || 3, wl = o.wl || 36;
  const end = w * frac;
  let d = '';
  for (let x = 0, first = true; x <= end + .01; x += 2, first = false) {
    d += `${first ? 'M' : 'L'}${fmt(Math.max(x, weight / 2))} ${fmt(h / 2 + amp * Math.sin(x / wl * Math.PI * 2))} `;
  }
  return F({ w, h, n: 'wavy-progress' },
    P(d.trim(), w, h, { n: 'played', stroke: { c: color, w: weight } }),
    P(`M${fmt(end + 8)} ${h / 2} L${fmt(w - weight / 2)} ${h / 2}`, w, h, { n: 'rest', stroke: { c: rest, w: weight } }));
}

// Circular wavy progress, drawn clockwise from 12 o'clock.
function WavyRing(size, frac, color, rest, o) {
  o = o || {};
  const weight = o.weight || 6, amp = o.amp || 4, n = o.n || 24;
  const R = size / 2 - weight - amp, cx = size / 2;
  const seg = (a0, a1, wave) => {
    let d = '', steps = Math.max(8, Math.round((a1 - a0) / (Math.PI * 2) * 240));
    for (let i = 0; i <= steps; i++) {
      const a = a0 + (a1 - a0) * i / steps, r = R + (wave ? amp * Math.sin(n * a) : 0);
      d += `${i ? 'L' : 'M'}${fmt(cx + Math.cos(a) * r)} ${fmt(cx + Math.sin(a) * r)} `;
    }
    return d.trim();
  };
  const top = -Math.PI / 2, end = top + frac * Math.PI * 2;
  return F({ w: size, h: size, n: 'wavy-ring' },
    P(seg(end + .1, top + Math.PI * 2 - .1, false), size, size, { n: 'rest', stroke: { c: rest, w: weight } }),
    P(seg(top, end, true), size, size, { n: 'played', stroke: { c: color, w: weight } }));
}

// Mini equalizer: the "now playing" glyph.
const Eq = (color, s) => { s = s || 1; return H({ gap: 2 * s, ai: 'e', h: 16 * s, n: 'equalizer' }, [10, 16, 7, 13].map(v => F({ w: 3 * s, h: v * s, r: 1.5 * s, fill: color }))); };

// Loading indicator: the morphing cookie frozen mid-way.
const Loader = (size, color) => Sh('cookie9', size, size, color || 'primary', { n: 'loading-indicator' });

// Logo: cookie with waveform bars instead of a brand mark.
function Logo(size, bg, ink) {
  const s = size / 48;
  return F({ w: size, h: size, n: 'logo' },
    Sh('cookie12', size, size, bg || 'primary', { x: 0, y: 0, n: 'logo-shape' }),
    H({ x: 13 * s, y: 13 * s, w: 22 * s, h: 22 * s, gap: 3 * s, ai: 'c', jc: 'c', n: 'logo-bars' },
      [8, 18, 12, 22, 10].map(v => F({ w: 2.6 * s, h: v * s, r: 1.3 * s, fill: ink || 'on-primary' }))));
}
