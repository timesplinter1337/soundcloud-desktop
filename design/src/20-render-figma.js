// Figma renderer: turns the scene into variables, text styles, components and frames.
// Uses only async page/style APIs so it runs with documentAccess: dynamic-page.

const GEN_KEY = 'sc-desktop-gen';
const ERRORS = [];
const PROGRESS_HTML = `<body style="margin:0;font:13px sans-serif;background:#14100E;color:#F6EBE5;padding:16px">
<div id="m" style="font-weight:600">Запуск…</div><div id="l" style="margin-top:8px;color:#FFB4AB;white-space:pre-wrap;overflow:auto;max-height:190px;user-select:text"></div>
<script>onmessage=e=>{const d=e.data.pluginMessage;if(d.m)document.getElementById('m').textContent=d.m;if(d.l)document.getElementById('l').textContent=d.l;}</script></body>`;

const progress = async m => { figma.ui.postMessage({ m }); await new Promise(r => setTimeout(r, 0)); };
const hexRGB = h => { const n = parseInt(h.slice(1), 16); return { r: (n >> 16) / 255, g: ((n >> 8) & 255) / 255, b: (n & 255) / 255 }; };
const JC = { c: 'CENTER', e: 'MAX', sb: 'SPACE_BETWEEN', s: 'MIN' };
const AI = { c: 'CENTER', e: 'MAX', s: 'MIN' };

const FONT_SUBS = new Set();
let CUR = 'M3E Dark', VARS = {}, IDNAME = {}, STYLES = {}, HASH = {}, ICON = {}, VARIANTS = {}, SCALE = {}, BIND = false, ALLFONTS = null;

// Locally installed fonts may spell styles differently ("Semi Bold", "semibold"), so match loosely.
const styleKey = s => s.replace(/[\s-]/g, '').toLowerCase();
const findStyle = (list, sty) => (list || []).find(s => styleKey(s) === styleKey(sty));

function fontFor(fam, sty) {
  const exact = findStyle(ALLFONTS[fam], sty);
  if (exact) return { family: fam, style: exact };
  FONT_SUBS.add(`${fam} ${sty}`);
  // Unbounded or Google Sans missing: fall back to what the file surely has.
  const alt = ALLFONTS['Roboto Flex'] ? 'Roboto Flex' : 'Inter';
  return { family: alt, style: findStyle(ALLFONTS[alt], sty) || 'Regular' };
}

async function setupFonts() {
  ALLFONTS = {};
  (await figma.listAvailableFontsAsync()).forEach(f => { (ALLFONTS[f.fontName.family] = ALLFONTS[f.fontName.family] || []).push(f.fontName.style); });
  const need = new Set();
  Object.values(TYPE).forEach(t => need.add(JSON.stringify(fontFor(t[0], t[1]))));
  for (const s of need) await figma.loadFontAsync(JSON.parse(s));
  await figma.loadFontAsync({ family: 'Inter', style: 'Regular' });
}

async function setupVariables() {
  const cols = await figma.variables.getLocalVariableCollectionsAsync();
  const vars = await figma.variables.getLocalVariablesAsync();
  for (const name of Object.keys(THEMES)) {
    let col = cols.find(c => c.name === name);
    if (!col) col = figma.variables.createVariableCollection(name);
    const mode = col.modes[0].modeId;
    VARS[name] = {};
    for (const [k, v] of Object.entries(THEMES[name])) {
      let x = vars.find(q => q.variableCollectionId === col.id && q.name === k);
      if (!x) { x = figma.variables.createVariable(k, col, 'COLOR'); x.scopes = ['FRAME_FILL', 'SHAPE_FILL', 'TEXT_FILL', 'STROKE_COLOR', 'EFFECT_COLOR']; }
      x.setValueForMode(mode, hexRGB(v));
      VARS[name][k] = x; IDNAME[x.id] = k;
    }
  }
  let sc = cols.find(c => c.name === 'Scale');
  if (!sc) sc = figma.variables.createVariableCollection('Scale');
  const sm = sc.modes[0].modeId;
  const num = (name, val, scope) => { let x = vars.find(q => q.variableCollectionId === sc.id && q.name === name); if (!x) { x = figma.variables.createVariable(name, sc, 'FLOAT'); x.scopes = [scope]; } x.setValueForMode(sm, val); return x; };
  SCALE.r = {}; SCALE.s = {};
  Object.entries({ xs: 4, s: 8, m: 12, l: 16, li: 20, xl: 28, xli: 32, xxl: 48 }).forEach(([k, v]) => { SCALE.r[v] = num('radius/' + k, v, 'CORNER_RADIUS'); });
  [2, 4, 6, 8, 10, 12, 16, 20, 24, 32, 40, 48, 56, 64].forEach(v => { SCALE.s[v] = num('space/' + v, v, 'GAP'); });
}

