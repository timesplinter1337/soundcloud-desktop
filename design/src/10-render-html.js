// HTML renderer for the preview: maps the scene to flexbox the way Figma maps it to auto layout.

function esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;'); }
const hexA = (hex, o) => { const n = parseInt(hex.slice(1), 16); return `rgba(${n >> 16},${(n >> 8) & 255},${n & 255},${o == null ? 1 : o})`; };

// Expands a component instance into a copy of its tree with overrides applied.
function variantOf(comp, v) {
  const d = COMPS[comp], out = {};
  Object.keys(d.variants).forEach(k => { out[k] = v[k] != null ? String(v[k]) : d.variants[k][0]; });
  return out;
}
function walkIR(n, fn) { fn(n); (n.kids || []).forEach(k => walkIR(k, fn)); }
function findIR(n, name) { let hit = null; walkIR(n, x => { if (!hit && x.n === name) hit = x; }); return hit; }
function expand(u) {
  const tree = JSON.parse(JSON.stringify(COMPS[u.comp].build(variantOf(u.comp, u.v))));
  const deep = n => { (n.kids || []).forEach((k, i) => { if (k.t === 'u') n.kids[i] = expand(k); deep(n.kids[i]); }); };
  deep(tree);
  const ov = u.ov || {};
  Object.keys(ov.sw || {}).forEach(name => {
    walkIR(tree, x => { if (x.n === name && x._u) { const e = expand({ comp: x._u, v: ov.sw[name], ov: x._ov }); Object.assign(x, e); } });
  });
  Object.keys(ov.txt || {}).forEach(k => { const x = findIR(tree, k); if (x && x.t === 't') x.s = ov.txt[k]; });
  Object.keys(ov.ic || {}).forEach(k => { const x = findIR(tree, k); if (x && x.t === 'i') x.ic = ov.ic[k]; });
  Object.keys(ov.art || {}).forEach(k => { const x = findIR(tree, k); if (x) x.fill = art(ov.art[k]); });
  (ov.hide || []).forEach(k => { const x = findIR(tree, k); if (x) x.hidden = true; });
  ['x', 'y', 'w', 'h', 'grow', 'n', 'op', 'rot'].forEach(k => { if (u[k] != null) tree[k] = u[k]; });
  tree._u = u.comp; tree._ov = u.ov;
  return tree;
}

function cssPaint(p, th) {
  if (!p) return null;
  if (typeof p === 'string') return th[p] || p;
  if (p.c) return hexA(th[p.c] || p.c, p.o);
  if (p.g) {
    const stops = p.g.map(s => { const col = typeof s[0] === 'string' ? (s[0][0] === '#' ? s[0] : th[s[0]]) : '#000000'; return `${hexA(col, s[2] == null ? 1 : s[2])} ${s[1] * 100}%`; });
    return `linear-gradient(${p.a == null ? 180 : p.a}deg, ${stops.join(',')})`;
  }
  return null;
}

