// Runs figma-plugin/code.js against a strict mock of the Plugin API. It catches crashes and
// the rule violations listed here; it cannot judge how Figma really renders the result.
const fs = require('fs'), path = require('path'), vm = require('vm');

let nextId = 1, nodes = 0;
const count = {};
const loaded = new Set();
const fontKey = f => f.family + '/' + f.style;

class Node {
  constructor(type) { this.type = type; this.id = '1:' + nextId++; this.name = type; this.parent = null; this.children = []; this._pd = {}; this.width = 100; this.height = 100; this.x = 0; this.y = 0; nodes++; count[type] = (count[type] || 0) + 1; this.visible = true; this.opacity = 1; }
  appendChild(k) { if (k.parent) k.parent.children.splice(k.parent.children.indexOf(k), 1); k.parent = this; this.children.push(k); }
  remove() { if (this.parent) this.parent.children.splice(this.parent.children.indexOf(this), 1); this.parent = null; }
  resizeWithoutConstraints(w, h) { this.resize(w, h); }
  resize(w, h) { if (!(w > 0 && h > 0)) throw new Error(`resize(${w},${h}) on ${this.name}`); this.width = w; this.height = h; }
  setPluginData(k, v) { this._pd[k] = v; }
  getPluginData(k) { return this._pd[k] || ''; }
  findAll(fn) { const out = []; const w = n => n.children.forEach(k => { if (fn(k)) out.push(k); w(k); }); w(this); return out; }
  findOne(fn) { let hit = null; const w = n => { for (const k of n.children) { if (hit) return; if (fn(k)) { hit = k; return; } w(k); } }; w(this); return hit; }
  setBoundVariable(f, v) { if (!v) throw new Error('bind nothing ' + f); }
  get layoutSizingHorizontal() { return this._lh; }
  set layoutSizingHorizontal(v) { this._setSize(v, 'h'); }
  get layoutSizingVertical() { return this._lv; }
  set layoutSizingVertical(v) { this._setSize(v, 'v'); }
  _setSize(v, axis) {
    const parentAuto = this.parent && this.parent.layoutMode && this.parent.layoutMode !== 'NONE';
    if (v === 'FILL' && !parentAuto) throw new Error(`FILL without auto-layout parent: ${this.name}`);
    if (v === 'FILL' && this.layoutPositioning === 'ABSOLUTE') throw new Error(`FILL on absolute: ${this.name}`);
    if (v === 'HUG' && !(this.layoutMode && this.layoutMode !== 'NONE') && this.type !== 'TEXT') throw new Error(`HUG on non-auto node: ${this.name}`);
    if (axis === 'h') this._lh = v; else this._lv = v;
  }
  set layoutPositioning(v) { if (v === 'ABSOLUTE' && !(this.parent && this.parent.layoutMode && this.parent.layoutMode !== 'NONE')) throw new Error(`ABSOLUTE without auto-layout parent: ${this.name}`); this._lp = v; }
  get layoutPositioning() { return this._lp; }
  set layoutWrap(v) { if (!(this.layoutMode === 'HORIZONTAL' || this.layoutMode === 'VERTICAL')) throw new Error('wrap without layoutMode'); this._wrap = v; }
  get layoutWrap() { return this._wrap; }
  set fills(v) { if (!Array.isArray(v)) throw new Error('fills not array on ' + this.name); v.forEach(p => { if (p.type === 'IMAGE' && !p.imageHash) throw new Error('image fill without hash on ' + this.name); if (p.type === 'SOLID' && p.color.a !== undefined) throw new Error('alpha in solid'); }); this._fills = v; }
  get fills() { return this._fills || []; }
  set strokes(v) { if (!Array.isArray(v)) throw new Error('strokes not array'); this._strokes = v; }
  get strokes() { return this._strokes || []; }
  set effects(v) { this._fx = v; }
  get effects() { return this._fx || []; }
}
class Text extends Node {
  constructor() { super('TEXT'); this._style = null; this.textAutoResize = 'WIDTH_AND_HEIGHT'; }
  async setTextStyleIdAsync(id) { const st = STYLES.find(s => s.id === id); if (!st) throw new Error('unknown text style ' + id); if (!loaded.has(fontKey(st.fontName))) throw new Error('style font not loaded: ' + fontKey(st.fontName)); this._style = st; }
  set characters(v) { if (!this._style) throw new Error('characters before style'); if (typeof v !== 'string') throw new Error('characters not string'); this._c = v; }
  get characters() { return this._c; }
  set componentPropertyReferences(v) { this._ref = v; }
  get componentPropertyReferences() { return this._ref; }
}
class Component extends Node {
  constructor() { super('COMPONENT'); this._props = {}; this.description = ''; }
  createInstance() {
    const clone = (src, dst) => src.children.forEach(k => { const c = k instanceof Text ? new Text() : k.type === 'INSTANCE' ? new Instance(k.main) : new Node(k.type); Object.assign(c, { name: k.name, width: k.width, height: k.height, _fills: k._fills, _strokes: k._strokes, _style: k._style, _c: k._c, _ref: k._ref }); if (k.type === 'INSTANCE') c.children.length = 0; c.parent = dst; dst.children.push(c); clone(k, c); });
    const inst = new Instance(this);
    inst.children.length = 0;
    clone(this, inst);
    inst.width = this.width; inst.height = this.height;
    return inst;
  }
  addComponentProperty(name, type, val) { if (this.parent && this.parent.type === 'COMPONENT_SET') throw new Error('property on variant ' + name); const k = `${name}#${nextId++}:0`; this._props[k] = { type, value: val }; return k; }
}
class Instance extends Node {
  constructor(main) { super('INSTANCE'); this.main = main; }
  get componentProperties() { const owner = this.main.parent && this.main.parent.type === 'COMPONENT_SET' ? this.main.parent : this.main; return owner._props || {}; }
  setProperties(o) { Object.keys(o).forEach(k => { if (!(k in this.componentProperties)) throw new Error('no property ' + k); }); }
  swapComponent(c) { if (!c || !(c instanceof Component)) throw new Error('swap to non-component on ' + this.name); this.main = c; }
}
class Page extends Node { constructor(n) { super('PAGE'); this.name = n; } async loadAsync() {} }