async function setupStyles() {
  const have = await figma.getLocalTextStylesAsync();
  for (const [name, t] of Object.entries(TYPE)) {
    let st = have.find(s => s.name === name);
    if (!st) { st = figma.createTextStyle(); st.name = name; }
    st.fontName = fontFor(t[0], t[1]);
    st.fontSize = t[2];
    st.lineHeight = { unit: 'PIXELS', value: t[3] };
    st.letterSpacing = { unit: 'PERCENT', value: t[4] };
    STYLES[name] = st.id;
  }
}

// ─── Paints ─────────────────────────────────────────────────────────────────
function solid(tok, o) {
  const opacity = o == null ? 1 : o;
  if (tok[0] === '#') return { type: 'SOLID', color: hexRGB(tok), opacity };
  const v = VARS[CUR][tok];
  if (!v) throw new Error('Нет токена ' + tok);
  return figma.variables.setBoundVariableForPaint({ type: 'SOLID', color: hexRGB(THEMES[CUR][tok]), opacity }, 'color', v);
}
function gradient(p) {
  const rad = (p.a == null ? 180 : p.a) * Math.PI / 180, dx = Math.sin(rad), dy = -Math.cos(rad);
  const k = 1 / (Math.abs(dx) + Math.abs(dy));
  const a = dx * k, b = dy * k, d = -dy * k, e = dx * k;
  const T = THEMES[CUR];
  const stops = p.g.slice().sort((q, w) => q[1] - w[1]).map(s => {
    const rgb = hexRGB(s[0][0] === '#' ? s[0] : T[s[0]]);
    return { position: s[1], color: { r: rgb.r, g: rgb.g, b: rgb.b, a: s[2] == null ? 1 : s[2] } };
  });
  return { type: 'GRADIENT_LINEAR', gradientTransform: [[a, b, .5 - .5 * (a + b)], [d, e, .5 - .5 * (d + e)]], gradientStops: stops };
}
function paint(p) {
  if (typeof p === 'string') return solid(p);
  if (p.art) return { type: 'IMAGE', imageHash: HASH[p.art], scaleMode: 'FILL' };
  if (p.g) return gradient(p);
  if (p.c) return solid(p.c, p.o);
  throw new Error('Непонятная заливка');
}
const paints = f => !f ? [] : (Array.isArray(f) ? f : [f]).map(paint);

const shadowEffects = list => list.map(s => { const rgb = hexRGB(s.c[0] === '#' ? s.c : THEMES[CUR][s.c]); return { type: 'DROP_SHADOW', color: { r: rgb.r, g: rgb.g, b: rgb.b, a: s.o }, offset: { x: 0, y: s.y }, radius: s.b, spread: 0, visible: true, blendMode: 'NORMAL' }; });

// ─── Sizing and placement ───────────────────────────────────────────────────
function sized(ir, axis) {
  if (!ir) return false;
  if (axis === 'h') return ir.w != null || (ir.grow && ir._pdir === 'h');
  return ir.h != null || (ir.grow && ir._pdir === 'v');
}