let uid = 0;
function html(n, th, parent) {
  if (n.t === 'u') n = expand(n);
  if (n.hidden) return '';
  const st = [];
  const pdir = parent && parent.dir;
  const absolute = n.x != null || n.y != null || (parent && !parent.dir);
  if (absolute) { st.push('position:absolute', `left:${n.x || 0}px`, `top:${n.y || 0}px`); }
  const size = (val, axis) => {
    const prop = axis === 'h' ? 'width' : 'height';
    if (typeof val === 'number') { st.push(`${prop}:${val}px`); return; }
    if (val === 'fill') {
      if (pdir === axis) st.push('flex:1 1 0', `min-${prop}:0`);
      else st.push('align-self:stretch');
    }
  };
  if (n.grow && pdir) st.push('flex:1 1 0', pdir === 'h' ? 'min-width:0' : 'min-height:0');
  size(n.w, 'h'); size(n.h, 'v');
  if (!n.grow && n.w !== 'fill' && pdir === 'h') st.push('flex-shrink:0');
  if (!n.grow && n.h !== 'fill' && pdir === 'v') st.push('flex-shrink:0');
  if (n.op != null) st.push(`opacity:${n.op}`);
  if (n.rot) st.push(`transform:rotate(${n.rot}deg)`);
  if (n.blur) st.push(`filter:blur(${n.blur}px)`);

  if (n.t === 't') {
    const [fam, sty, sz, lh, ls] = TYPE[n.st];
    st.push(`font-family:'${fam}','Roboto Flex',sans-serif`, `font-weight:${WEIGHT[sty]}`, `font-size:${sz}px`, `line-height:${lh}px`, `letter-spacing:${ls / 100}em`, `color:${cssPaint(n.c, th)}`);
    if (n.align) st.push(`text-align:${{ c: 'center', r: 'right', l: 'left' }[n.align]}`);
    if (n.w == null) st.push('white-space:pre');
    else st.push('white-space:pre-wrap');
    if (n.maxLines) st.push('overflow:hidden', 'display:-webkit-box', '-webkit-box-orient:vertical', `-webkit-line-clamp:${n.maxLines}`);
    return `<div class="t" style="${st.join(';')}">${esc(n.s)}</div>`;
  }
  if (n.t === 'i') {
    st.push(`width:${n.sz}px`, `height:${n.sz}px`, 'flex-shrink:0', 'display:block');
    return `<svg viewBox="0 0 24 24" style="${st.join(';')}"><path d="${ICONS[n.ic]}" fill="${cssPaint(n.c, th)}"/></svg>`;
  }
  if (n.t === 'p') {
    st.push(`width:${n.w}px`, `height:${n.h}px`, 'display:block', 'overflow:visible');
    const id = 'x' + (++uid);
    let inner;
    if (n.stroke) {
      inner = `<path d="${n.d}" fill="none" stroke="${cssPaint(n.stroke.c, th)}" stroke-width="${n.stroke.w}" stroke-linecap="round" stroke-linejoin="round"/>`;
    } else if (n.fill && n.fill.art) {
      inner = `<clipPath id="${id}"><path d="${n.d}"/></clipPath><image href="${ART_URL(n.fill.art)}" width="${n.w}" height="${n.h}" preserveAspectRatio="xMidYMid slice" clip-path="url(#${id})"/>`;
    } else {
      inner = `<path d="${n.d}" fill="${cssPaint(n.fill, th) || 'none'}"/>`;
    }
    return `<svg viewBox="0 0 ${n.w} ${n.h}" style="${st.join(';')}">${inner}</svg>`;
  }
  // Frame
  st.push('box-sizing:border-box');
  if (n.dir) {
    st.push('display:flex', `flex-direction:${n.dir === 'h' ? 'row' : 'column'}`);
    if (n.gap) st.push(`gap:${n.gap}px`);
    st.push(`align-items:${{ c: 'center', e: 'flex-end', s: 'flex-start' }[n.ai] || 'flex-start'}`);
    st.push(`justify-content:${{ c: 'center', e: 'flex-end', sb: 'space-between', s: 'flex-start' }[n.jc] || 'flex-start'}`);
    if (n.wrap) { st.push('flex-wrap:wrap'); if (n.gapY != null) st.push(`row-gap:${n.gapY}px`); }
  }
  if (!absolute) st.push('position:relative');
  if (n.p != null) { const p = Array.isArray(n.p) ? n.p : [n.p]; st.push(`padding:${p.map(v => v + 'px').join(' ')}`); }
  if (n.r != null) { st.push(`border-radius:${(Array.isArray(n.r) ? n.r : [n.r]).map(v => v + 'px').join(' ')}`); }
  if (n.clip) st.push('overflow:hidden');
  const fills = Array.isArray(n.fill) ? n.fill : n.fill ? [n.fill] : [];
  const bg = [];
  fills.slice().reverse().forEach(f => {
    if (f.art) bg.push(`url(${ART_URL(f.art)}) center/cover no-repeat`);
    else if (f.g) bg.push(cssPaint(f, th));
    else { const col = cssPaint(f, th); bg.push(`linear-gradient(${col},${col})`); }
  });
  if (bg.length) st.push(`background:${bg.join(',')}`);
  const shadows = [];
  if (n.stroke && n.stroke.dash) st.push(`outline:${n.stroke.w}px dashed ${cssPaint(n.stroke.c, th)}`, `outline-offset:-${n.stroke.w}px`);
  else if (n.stroke) shadows.push(`inset 0 0 0 ${n.stroke.w}px ${cssPaint(n.stroke.c, th)}`);
  (n.shadow || []).forEach(s => shadows.push(`0 ${s.y}px ${s.b}px ${hexA(th[s.c] || s.c, s.o)}`));
  if (shadows.length) st.push(`box-shadow:${shadows.join(',')}`);
  const kids = (n.kids || []).map(k => html(k, th, n)).join('');
  return `<div style="${st.join(';')}" data-n="${esc(n.n || '')}">${kids}</div>`;
}