const STYLES = [], collections = [], variables = [];
const pages = [new Page('Page 1'), new Page('Page 2'), new Page('Page 3')];
let current = pages[0];
const root = { children: pages };
const make = n => { current.appendChild(n); return n; };
const uiLog = [];
const figma = {
  root, get currentPage() { return current; },
  async setCurrentPageAsync(p) { current = p; },
  createPage() { throw new Error('Starter plan: 3 pages'); },
  createFrame: () => make(new Node('FRAME')), createRectangle: () => make(new Node('RECTANGLE')), createText: () => make(new Text()), createComponent: () => make(new Component()),
  createNodeFromSvg(svg) {
    if (!/width="[\d.]+"/.test(svg) || !/viewBox/.test(svg)) throw new Error('bad svg');
    const d = svg.match(/ d="([^"]*)"/)[1];
    if (!d.trim() || /undefined|NaN/.test(d)) throw new Error('bad path: ' + d.slice(0, 60));
    const f = make(new Node('FRAME')); const v = new Node('VECTOR'); f.appendChild(v); return f;
  },
  createImage(b) { if (!b || !b.length) throw new Error('empty image'); return { hash: 'h' + nextId++ }; },
  base64Decode: s => Buffer.from(s, 'base64'),
  combineAsVariants(list, parent) { if (!list.length) throw new Error('nothing to combine'); const names = new Set(list.map(c => c.name)); if (names.size !== list.length) throw new Error('duplicate variant names: ' + list[0].name); const s = new Component(); s.type = 'COMPONENT_SET'; count.COMPONENT = count.COMPONENT - 1; s.parent = null; parent.appendChild(s); list.forEach(c => s.appendChild(c)); return s; },
  async listAvailableFontsAsync() { const out = []; for (const [fam, sts] of Object.entries({ 'Unbounded': ['Black', 'Bold', 'SemiBold'], 'Google Sans': ['Regular', 'Medium', 'SemiBold', 'Bold'], 'Inter': ['Regular'] })) sts.forEach(style => out.push({ fontName: { family: fam, style } })); return out; },
  async loadFontAsync(f) { loaded.add(fontKey(f)); },
  async getLocalTextStylesAsync() { return STYLES; },
  createTextStyle() { const s = { id: 'S:' + nextId++, name: '' }; STYLES.push(s); return s; },
  variables: {
    async getLocalVariableCollectionsAsync() { return collections; },
    async getLocalVariablesAsync() { return variables; },
    createVariableCollection(name) { const c = { id: 'C' + nextId++, name, modes: [{ modeId: 'm' + nextId++ }] }; collections.push(c); return c; },
    createVariable(name, col, type) { const v = { id: 'V' + nextId++, name, variableCollectionId: col.id, resolvedType: type, setValueForMode(m, val) { if (type === 'COLOR' && (val.r > 1 || val.g > 1 || val.b > 1 || Number.isNaN(val.r))) throw new Error('bad color ' + name); } }; variables.push(v); return v; },
    setBoundVariableForPaint(p, f, v) { if (!v) throw new Error('bind nothing'); return Object.assign({}, p, { boundVariables: { color: { id: v.id } } }); },
  },
  showUI() {}, ui: { postMessage(m) { uiLog.push(m); } },
  viewport: { scrollAndZoomIntoView() {} }, closePlugin(m) { uiLog.push({ closed: m }); },
};

const code = fs.readFileSync(path.join(__dirname, 'figma-plugin', 'code.js'), 'utf8');
const ctx = vm.createContext({ figma, setTimeout, console, Promise, Math, JSON, Object, Array, Set, Map, Number, String, parseInt, Error });
vm.runInContext(code, ctx);

setTimeout(function check() {
  const last = uiLog.filter(m => m.m || m.closed).pop();
  if (last && (last.closed || /Готово|Ошибка генерации/.test(last.m || ''))) {
    const errors = uiLog.filter(m => m.l).pop();
    console.log(JSON.stringify(last), '\nnodes', nodes, count);
    console.log('pages', pages.map(p => `${p.name}: ${p.children.length}`).join(' | '));
    if (errors) console.log(errors.l);
    return;
  }
  setTimeout(check, 200);
}, 200);