// Called right after the node is appended: only now FILL and absolute position are legal.
function place(node, n, parentIR) {
  const pdir = parentIR && parentIR.dir;
  const auto = !!pdir;
  if (n.x != null || n.y != null || !pdir) {
    if (auto) node.layoutPositioning = 'ABSOLUTE';
    node.x = n.x || 0; node.y = n.y || 0;
    return;
  }
  if (n.grow) {
    if (sized(parentIR, pdir)) { node.layoutGrow = 1; if (pdir === 'h') node.layoutSizingHorizontal = 'FILL'; else node.layoutSizingVertical = 'FILL'; }
  }
  if (n.w === 'fill' && sized(parentIR, 'h')) {
    if (n.t === 't') node.textAutoResize = 'HEIGHT';
    node.layoutSizingHorizontal = 'FILL';
  }
  if (n.h === 'fill' && sized(parentIR, 'v')) node.layoutSizingVertical = 'FILL';
}

function bindNum(node, field, table, val) {
  if (!BIND || !table[val]) return;
  try { node.setBoundVariable(field, table[val]); } catch (e) { /* keep the raw number */ }
}

function applyFrame(f, n) {
  f.fills = paints(n.fill);
  f.clipsContent = !!n.clip;
  if (n.dir) {
    f.layoutMode = n.dir === 'h' ? 'HORIZONTAL' : 'VERTICAL';
    f.primaryAxisSizingMode = 'AUTO'; f.counterAxisSizingMode = 'AUTO';
    f.primaryAxisAlignItems = JC[n.jc] || 'MIN';
    f.counterAxisAlignItems = AI[n.ai] || 'MIN';
    if (n.gap) { f.itemSpacing = n.gap; bindNum(f, 'itemSpacing', SCALE.s, n.gap); }
    if (n.p != null) {
      const p = Array.isArray(n.p) ? n.p : [n.p];
      const [t, r, b, l] = p.length === 1 ? [p[0], p[0], p[0], p[0]] : p.length === 2 ? [p[0], p[1], p[0], p[1]] : p;
      f.paddingTop = t; f.paddingRight = r; f.paddingBottom = b; f.paddingLeft = l;
      [['paddingTop', t], ['paddingRight', r], ['paddingBottom', b], ['paddingLeft', l]].forEach(q => bindNum(f, q[0], SCALE.s, q[1]));
    }
    if (n.wrap) { f.layoutWrap = 'WRAP'; if (n.gapY != null) f.counterAxisSpacing = n.gapY; }
  }
  if (n.r != null) {
    if (Array.isArray(n.r)) { [f.topLeftRadius, f.topRightRadius, f.bottomRightRadius, f.bottomLeftRadius] = n.r; }
    else { f.cornerRadius = n.r; ['topLeftRadius', 'topRightRadius', 'bottomLeftRadius', 'bottomRightRadius'].forEach(q => bindNum(f, q, SCALE.r, n.r)); }
  }
  if (n.stroke) { f.strokes = [paint(n.stroke.c)]; f.strokeWeight = n.stroke.w; f.strokeAlign = 'INSIDE'; if (n.stroke.dash) f.dashPattern = [8, 6]; }
  const fx = [];
  if (n.shadow) fx.push(...shadowEffects(n.shadow));
  if (n.blur) fx.push({ type: 'LAYER_BLUR', blurType: 'NORMAL', radius: n.blur, visible: true });
  if (fx.length) f.effects = fx;
  if (n.op != null) f.opacity = n.op;
  sizeFrame(f, n);
}

function sizeFrame(f, n) {
  const W = typeof n.w === 'number' ? n.w : null, Ht = typeof n.h === 'number' ? n.h : null;
  if (n.dir) {
    if (W != null || Ht != null) f.resize(W != null ? W : Math.max(f.width, .01), Ht != null ? Ht : Math.max(f.height, .01));
    f.layoutSizingHorizontal = W != null ? 'FIXED' : 'HUG';
    f.layoutSizingVertical = Ht != null ? 'FIXED' : 'HUG';
  } else {
    f.resize(W != null ? Math.max(W, .01) : 100, Ht != null ? Math.max(Ht, .01) : 100);
  }
}

function nameOf(n, fallback) { return n.n || fallback; }

function buildPathNode(n) {
  const attrs = n.stroke ? `fill="none" stroke="#000000" stroke-width="${n.stroke.w}" stroke-linecap="round" stroke-linejoin="round"` : 'fill="#000000"';
  const f = figma.createNodeFromSvg(`<svg width="${n.w}" height="${n.h}" viewBox="0 0 ${n.w} ${n.h}" xmlns="http://www.w3.org/2000/svg"><path d="${n.d}" ${attrs}/></svg>`);
  f.name = nameOf(n, 'shape'); f.fills = []; f.clipsContent = false;
  const p = n.stroke ? [paint(n.stroke.c)] : paints(n.fill);
  f.children.forEach(v => {
    if (n.stroke) { v.fills = []; v.strokes = p; v.strokeWeight = n.stroke.w; try { v.strokeCap = 'ROUND'; } catch (e) { /* mixed vertices */ } }
    else { v.fills = p; v.strokes = []; }
  });
  if (n.op != null) f.opacity = n.op;
  return f;
}

function buildIconNode(n) {
  const comp = ICON[n.ic];
  if (!comp) throw new Error('Нет значка ' + n.ic);
  const inst = comp.createInstance();
  inst.name = nameOf(n, n.ic);
  inst.resize(n.sz, n.sz);
  const p = [paint(n.c)];
  inst.children.forEach(v => { v.fills = p; });
  return inst;
}

async function buildTextNode(n) {
  const t = figma.createText();
  await t.setTextStyleIdAsync(STYLES[n.st]);
  t.characters = n.s;
  t.name = nameOf(n, n.s.slice(0, 24).replace(/\n/g, ' '));
  t.fills = [paint(n.c)];
  if (n.align) t.textAlignHorizontal = { c: 'CENTER', r: 'RIGHT', l: 'LEFT' }[n.align];
  if (n.op != null) t.opacity = n.op;
  if (typeof n.w === 'number') { t.textAutoResize = 'HEIGHT'; t.resize(n.w, t.height); }
  else if (n.w === 'fill') t.textAutoResize = 'HEIGHT';
  if (n.maxLines) { t.textTruncation = 'ENDING'; t.maxLines = n.maxLines; }
  return t;
}

function variantKey(comp, v) {
  const d = COMPS[comp];
  return Object.keys(d.variants).map(k => `${k}=${v[k] != null ? v[k] : d.variants[k][0]}`).join(', ');
}

// Sublayer lookups stop at the first match, the same way the HTML preview resolves names.
const findByName = (root, name, type) => root.findOne(x => x.name === name && (!type || x.type === type));
function ownProp(inst, key) {
  const props = inst.componentProperties || {};
  return Object.keys(props).find(k => k.split('#')[0] === key);
}
function setText(inst, key, val) {
  const own = ownProp(inst, key);
  if (own) { inst.setProperties({ [own]: val }); return; }
  const nested = inst.findAll(x => x.type === 'INSTANCE');
  for (const q of nested) { const k = ownProp(q, key); if (k) { q.setProperties({ [k]: val }); return; } }
  const t = findByName(inst, key, 'TEXT');
  if (t) t.characters = val;
}
// Plugin data doesn't reach instance sublayers, so nested variant swaps are declared here.
const SWAPPABLE = { like: 'LikePill' };
function vectorOf(node) { return node.children && node.children.length === 1 && node.children[0].type === 'VECTOR' ? node.children[0] : node; }

function applyOverrides(inst, ov) {
  Object.entries(ov.sw || {}).forEach(([name, v]) => {
    const q = findByName(inst, name, 'INSTANCE');
    const def = SWAPPABLE[name];
    if (q && def) q.swapComponent(VARIANTS[def][variantKey(def, v)]);
  });
  Object.entries(ov.ic || {}).forEach(([name, ic]) => {
    const q = findByName(inst, name, 'INSTANCE');
    if (!q) return;
    const keep = q.children[0].fills;
    q.swapComponent(ICON[ic]);
    q.children.forEach(v => { v.fills = keep; });
  });
  Object.entries(ov.txt || {}).forEach(([k, v]) => { if (v !== '') setText(inst, k, v); });
  Object.entries(ov.art || {}).forEach(([k, a]) => { const q = findByName(inst, k); if (q) vectorOf(q).fills = [paint(art(a))]; });
  (ov.hide || []).forEach(k => { const q = findByName(inst, k); if (q) q.visible = false; });
}

function retheme(root) {
  if (CUR === 'M3E Dark') return;
  const map = VARS[CUR];
  const fix = n => {
    ['fills', 'strokes'].forEach(prop => {
      if (!(prop in n)) return;
      const list = n[prop];
      if (!Array.isArray(list) || !list.some(p => p.boundVariables && p.boundVariables.color)) return;
      n[prop] = list.map(p => {
        const al = p.boundVariables && p.boundVariables.color;
        const tok = al && IDNAME[al.id];
        return tok && map[tok] ? figma.variables.setBoundVariableForPaint(p, 'color', map[tok]) : p;
      });
    });
    if ('children' in n) n.children.forEach(fix);
  };
  fix(root);
}

async function build(n, parent, parentIR) {
  if (n.hidden) return null;
  if (parentIR) n._pdir = parentIR.dir;
  let node;
  if (n.t === 'u') {
    const comp = VARIANTS[n.comp] && VARIANTS[n.comp][variantKey(n.comp, n.v)];
    if (!comp) throw new Error(`Нет компонента ${n.comp} (${variantKey(n.comp, n.v)})`);
    node = comp.createInstance();
    node.name = n.n || n.comp;
    parent.appendChild(node);
    const W = typeof n.w === 'number' ? n.w : null, Ht = typeof n.h === 'number' ? n.h : null;
    if (W != null || Ht != null) node.resize(W != null ? W : node.width, Ht != null ? Ht : node.height);
    place(node, n, parentIR);
    applyOverrides(node, n.ov || {});
    retheme(node);
    if (n.op != null) node.opacity = n.op;
    return node;
  }
  if (n.t === 'i') { node = buildIconNode(n); parent.appendChild(node); place(node, n, parentIR); return node; }
  if (n.t === 't') { node = await buildTextNode(n); parent.appendChild(node); place(node, n, parentIR); return node; }
  if (n.t === 'p') { node = buildPathNode(n); parent.appendChild(node); place(node, n, parentIR); return node; }
  node = figma.createFrame();
  node.name = nameOf(n, 'frame');
  parent.appendChild(node);
  applyFrame(node, n);
  place(node, n, parentIR);
  for (const k of n.kids || []) await build(k, node, n);
  return node;
}

// ─── Components ─────────────────────────────────────────────────────────────
function product(variants) {
  const keys = Object.keys(variants);
  let out = [{}];
  keys.forEach(k => { out = out.flatMap(o => variants[k].map(v => Object.assign({}, o, { [k]: v }))); });
  return out;
}
function ownTexts(node, acc) {
  (node.children || []).forEach(k => {
    if (k.type === 'TEXT') acc.push(k);
    else if (k.type !== 'INSTANCE') ownTexts(k, acc);
  });
  return acc;
}

let shelfX = 0, shelfY = 0, shelfH = 0;
const SHELF_W = 3400;
function shelf(node, gap) {
  if (shelfX > 0 && shelfX + node.width > SHELF_W) { shelfX = 0; shelfY += shelfH + 140; shelfH = 0; }
  node.x = shelfX; node.y = shelfY;
  shelfX += node.width + (gap || 100); shelfH = Math.max(shelfH, node.height);
}
const mark = n => { n.setPluginData(GEN_KEY, '1'); return n; };

async function setupArt(page) {
  const lib = mark(figma.createFrame());
  lib.name = 'Обложки-заглушки'; lib.fills = [solid('surface-lowest')]; lib.cornerRadius = 32;
  lib.layoutMode = 'HORIZONTAL'; lib.layoutWrap = 'WRAP'; lib.itemSpacing = 12; lib.counterAxisSpacing = 12;
  lib.paddingTop = lib.paddingBottom = lib.paddingLeft = lib.paddingRight = 24;
  lib.resize(1330, 100); lib.primaryAxisSizingMode = 'FIXED'; lib.counterAxisSizingMode = 'AUTO';
  for (const [k, b64] of Object.entries(ART)) {
    const img = figma.createImage(figma.base64Decode(b64));
    HASH[k] = img.hash;
    const r = figma.createRectangle();
    r.name = k; r.resize(k[0] === 'b' ? 426 : 120, 120); r.cornerRadius = 20;
    r.fills = [{ type: 'IMAGE', imageHash: img.hash, scaleMode: 'FILL' }];
    lib.appendChild(r);
  }
  page.appendChild(lib);
  shelf(lib);
}

async function setupIcons(page) {
  const box = mark(figma.createFrame());
  box.name = 'Значки (Material Symbols)'; box.fills = [solid('surface-lowest')]; box.cornerRadius = 32;
  box.layoutMode = 'HORIZONTAL'; box.layoutWrap = 'WRAP'; box.itemSpacing = 16; box.counterAxisSpacing = 16;
  box.paddingTop = box.paddingBottom = box.paddingLeft = box.paddingRight = 24;
  box.resize(760, 100); box.primaryAxisSizingMode = 'FIXED'; box.counterAxisSizingMode = 'AUTO';
  page.appendChild(box);
  for (const [name, d] of Object.entries(ICONS)) {
    const comp = figma.createComponent();
    comp.name = 'Icon/' + name; comp.resize(24, 24); comp.fills = []; comp.clipsContent = false;
    const svg = figma.createNodeFromSvg(`<svg width="24" height="24" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg"><path d="${d}" fill="#000000"/></svg>`);
    [...svg.children].forEach(v => { comp.appendChild(v); v.name = 'glyph'; v.constraints = { horizontal: 'SCALE', vertical: 'SCALE' }; v.fills = [solid('on-surface')]; });
    svg.remove();
    box.appendChild(comp);
    ICON[name] = comp;
  }
  shelf(box);
}

async function setupComponents(page) {
  for (const d of Object.values(COMPS)) {
    await progress('Компонент: ' + d.name);
    try {
    const combos = product(d.variants), made = [];
    VARIANTS[d.name] = {};
    BIND = true;
    for (const v of combos) {
      const ir = d.build(v);
      const comp = mark(figma.createComponent());
      comp.name = combos.length > 1 || Object.keys(d.variants).length ? variantKey(d.name, v) : d.name;
      page.appendChild(comp);
      applyFrame(comp, ir);
      for (const k of ir.kids || []) await build(k, comp, ir);
      VARIANTS[d.name][variantKey(d.name, v)] = comp;
      made.push(comp);
    }
    BIND = false;
    let owner = made[0];
    if (Object.keys(d.variants).length) {
      const set = figma.combineAsVariants(made, page);
      set.name = d.name;
      set.fills = [solid('surface-lowest')]; set.cornerRadius = 32; set.strokes = [];
      const cw = Math.max(...made.map(m => m.width)), ch = Math.max(...made.map(m => m.height));
      const cols = cw > 800 ? 1 : cw > 300 ? 3 : 6;
      // A plain grid: variants keep their own sizes, the set just wraps around them.
      made.forEach((m, i) => { m.x = 32 + (i % cols) * (cw + 24); m.y = 32 + Math.floor(i / cols) * (ch + 24); });
      set.resizeWithoutConstraints(64 + cols * cw + (cols - 1) * 24, 64 + Math.ceil(made.length / cols) * (ch + 24) - 24);
      owner = set;
    } else {
      owner.name = d.name;
    }
    if (d.desc) owner.description = d.desc;
    // A text becomes a component property only when every variant agrees on its default.
    const groups = {};
    made.forEach(m => ownTexts(m, []).forEach(t => { (groups[t.name] = groups[t.name] || []).push(t); }));
    Object.entries(groups).forEach(([name, list]) => {
      if (new Set(list.map(t => t.characters)).size !== 1) return;
      const key = owner.addComponentProperty(name, 'TEXT', list[0].characters);
      list.forEach(t => { t.componentPropertyReferences = { characters: key }; });
    });
    mark(owner);
    shelf(owner);
    } catch (e) {
      BIND = false;
      ERRORS.push(`Компонент ${d.name}: ${e.message}`);
      figma.ui.postMessage({ l: ERRORS.join('\n') });
    }
  }
}

// ─── Pages ──────────────────────────────────────────────────────────────────
async function clean(page) {
  await page.loadAsync();
  [...page.children].forEach(n => { if (n.getPluginData(GEN_KEY) === '1' || n.name === 'Art library') n.remove(); });
}

async function heading(page, text, x, y) {
  const t = mark(figma.createText());
  await t.setTextStyleIdAsync(STYLES['Display/L']);
  t.characters = text;
  t.fills = [{ type: 'SOLID', color: { r: 1, g: .42, b: .165 } }];
  t.x = x; t.y = y;
  page.appendChild(t);
  return t;
}

async function renderList(page, list, x0, y0, perRow) {
  let x = x0, y = y0, rowH = 0, col = 0;
  for (const scr of list) {
    await progress(scr.n);
    CUR = scr.theme || 'M3E Dark';
    try {
      const f = await build(scr, page, null);
      mark(f);
      f.x = x; f.y = y;
      if (scr.r) f.cornerRadius = scr.r;
      x += f.width + 96; rowH = Math.max(rowH, f.height); col++;
      if (col >= perRow) { col = 0; x = x0; y += rowH + 96; rowH = 0; }
    } catch (e) {
      ERRORS.push(`${scr.n}: ${e.message}`);
      figma.ui.postMessage({ l: ERRORS.join('\n') });
    }
    CUR = 'M3E Dark';
  }
  return col === 0 ? y : y + rowH + 96;
}

async function main() {
  figma.showUI(PROGRESS_HTML, { width: 380, height: 260, title: 'SC Desktop: генерация' });
  await progress('Шрифты…');
  await setupFonts();
  await progress('Переменные и стили…');
  await setupVariables();
  await setupStyles();

  const pages = [...figma.root.children];
  const names = ['① Основы', '② Компоненты', '③ Экраны'];
  while (pages.length < 3) { try { pages.push(figma.createPage()); } catch (e) { pages.push(pages[pages.length - 1]); } }
  for (let i = 0; i < 3; i++) { pages[i].name = names[i]; await clean(pages[i]); }

  await figma.setCurrentPageAsync(pages[1]);
  await progress('Обложки и значки…');
  await setupArt(pages[1]);
  await setupIcons(pages[1]);
  await setupComponents(pages[1]);

  await figma.setCurrentPageAsync(pages[0]);
  await renderList(pages[0], BOARDS(), 0, 0, 2);

  await figma.setCurrentPageAsync(pages[2]);
  let y = 0;
  for (const [title, list] of FLOWS()) {
    await heading(pages[2], title, 0, y);
    y = await renderList(pages[2], list, 0, y + 110, 5) + 80;
  }

  const fonts = FONT_SUBS.size ? `В Figma нет шрифтов: ${[...FONT_SUBS].join(', ')}. Вместо них использован Roboto Flex или Inter.` : '';
  const summary = ERRORS.length ? `Готово, но с ошибками: ${ERRORS.length}. Скопируйте список ниже.` : fonts ? 'Готово, но не все шрифты нашлись.' : 'Готово. Окно можно закрыть.';
  figma.viewport.scrollAndZoomIntoView(pages[2].children.slice(0, 6));
  figma.ui.postMessage({ m: summary, l: [fonts, ...ERRORS].filter(Boolean).join('\n') });
  if (!ERRORS.length && !fonts) figma.closePlugin('SC Desktop: дизайн создан');
}

main().catch(e => { figma.ui.postMessage({ m: 'Ошибка генерации', l: (e && (e.stack || e.message)) + '\n' + ERRORS.join('\n') }); });
