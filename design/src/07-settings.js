// Settings: a hub of category tiles and one screen per category, with a side list to jump around.

Object.assign(ICONS, {
  sparkle: "M19 9l1.25-2.75L23 5l-2.75-1.25L19 1l-1.25 2.75L15 5l2.75 1.25L19 9zm-7.5.5L9 4 6.5 9.5 1 12l5.5 2.5L9 20l2.5-5.5L17 12l-5.5-2.5zM19 15l-1.25 2.75L15 19l2.75 1.25L19 23l1.25-2.75L23 19l-2.75-1.25L19 15z",
  category: "M12 2l-5.5 9h11L12 2zm5.5 11c-2.49 0-4.5 2.01-4.5 4.5s2.01 4.5 4.5 4.5 4.5-2.01 4.5-4.5-2.01-4.5-4.5-4.5zM3 21.5h8v-8H3v8z",
  title: "M5 4v3h5.5v12h3V7H19V4H5z",
  "graphic-eq": "M7 18h2V6H7v12zm4 4h2V2h-2v20zm-8-8h2v-4H3v4zm12 4h2V6h-2v12zm4-8v4h2v-4h-2z",
  equalizer: "M10 20h4V4h-4v16zm-6 0h4v-8H4v8zM16 9v11h4V9h-4z",
  speed: "M20.38 8.57l-1.23 1.85a8 8 0 0 1-.22 7.58H5.07A8 8 0 0 1 15.58 6.85l1.85-1.23A10 10 0 0 0 3.35 19a2 2 0 0 0 1.72 1h13.85a2 2 0 0 0 1.74-1 10 10 0 0 0-.27-10.44zm-9.79 6.84a2 2 0 0 0 2.83 0l5.66-8.49-8.49 5.66a2 2 0 0 0 0 2.83z",
  dashboard: "M3 13h8V3H3v10zm0 8h8v-6H3v6zm10 0h8V11h-8v10zm0-18v6h8V3h-8z",
  window: "M19 4H5a2 2 0 0 0-2 2v12c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2zm0 14H5V8h14v10z",
  storage: "M2 20h20v-4H2v4zm2-3h2v2H4v-2zM2 4v4h20V4H2zm4 3H4V5h2v2zm-4 7h20v-4H2v4zm2-3h2v2H4v-2z",
  download: "M19 9h-4V3H9v6H5l7 7 7-7zM5 18v2h14v-2H5z",
  upload: "M9 16h6v-6h4l-7-7-7 7h4v6zm-4 2h14v2H5v-2z",
  contrast: "M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm0 18V4c4.41 0 8 3.59 8 8s-3.59 8-8 8z",
  dock: "M21 3H3c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h18c1.1 0 2-.9 2-2V5c0-1.1-.9-2-2-2zm0 16H3v-3h18v3z",
  eyedropper: "M20.71 5.63l-2.34-2.34a1 1 0 0 0-1.41 0l-3.12 3.12-1.93-1.91-1.41 1.41 1.42 1.42L3 16.25V21h4.75l8.92-8.92 1.42 1.42 1.41-1.41-1.92-1.92 3.12-3.12a1 1 0 0 0 .01-1.42zM6.92 19L5 17.08l8.06-8.06 1.92 1.92L6.92 19z",
  headphones: "M12 3a9 9 0 0 0-9 9v7c0 1.1.9 2 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H5v-2a7 7 0 0 1 14 0v2h-1a2 2 0 0 0-2 2v3a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-7a9 9 0 0 0-9-9z",
});

Object.assign(TYPE, {
  'Sample/Unbounded': [D, 'Black', 28, 34, -2], 'Sample/Google Sans': [G, 'Bold', 28, 34, 0], 'Sample/Roboto Flex': ['Roboto Flex', 'Bold', 28, 34, 0], 'Sample/Geologica': ['Geologica', 'Bold', 28, 34, 0], 'Sample/Dela Gothic One': ['Dela Gothic One', 'Regular', 28, 34, 0], 'Sample/Onest': ['Onest', 'Bold', 28, 34, 0], 'Sample/Golos Text': ['Golos Text', 'Bold', 28, 34, 0], 'Sample/Rubik': ['Rubik', 'Bold', 28, 34, 0],
});

// ─── Components ─────────────────────────────────────────────────────────────
def('SetNavItem', { sel: ['0', '1'] }, v => H({ w: 232, h: 40, p: [0, 12, 0, 10], gap: 10, ai: 'c', r: 20, fill: v.sel === '1' ? 'primary' : null },
  Ic('palette', 20, v.sel === '1' ? 'on-primary' : 'on-surface-variant', { n: 'icon' }),
  Tx('Категория', v.sel === '1' ? 'Label/L Em' : 'Label/L', v.sel === '1' ? 'on-primary' : 'on-surface-variant', { n: 'label', w: 'fill', maxLines: 1 })), 'Боковой список категорий настроек.');
def('Dropdown', {}, () => H({ h: 44, p: [0, 10, 0, 16], gap: 8, ai: 'c', r: 14, fill: 'surface-high' }, Tx('Значение', 'Label/L', 'on-surface', { n: 'value' }), Ic('chevron-down', 20, 'on-surface-variant', { n: 'icon' })));
def('Radio', { on: ['0', '1'] }, v => F({ w: 24, h: 24, r: 12, stroke: { c: v.on === '1' ? 'primary' : 'outline', w: 2 } }, v.on === '1' && F({ x: 6, y: 6, w: 12, h: 12, r: 6, fill: 'primary' })));

// ─── Controls ───────────────────────────────────────────────────────────────
const Sw = on => U('Switch', { on: on ? '1' : '0' });
const Dd = v => U('Dropdown', {}, { txt: { value: v } });
const Rad = on => U('Radio', { on: on ? '1' : '0' });
const Slid = (w, frac) => H({ w, h: 36, ai: 'c', gap: 3, n: 'slider' }, F({ w: Math.round((w - 10) * frac), h: 14, r: [7, 2, 2, 7], fill: 'primary' }), F({ w: 4, h: 36, r: 2, fill: 'primary', n: 'handle' }), F({ w: 'fill', h: 14, r: [2, 7, 7, 2], fill: 'secondary-container' }));
const Row = (title, sub, right) => H({ w: 'fill', p: [12, 20], gap: 16, ai: 'c', fill: 'surface-low', n: 'setting' }, Vt({ w: 'fill', gap: 0 }, Tx(title, 'Title/M', 'on-surface', { w: 'fill' }), sub && Tx(sub, 'Body/M', 'on-surface-variant', { w: 'fill' })), right);
const RowS = (title, sub, frac, val, w) => Row(title, sub, H({ gap: 10, ai: 'c' }, Slid(w || 240, frac), Tx(val, 'Label/L Em', 'on-surface', { w: 64, align: 'r' })));
const Blk = (title, sub, ...content) => Vt({ w: 'fill', p: title ? [14, 20, 20, 20] : 20, gap: 12, fill: 'surface-low', n: 'setting-block' }, title && Vt({ w: 'fill', gap: 0 }, Tx(title, 'Title/M', 'on-surface', { w: 'fill' }), sub && Tx(sub, 'Body/M', 'on-surface-variant', { w: 'fill' })), content);
function Sec(title, ...items) {
  const list = items.flat(9).filter(Boolean);
  list.forEach((k, i) => { k.r = list.length === 1 ? 24 : i === 0 ? [24, 24, 6, 6] : i === list.length - 1 ? [6, 6, 24, 24] : 6; });
  return Vt({ w: 'fill', gap: 10, n: 'section' }, title && Tx(title, 'Display/XS'), Vt({ w: 'fill', gap: 2 }, list));
}
// Selectable tile: preview on top, caption below, primary outline when chosen.
const Tile = (w, label, preview, sel, sub) => Vt({ w, p: 10, gap: 8, r: 20, fill: sel ? 'secondary-container' : 'surface-container', stroke: sel ? { c: 'primary', w: 2 } : null, n: 'tile' }, preview,
  H({ w: 'fill', gap: 6, ai: 'c' }, sel && Ic('check', 16, 'on-secondary-container'), Tx(label, 'Label/L', sel ? 'on-secondary-container' : 'on-surface', { w: 'fill', maxLines: 1 })), sub && Tx(sub, 'Body/S', sel ? 'on-secondary-container' : 'on-surface-variant', { w: 'fill' }));
const Tiles = (...t) => H({ w: 'fill', wrap: 1, gap: 12, gapY: 12, n: 'tiles' }, t);

// ─── Previews ───────────────────────────────────────────────────────────────
const LOOKS = {
  ember: { low: '#0B0807', surf: '#14100E', high: '#2B2421', p: '#FF6A2A', on: '#1F0800', t: '#F6EBE5', v: '#4A403B', a: 'c01' },
  violet: { low: '#0A0714', surf: '#120E20', high: '#2A2340', p: '#B8A4FF', on: '#1E0F66', t: '#EFEAFF', v: '#453E5E', a: 'c02' },
  acid: { low: '#070A05', surf: '#0D120A', high: '#232B1D', p: '#D4F54A', on: '#1B2300', t: '#EDF3E2', v: '#3F4737', a: 'c05' },
  mono: { low: '#000000', surf: '#0C0C0C', high: '#262626', p: '#F2F2F2', on: '#0C0C0C', t: '#F2F2F2', v: '#404040', a: 'c19' },
  rose: { low: '#12060D', surf: '#1C0B15', high: '#3A1B2C', p: '#FF8FC7', on: '#4A0029', t: '#FFE8F2', v: '#5C3448', a: 'c15' },
  paper: { low: '#EFE3DC', surf: '#FFF8F5', high: '#F6E4DC', p: '#E2500F', on: '#FFFFFF', t: '#231A16', v: '#D8C2BA', a: 'c18' },
  sea: { low: '#03100F', surf: '#081A18', high: '#17302D', p: '#31E0A0', on: '#00382A', t: '#E2F7F0', v: '#2D4A45', a: 'c10' },
  ice: { low: '#050B1A', surf: '#0B1430', high: '#1E2A50', p: '#7FD8F5', on: '#00303F', t: '#E8F4FF', v: '#35426B', a: 'c13' },
};
function MiniApp(L, w, h) {
  const s = w / 300;
  return F({ w, h, r: 14, fill: L.low, clip: 1, n: 'mini-app' },
    Sh('cookie12', 14 * s, 14 * s, L.p, { x: 7 * s, y: 8 * s }),
    [0, 1, 2, 3].map(i => F({ x: 8 * s, y: (34 + i * 18) * s, w: 12 * s, h: 8 * s, r: 4 * s, fill: i === 0 ? L.p : L.v })),
    F({ x: 28 * s, y: 6 * s, w: 266 * s, h: h - 42 * s, r: 10 * s, fill: L.surf, clip: 1, n: 'pane' },
      F({ x: 10 * s, y: 10 * s, w: 158 * s, h: 72 * s, r: 12 * s, fill: L.p, clip: 1 }, Sh('cookie12', 74 * s, 74 * s, art(L.a), { x: 92 * s, y: -6 * s }), F({ x: 10 * s, y: 12 * s, w: 58 * s, h: 8 * s, r: 4 * s, fill: L.on }), F({ x: 10 * s, y: 26 * s, w: 40 * s, h: 8 * s, r: 4 * s, fill: L.on })),
      F({ x: 174 * s, y: 10 * s, w: 82 * s, h: 33 * s, r: 10 * s, fill: L.high }), F({ x: 174 * s, y: 49 * s, w: 82 * s, h: 33 * s, r: 10 * s, fill: L.high }),
      [0, 1, 2, 3, 4].map(i => Sh('squircle', 40 * s, 40 * s, art(['c02', 'c13', 'c11', 'c05', 'c08'][i]), { x: (10 + i * 48) * s, y: 92 * s }))),
    F({ x: 6 * s, y: h - 30 * s, w: 288 * s, h: 26 * s, r: 13 * s, fill: L.high, clip: 1, n: 'dock' }, Sh('cookie9', 20 * s, 20 * s, art(L.a), { x: 3 * s, y: 3 * s }), Sh('cookie12', 20 * s, 20 * s, L.p, { x: 70 * s, y: 3 * s }), Object.assign(Wave(150 * s, 16 * s, 3.2, .42, L.p, L.v, { bar: 1.5, gap: 1.5, n: 'wave' }), { x: 100 * s, y: 5 * s })));
}
function waveKind(kind, w, h, col, rest) {
  const n = Math.floor(w / 5), ps = peaks(n, 3.2), split = n * .42;
  const stroke = (d, color, wt) => P(d.trim(), w, h, { stroke: { c: color, w: wt } });
  const bars = (fn, wt) => { let a = '', b = ''; ps.forEach((p, i) => { const seg = fn(i * 5 + 2, p); if (i < split) a += seg; else b += seg; }); return F({ w, h, n: 'wave-preview' }, stroke(b, rest, wt), stroke(a, col, wt)); };
  if (kind === 'mirror') return bars((x, p) => `M${x} ${fmt(h / 2 - p * h / 2 + 2)} L${x} ${fmt(h / 2 + p * h / 2 - 2)} `, 3);
  if (kind === 'top') return bars((x, p) => `M${x} ${h - 2} L${x} ${fmt(h - 2 - p * (h - 4))} `, 3);
  if (kind === 'thin') return bars((x, p) => `M${x} ${fmt(h / 2 - p * h / 2 + 1)} L${x} ${fmt(h / 2 + p * h / 2 - 1)} `, 1.5);
  if (kind === 'dots') return bars((x, p) => `M${x} ${fmt(h / 2 - p * h / 2 + 2)} L${x} ${fmt(h / 2 - p * h / 2 + 2.01)} `, 3.5);
  if (kind === 'line') {
    let a = '', b = '', li = 0;
    ps.forEach((p, i) => { const pt = `${i * 5 + 2} ${fmt(h / 2 - (p - .4) * h * .7 * (i % 2 ? 1 : -.6))} `; if (i < split) { a += (a ? 'L' : 'M') + pt; li = pt; } else { if (!b) b = 'M' + li; b += 'L' + pt; } });
    return F({ w, h, n: 'wave-preview' }, stroke(b, rest, 2.5), stroke(a, col, 2.5));
  }
  if (kind === 'wavy') return Object.assign(WavyLine(w, .42, col, rest, { h, weight: 4, amp: h * .2, wl: 28 }), { n: 'wave-preview' });
  return bars((x, p) => `M${x} ${fmt(h / 2 - p * h / 2 + 2)} L${x} ${fmt(h / 2 + p * h / 2 - 2)} `, 3);
}
function springCurve(w, h, d, f) {
  let out = '';
  for (let i = 0; i <= 60; i++) { const t = i / 60, v = 1 - Math.exp(-d * t) * Math.cos(f * t); out += `${i ? 'L' : 'M'}${fmt(t * w)} ${fmt(h - 4 - v * (h * .62))} `; }
  return out.trim();
}
function openCurve(pts) {
  let d = `M${fmt(pts[0][0])} ${fmt(pts[0][1])} `;
  for (let i = 0; i < pts.length - 1; i++) { const p0 = pts[Math.max(0, i - 1)], p1 = pts[i], p2 = pts[i + 1], p3 = pts[Math.min(pts.length - 1, i + 2)]; d += `C${fmt(p1[0] + (p2[0] - p0[0]) / 6)} ${fmt(p1[1] + (p2[1] - p0[1]) / 6)} ${fmt(p2[0] - (p3[0] - p1[0]) / 6)} ${fmt(p2[1] - (p3[1] - p1[1]) / 6)} ${fmt(p2[0])} ${fmt(p2[1])} `; }
  return d.trim();
}
// A slimmed dock for the customization previews.
const DockPrev = (w, o) => { o = o || {}; const h = o.h || 72; return H({ w, h, r: o.r == null ? h / 2 : o.r, fill: o.fill || 'surface-high', p: [0, 16, 0, 8], gap: 12, ai: 'c', n: 'dock-preview' },
  Sh('cookie9', h - 16, h - 16, art('c01')), Vt({ w: 120, gap: 0 }, Tx('Тихий прилив', 'Title/S', o.on || 'on-surface', { w: 'fill', maxLines: 1 }), Tx('Мира Соль', 'Body/S', o.onV || 'on-surface-variant', { w: 'fill', maxLines: 1 })),
  IB('previous', 'std', 'S'), U('PlayToggle', { state: 'pause', size: 'S', tone: 'primary' }), IB('next', 'std', 'S'),
  Wave(w - 532, 36, 3.2, .42, 'primary', 'outline-variant', { n: 'wave', bar: 2, gap: 2 }), IB('shuffle', 'accent', 'S'), IB('queue', 'std', 'S'), IB('expand', 'std', 'S')); };

// ─── Layout ─────────────────────────────────────────────────────────────────
const CATS = [
  { id: 'looks', t: 'Образы', s: 'Готовые стили и ваши сохранённые наборы', ic: 'sparkle', sh: 'flower', col: ['primary', 'on-primary'], val: 'Ember' },
  { id: 'color', t: 'Цвет и тема', s: 'Акцент, схема, контраст, цвет из обложки', ic: 'palette', sh: 'cookie12', col: ['pink', 'on-pink'], val: 'Вибрантная, тёмная' },
  { id: 'shape', t: 'Форма и плотность', s: 'Углы, формы обложек, масштаб интерфейса', ic: 'category', sh: 'clover4', col: ['tertiary', 'on-tertiary'], val: 'Expressive, 100 %' },
  { id: 'type', t: 'Типографика', s: 'Шрифты заголовков и текста, размер, вес', ic: 'title', sh: 'squircle', col: ['lime', 'on-lime'], val: 'Unbounded + Google Sans' },
  { id: 'wave', t: 'Волна', s: 'Стиль, размеры и цвет формы волны', ic: 'graphic-eq', sh: 'softburst', col: ['sky', 'on-sky'], val: 'Столбики' },
  { id: 'dock', t: 'Панель плеера', s: 'Положение, форма и набор кнопок', ic: 'dock', sh: 'bun', col: ['secondary', 'on-secondary'], val: 'Снизу, пилюля' },
  { id: 'full', t: 'Плеер на весь экран', s: 'Фон, обложка и оформление текста песни', ic: 'expand', sh: 'cookie9', col: ['primary', 'on-primary'], val: 'Размытая обложка' },
  { id: 'motion', t: 'Движение', s: 'Пружины, скорость, переходы, взрыв лайка', ic: 'speed', sh: 'vsunny', col: ['pink', 'on-pink'], val: 'Expressive' },
  { id: 'sound', t: 'Звук', s: 'Эквалайзер, нормализация, кроссфейд', ic: 'equalizer', sh: 'gem', col: ['lime', 'on-lime'], val: 'Тёплый винил' },
  { id: 'play', t: 'Воспроизведение', s: 'Автоплей, очередь, перемотка, качество', ic: 'play', sh: 'arch', col: ['tertiary', 'on-tertiary'], val: 'Автоплей включён' },
  { id: 'content', t: 'Главная и контент', s: 'Жанры, полки, фильтры, источники текста', ic: 'dashboard', sh: 'cookie6', col: ['sky', 'on-sky'], val: '6 жанров, 5 полок' },
  { id: 'window', t: 'Навигация и окно', s: 'Рейл, старт, трей, автозапуск, мини-плеер', ic: 'window', sh: 'cookie4', col: ['secondary', 'on-secondary'], val: 'Старт с главной' },
  { id: 'keys', t: 'Горячие клавиши', s: 'Любое действие на любое сочетание', ic: 'keyboard', sh: 'pent', col: ['primary', 'on-primary'], val: '14 сочетаний' },
  { id: 'data', t: 'Данные и ключ', s: 'Кэш, экспорт библиотеки, ключ доступа', ic: 'storage', sh: 'puffy', col: ['pink', 'on-pink'], val: 'Кэш 1,2 ГБ' },
  { id: 'about', t: 'О приложении', s: 'Версия, библиотеки, сброс настроек', ic: 'info', sh: 'circle', col: ['surface-highest', 'on-surface'], val: 'Версия 0.1.0' },
];
const CAT = Object.fromEntries(CATS.map(q => [q.id, q]));
const DW = 876, IW = DW - 40; // detail column and the block's inner width

const SetNav = sel => Vt({ w: 232, gap: 2, n: 'settings-nav' },
  H({ w: 232, h: 44, p: [0, 12, 0, 6], gap: 6, ai: 'c', n: 'to-hub' }, Ic('back', 20, 'on-surface-variant'), Tx('Все настройки', 'Title/S', 'on-surface')),
  Gap(1, 4),
  CATS.map(q => U('SetNavItem', { sel: q.id === sel ? '1' : '0' }, { txt: { label: q.t }, ic: { icon: q.ic } }, { n: 'nav-' + q.id })));

function CatBand(q, deco) {
  return F({ w: 'fill', h: 148, r: 36, fill: q.col[0], clip: 1, n: 'category-band' }, deco,
    Tx(q.t, 'Display/M', q.col[1], { x: 28, y: 50, w: 620 }));
}
// Measured from the preview so nothing is cut off and no empty tail is left.
const SET_H = { auto: 1290, assets: 1640, looks: 1660, color: 1810, shape: 1880, type: 1750, wave: 1760, dock: 2210, full: 2280, motion: 1740, sound: 2060, play: 1730, content: 2390, window: 2610, keys: 1630, data: 1420, about: 1070 };
function SetScreen(id, Ht, deco, ...blocks) {
  const q = CAT[id];
  return Shell({ name: 'Настройки — ' + q.t, tab: 'settings', H: Ht || SET_H[id] || 3000, noPad: 1, placeholder: 'Поиск по настройкам', body: [
    H({ w: 'fill', grow: 1, gap: 24, p: [8, 32, 32, 20], n: 'settings-layout' }, SetNav(id), Vt({ w: 'fill', gap: 24, n: 'detail' }, CatBand(q, deco), blocks))] });
}
const decoIcon = (q, sh) => [Sh(sh || q.sh, 200, 200, q.col[1], { x: DW - 196, y: -26 }), Ic(q.ic, 72, q.col[0], { x: DW - 132, y: 38 })];

// ─── Hub ────────────────────────────────────────────────────────────────────
function hubTile(q, w) {
  return F({ w, h: 148, r: 32, fill: q.col[0], clip: 1, n: 'tile-' + q.id },
    Sh(q.sh, 116, 116, q.col[1], { x: w - 96, y: -20 }), Ic(q.ic, 40, q.col[0], { x: w - 58, y: 18 }),
    Tx(q.t, 'Title/M', q.col[1], { x: 16, y: 108, w: w - 28, maxLines: 1 }));
}
const Hub = (look) => { const cur = look || { L: LOOKS.ember, n: 'Ember' }; return Shell({ name: 'Настройки', tab: 'settings', H: 1110, placeholder: 'Поиск по настройкам', gap: 16, body: [
  Tx('Настройки', 'Display/L'),
  F({ w: 'fill', h: 180, r: 40, fill: 'surface-high', clip: 1, n: 'current-look' },
    Object.assign(MiniApp(cur.L, 228, 148), { x: 852, y: 16 }),
    Vt({ x: 32, y: 24, w: 700, gap: 12 }, Vt({ gap: 0 }, Tx('ТЕКУЩИЙ ОБРАЗ', 'Label/M Em', 'primary-text'), Tx(cur.n, 'Display/L')), Btn('Сменить образ', 'filled', 'S', 'sparkle'))),
  H({ w: 'fill', gap: 16, n: 'feature-banners' }, CustomBanner(), ScenarioBanner()),
  H({ w: 'fill', wrap: 1, gap: 12, gapY: 12, n: 'categories' }, CATS.filter(q => q.id !== 'assets' && q.id !== 'auto').map(q => hubTile(q, 211)))] }); };

// ─── Looks ──────────────────────────────────────────────────────────────────
const lookCard = (L, name, on, w) => Vt({ w, p: 10, gap: 10, r: 24, fill: on ? 'secondary-container' : 'surface-container', stroke: on ? { c: 'primary', w: 2 } : null, n: 'look-card' }, MiniApp(L, w - 20, Math.round((w - 20) * .62)), Tx(name, 'Display/XS', on ? 'on-secondary-container' : 'on-surface', { w: 'fill' }));
const looksDeco = () => [Sh('cookie12', 180, 180, art('c01'), { x: 560, y: -20 }), Sh('arch', 124, 170, art('c02'), { x: 680, y: 30 }), Sh('softburst', 130, 130, art('c05'), { x: 780, y: -14 })];
const Looks = () => SetScreen('looks', 0, looksDeco(),
  Sec(null, Vt({ w: 'fill', p: 20, fill: 'surface-low' }, Tiles(lookCard(LOOKS.ember, 'Ember', 1, 270), lookCard(LOOKS.violet, 'Ultraviolet', 0, 270), lookCard(LOOKS.acid, 'Acid', 0, 270), lookCard(LOOKS.mono, 'Mono', 0, 270), lookCard(LOOKS.rose, 'Rose', 0, 270), lookCard(LOOKS.sea, 'Deep Sea', 0, 270), lookCard(LOOKS.ice, 'Ice', 0, 270), lookCard(LOOKS.paper, 'Paper', 0, 270)))),
  Sec('Мои', Row('Вечерний Ember', null, H({ gap: 4 }, IB('play', 'tonal', 'S'), IB('more', 'std', 'S'))), Row('Сохранить текущие настройки', null, Btn('Сохранить', 'tonal', 'S')), Row('Импортировать образ', null, Btn('Выбрать файл', 'outlined', 'S'))),
  Sec('Автоматически', Row('Менять по времени суток', null, Sw(1)), Row('Днём', null, Dd('Paper')), Row('Ночью', null, Dd('Ember')), Row('Случайный при запуске', null, Sw(0))));

// ─── Color ──────────────────────────────────────────────────────────────────
const seedDot = (col, shape, on) => F({ w: 56, h: 56, n: 'seed' }, Sh(shape, 56, 56, col, { x: 0, y: 0 }), on && Ic('check', 28, '#1F0800', { x: 14, y: 14 }));
const schemeTile = (name, cols, on) => Tile(157, name, H({ w: 'fill', h: 56, r: 12, clip: 1 }, cols.map(k => F({ grow: 1, h: 56, fill: k }))), on);
const colorDeco = () => { const cols = ['#FF5500', '#FF8FC7', '#C4B5FF', '#7FD8F5', '#D4F54A']; return cols.map((k, i) => Sh(['cookie12', 'flower', 'clover4', 'gem', 'softburst'][i], 104, 104, k === '#FF8FC7' ? 'on-pink' : k, { x: 372 + i * 92, y: i % 2 ? 44 : -8 })); };
const ColorScr = (mode) => SetScreen('color', 0, colorDeco(),
  Sec('Тема', Row('Режим', null, Group(['Система', 'Тёмная', 'Светлая', 'AMOLED'], mode == null ? 1 : mode)), Row('Контраст', null, Group(['Обычный', 'Средний', 'Высокий'], 0))),
  Sec('Акцент', Blk(null, null, H({ w: 'fill', gap: 8, ai: 'c' }, seedDot('#FF6A2A', 'cookie12', 1), seedDot('#FF8FC7', 'flower'), seedDot('#C4B5FF', 'clover4'), seedDot('#7FD8F5', 'gem'), seedDot('#D4F54A', 'softburst'), seedDot('#31E0A0', 'cookie6'), seedDot('#FFD166', 'vsunny'), seedDot('#E8E8E8', 'puffy'), Grow(),
    H({ h: 48, p: [0, 16, 0, 12], gap: 8, ai: 'c', r: 24, fill: 'surface-high', n: 'hex-field' }, Ic('eyedropper', 20, 'on-surface-variant'), Tx('#FF5500', 'Label/L Em', 'on-surface'))))),
  Sec('Схема', Blk(null, null, Tiles(schemeTile('Вибрантная', ['#FF6A2A', '#FFB59B', '#C4B5FF', '#D4F54A'], 1), schemeTile('Tonal Spot', ['#FFB59B', '#E7BDB0', '#D6C68E', '#5D4036'], 0), schemeTile('Expressive', ['#FF6A2A', '#7FD8F5', '#FF8FC7', '#D4F54A'], 0), schemeTile('Fidelity', ['#FF5500', '#C23A00', '#FFB59B', '#452A20'], 0), schemeTile('Mono', ['#F2F2F2', '#A8A8A8', '#5C5C5C', '#262626'], 0)))),
  Sec('Цвет из обложки', Row('Где применять', null, Group(['Выкл.', 'Плеер', 'Панель', 'Везде'], 1)), RowS('Сила цвета', null, .7, '70 %'), Row('Какой цвет брать', null, Dd('Самый яркий')), Row('Плавная смена при переключении', null, Sw(1))),
  Sec('Поверхности', RowS('Тёплый оттенок фона', null, .35, '35 %'), RowS('Разница между панелями', null, .5, '50 %'), Row('Плоскости-плакаты', null, Sw(1))),
  Sec('Своё', Row('Редактор цветов', null, Btn('Открыть', 'tonal', 'S')), Row('Цвет с картинки', null, Btn('Выбрать файл', 'outlined', 'S')), Row('Обои за интерфейсом', null, H({ gap: 10, ai: 'c' }, Thumb('c09'), Btn('Заменить', 'outlined', 'S'))), RowS('Видимость обоев', null, .2, '20 %')));

// ─── Shape ──────────────────────────────────────────────────────────────────
const shapeTile = (name, kind, a, w) => Tile(w || 157, name, H({ w: 'fill', h: 112, ai: 'c', jc: 'c' }, Sh(kind, 96, kind === 'arch' ? 112 : 96, art(a))), false);
const shapeDeco = () => [['cookie9', 'c02'], ['circle', 'c15'], ['arch', 'c04'], ['softburst', 'c12']].map((k, i) => Sh(k[0], 100, k[0] === 'arch' ? 124 : 100, art(k[1]), { x: 530 + i * 84, y: i % 2 ? 44 : -6 }));
const dens = (name, gap, rows, on) => Tile(270, name, Vt({ w: 'fill', gap, h: 96, jc: 'c' }, [...Array(rows)].map(() => F({ w: 'fill', h: 72 / rows - gap / 2, r: 6, fill: on ? 'primary' : 'outline-variant' }))), on);
const ShapeScr = () => SetScreen('shape', 0, shapeDeco(),
  Sec('Формы обложек', Blk(null, null, Tiles(shapeTile('Трек', 'squircle', 'c01'), shapeTile('Играющий', 'cookie9', 'c02'), shapeTile('Артист', 'circle', 'c15'), shapeTile('Плейлист', 'arch', 'c04'), shapeTile('Радио', 'softburst', 'c12')))),
  Sec('Мои формы', Blk(null, null, Tiles(MyTile(200, 'Шестерня', H({ w: 'fill', h: 96, ai: 'c', jc: 'c' }, myShape(7, .24, 84, 84, 'primary'))), MyTile(200, 'Цветок 5', H({ w: 'fill', h: 96, ai: 'c', jc: 'c' }, myShape(5, .4, 84, 84, 'tertiary'))), AddTile(200, 'Конструктор', 96, null, 'category'), AddTile(200, 'Загрузить SVG', 96, null, 'upload')))),
  Sec('Морфинг', Row('Морфинг форм', null, Sw(1)), Row('Вращать играющую обложку', null, Sw(1)), RowS('Скорость вращения', null, .4, '20 с')),
  Sec('Скругление', Blk(null, null, Tiles([['Строго', 6], ['Мягко', 14], ['Округло', 24], ['Expressive', 36]].map((k, i) => Tile(200, k[0], F({ w: 'fill', h: 64, r: k[1], fill: i === 3 ? 'primary' : 'surface-highest' }), i === 3))))),
  Sec('Плотность', Blk(null, null, Tiles(dens('Компактно', 4, 5, 0), dens('Стандартно', 6, 4, 1), dens('Просторно', 10, 3, 0))), RowS('Масштаб интерфейса', null, .4, '100 %'), RowS('Высота строк', null, .5, '72 px'), RowS('Размер обложек в карусели', null, .55, '192 px'), Row('Широкая первая карточка', null, Sw(1)), Row('Полоса прокрутки', null, Group(['Скрыта', 'Авто', 'Всегда'], 1))));

// ─── Type ───────────────────────────────────────────────────────────────────
const fontTile = (name, on, w) => Tile(w || 200, name, H({ w: 'fill', h: 68, ai: 'c', jc: 'c', r: 12, fill: on ? 'surface-high' : 'surface-low' }, Tx('Прилив', 'Sample/' + name, 'on-surface')), on);
const TypeScr = () => SetScreen('type', 0, [Tx('Аа', 'Display/XXL', 'on-lime', { x: 620, y: -2 })],
  Sec('Заголовки', Blk(null, null, Tiles(fontTile('Unbounded', 1), fontTile('Dela Gothic One'), fontTile('Geologica'), fontTile('Google Sans'), MyTile(200, 'Nocturne Black', H({ w: 'fill', h: 68, ai: 'c', jc: 'c', r: 12, fill: 'surface-low' }, Tx('Прилив', 'Sample/Dela Gothic One', 'on-surface'))), AddTile(200, 'Загрузить шрифт', 68, null, 'upload')))),
  Sec('Интерфейс', Blk(null, null, Tiles(fontTile('Google Sans', 1), fontTile('Roboto Flex'), fontTile('Onest'), fontTile('Golos Text'), fontTile('Rubik'), AddTile(200, 'Загрузить шрифт', 68, null, 'upload')))),
  Sec('Отдельные шрифты', Row('Текст песни', null, Dd('Как в интерфейсе')), Row('Числа', null, Dd('Mono Tape')), Row('Запасной для кириллицы', null, Dd('Google Sans'))),
  Sec('Размер', RowS('Размер текста', null, .4, '100 %'), RowS('Размер заголовков', null, .7, '64 px'), RowS('Насыщенность заголовков', null, .9, 'Black'), RowS('Межстрочный интервал', null, .5, '1,4'), Row('Заголовки заглавными', null, Sw(0)), Row('Моноширинные цифры', null, Sw(1))));

// ─── Wave ───────────────────────────────────────────────────────────────────
const waveTile = (name, kind, on) => Tile(270, name, H({ w: 'fill', h: 72, ai: 'c', jc: 'c', r: 12, fill: 'surface-low' }, waveKind(kind, 226, 56, 'primary', 'outline-variant')), on);
const swatchBtn = (col, on) => H({ w: 44, h: 44, r: 22, ai: 'c', jc: 'c', fill: col, stroke: on ? { c: 'on-surface', w: 2 } : null, n: 'swatch' }, on && Ic('check', 22, '#14100E'));
const WaveScr = () => SetScreen('wave', 0, Object.assign(Wave(420, 110, 3.2, .42, 'on-sky', c('on-sky', .25), { n: 'wave', bar: 5, gap: 4 }), { x: 440, y: 20 }),
  Sec('Стиль', Blk(null, null, Tiles(waveTile('Столбики', 'bars', 1), waveTile('Тонкие линии', 'thin'), waveTile('От основания', 'top'), waveTile('Точки', 'dots'), waveTile('Контур', 'line'), waveTile('Волна M3E', 'wavy')))),
  Sec('Размер', RowS('Ширина столбика', null, .4, '3 px'), RowS('Промежуток', null, .3, '2 px'), RowS('Высота в панели плеера', null, .5, '44 px'), RowS('Высота на странице трека', null, .6, '112 px'), RowS('Скругление концов', null, 1, 'Полное')),
  Sec('Цвет', Row('Сыгранная часть', null, H({ gap: 8, ai: 'c' }, swatchBtn('primary', 1), swatchBtn('lime'), swatchBtn('pink'), swatchBtn('tertiary'), swatchBtn('sky'), H({ w: 44, h: 44, r: 22, ai: 'c', jc: 'c', fill: 'surface-high' }, Ic('eyedropper', 20, 'on-surface-variant')))), Row('Заливка', null, Group(['Цвет', 'Градиент', 'Из обложки'], 0)), Row('Свой градиент', null, F({ w: 160, h: 36, r: 18, fill: { g: [['#FF6A2A', 0], ['#FF8FC7', .5], ['#C4B5FF', 1]], a: 90 }, n: 'gradient' })), RowS('Яркость несыгранной части', null, .3, '30 %')),
  Sec('Показывать', Row('Мини-волна в строках', null, Sw(1)), Row('Аватары комментаторов', null, Sw(1)), Row('Живой комментарий над волной', null, Sw(1)), Row('Подсветка при наведении', null, Sw(1)), Row('Прыжок при перемотке', null, Sw(1))));

// ─── Dock ───────────────────────────────────────────────────────────────────
const dockEl = (icon, name, on) => H({ w: 'fill', h: 52, p: [0, 16, 0, 12], gap: 12, ai: 'c', fill: 'surface-low', n: 'dock-element' }, Ic('drag', 20, 'outline'), Ic(icon, 22, on ? 'on-surface' : 'outline'), Tx(name, 'Title/S', on ? 'on-surface' : 'on-surface-variant', { w: 'fill' }), Sw(on));
const playShape = (name, kind, on) => Tile(157, name, H({ w: 'fill', h: 76, ai: 'c', jc: 'c' }, F({ w: 64, h: 64 }, Sh(kind, 64, 64, 'primary', { x: 0, y: 0 }), Ic('pause', 30, 'on-primary', { x: 17, y: 17 }))), on);
const DockScr = () => SetScreen('dock', 0, [Object.assign(H({ w: 330, h: 72, r: 36, fill: 'on-secondary', p: [0, 12, 0, 6], gap: 8, ai: 'c' }, Sh('cookie9', 60, 60, art('c01')), F({ w: 56, h: 56 }, Sh('cookie12', 56, 56, 'secondary', { x: 0, y: 0 }), Ic('pause', 26, 'on-secondary', { x: 15, y: 15 })), Wave(170, 36, 3.2, .42, 'secondary', c('secondary', .3), { n: 'wave', bar: 2, gap: 2 })), { x: 524, y: 38 })],
  Sec('Расположение', Blk(null, null, Tiles(['Снизу', 'Сверху', 'Плавающая'].map((n, i) => Tile(270, n, F({ w: 'fill', h: 100, r: 12, fill: 'surface-low', clip: 1 }, F({ x: i === 2 ? 140 : 12, y: i === 1 ? 10 : i === 2 ? 56 : 72, w: i === 2 ? 96 : 226, h: 20, r: 10, fill: 'primary' })), i === 0)))), Row('Показывать, когда ничего не играет', null, Sw(1)), Row('Скрывать при прокрутке', null, Sw(0))),
  Sec('Вид', Row('Форма', null, Group(['Пилюля', 'Скруглённая', 'Плоская'], 0)), Row('Цвет', null, Group(['Поверхность', 'Тональный', 'Из обложки'], 0)), RowS('Высота', null, .55, '84 px')),
  Sec('Кнопка воспроизведения', Blk(null, null, Tiles(playShape('Cookie 12', 'cookie12', 1), playShape('Цветок', 'flower'), playShape('Солнце', 'softburst'), playShape('Сквиркл', 'squircle'), playShape('Круг', 'circle'), AddTile(157, 'Своя форма', 76, null, 'category')))),
  Sec('Кнопки', dockEl('heart', 'Лайк', 1), dockEl('shuffle', 'Перемешать', 1), dockEl('repeat', 'Повтор', 1), dockEl('clock', 'Время трека', 1), dockEl('volume', 'Громкость', 1), dockEl('stop', 'Стоп', 0), dockEl('queue', 'Очередь', 1), dockEl('radio', 'Радио по треку', 0), dockEl('pip', 'Мини-плеер', 0), dockEl('expand', 'На весь экран', 1), Row('Своя кнопка', null, Btn('Добавить', 'tonal', 'S', 'add'))),
  Sec('Громкость', Row('Вид', null, Group(['Полоса', 'Значок', 'Всплывающий'], 0)), Row('Колесо мыши меняет громкость', null, Sw(1))));

// ─── Full-window player ─────────────────────────────────────────────────────
const bgTile = (name, fills, on) => Tile(200, name, F({ w: 'fill', h: 100, r: 12, clip: 1, fill: fills }, Sh('cookie12', 52, 52, art('c01'), { x: 16, y: 24 }), F({ x: 84, y: 34, w: 72, h: 8, r: 4, fill: '#F6EBE5' }), F({ x: 84, y: 50, w: 56, h: 8, r: 4, fill: { c: '#F6EBE5', o: .5 } })), on);
const FullScr = () => SetScreen('full', 0, [Sh('cookie12', 170, 170, art('c01'), { x: 660, y: -12 }), Object.assign(WavyRing(204, .42, 'on-primary', c('on-primary', .28)), { x: 643, y: -29 })],
  Sec('Фон', Blk(null, null, Tiles(bgTile('Размытая обложка', [art('c01'), c('surface', .55)], 1), bgTile('Цвет из обложки', 'primary-container'), bgTile('Градиент', { g: [['#7C2B00', 0], ['#14100E', 1]], a: 150 }), bgTile('Чистый', 'surface'), MyTile(200, 'Туман.jpg', F({ w: 'fill', h: 100, r: 12, clip: 1, fill: [art('c06'), c('surface', .3)] }, Sh('cookie12', 52, 52, art('c01'), { x: 16, y: 24 }), F({ x: 84, y: 34, w: 72, h: 8, r: 4, fill: '#F6EBE5' }), F({ x: 84, y: 50, w: 56, h: 8, r: 4, fill: { c: '#F6EBE5', o: .5 } }))), AddTile(200, 'Своя картинка', 100, null, 'image'))), RowS('Размытие', null, .7, '90 px'), RowS('Затемнение', null, .6, '60 %'), Row('Папка с картинками', null, Btn('Выбрать', 'outlined', 'S')), Row('Фон медленно движется', null, Sw(0))),
  Sec('Обложка', Row('Форма', null, Dd('Cookie 12')), Row('Кольцо прогресса', null, Sw(1)), Row('Вращение', null, Group(['Выкл.', 'Медленно', 'Быстро'], 1)), RowS('Размер', null, .65, '296 px'), Row('Раскладка', null, Group(['Обе части', 'Обложка', 'Текст'], 0))),
  Sec('Текст песни', Row('Подсветка', null, Group(['Строка', 'Слово', 'Караоке'], 0)), Row('Выравнивание', null, Group(['Слева', 'По центру'], 0)), RowS('Размер', null, .55, '44 px'), RowS('Размер других строк', null, .4, '32 px'), RowS('Яркость прошедших строк', null, .3, '30 %'), Row('Автопрокрутка', null, Sw(1)), Row('Клик по строке перематывает', null, Sw(1)), Row('Точки в проигрышах', null, Sw(1))),
  Sec('Полный экран', Row('Скрывать курсор', null, Dd('Через 3 секунды')), Row('Показывать часы', null, Sw(0)), Row('Показывать следующий трек', null, Sw(1)), Row('Не давать экрану гаснуть', null, Sw(1))));

// ─── Motion ─────────────────────────────────────────────────────────────────
const motionTile = (name, d, f, on) => Tile(200, name, H({ w: 'fill', h: 72, ai: 'c', jc: 'c', r: 12, fill: 'surface-low' }, P(springCurve(160, 60, d, f), 160, 60, { stroke: { c: on ? 'primary' : 'outline', w: 3 } })), on);
const burstTile = (name, kind, on) => Tile(200, name, F({ w: 'fill', h: 96, r: 12, fill: 'surface-low', clip: 1 },
  kind === 'off' ? Ic('heart-filled', 32, 'on-surface-variant', { x: 74, y: 32 }) : [Ic('heart-filled', 32, 'primary', { x: 74, y: 32 }), [[-34, -22, 'pink'], [40, -20, 'lime'], [50, 16, 'tertiary'], [-42, 14, 'primary'], [6, -30, 'sky'], [-14, 26, 'lime'], [30, 28, 'pink']].map((q, i) => kind === 'hearts' ? Sh('heart', 14, 13, q[2], { x: 84 + q[0], y: 42 + q[1] }) : kind === 'sparks' ? F({ x: 86 + q[0], y: 44 + q[1], w: 8, h: 8, r: 4, fill: q[2] }) : F({ x: 84 + q[0], y: 44 + q[1], w: 12, h: 5, r: 1, fill: q[2] }))]), on);
const MotionScr = () => SetScreen('motion', 0, Object.assign(P(springCurve(420, 120, 3.2, 11), 420, 120, { stroke: { c: 'on-pink', w: 6 } }), { x: 440, y: 18 }),
  Sec('Характер', Blk(null, null, Tiles(motionTile('Expressive', 3.2, 11, 1), motionTile('Стандартная', 6, 5, 0), motionTile('Спокойная', 4, 3, 0), motionTile('Минимум', 30, 2, 0), MyTile(200, 'Мягкий отскок', H({ w: 'fill', h: 72, ai: 'c', jc: 'c', r: 12, fill: 'surface-low' }, P(springCurve(160, 60, 2.6, 13), 160, 60, { stroke: { c: 'outline', w: 3 } }))), AddTile(200, 'Своя кривая', 72, null, 'speed')))),
  Sec('Тонкая настройка', RowS('Скорость', null, .5, '1×'), RowS('Упругость', null, .7, '70 %'), RowS('Амплитуда волны прогресса', null, .5, '3 px'), Row('Учитывать «меньше движения» в Windows', null, Sw(1))),
  Sec('Переходы', Row('Смена страниц', null, Group(['Сдвиг', 'Проявление', 'Масштаб', 'Нет'], 0)), Row('Открытие плеера', null, Group(['Общий элемент', 'Снизу', 'Проявление'], 0)), Row('Анимация при наведении на строку', null, Sw(1))),
  Sec('Взрыв лайка', Blk(null, null, Tiles(burstTile('Сердца', 'hearts', 1), burstTile('Искры', 'sparks'), burstTile('Конфетти', 'confetti'), burstTile('Ничего', 'off'), MyTile(200, 'Звёзды.png', F({ w: 'fill', h: 96, r: 12, fill: 'surface-low', clip: 1 }, Ic('heart-filled', 32, 'primary', { x: 74, y: 32 }), [[-40, -24], [40, -20], [52, 18], [-46, 16], [6, -32], [-12, 28]].map(q => Sh('puffy', 16, 16, 'lime', { x: 82 + q[0], y: 40 + q[1] })))), AddTile(200, 'Своя частица', 96, null, 'image'))), RowS('Количество частиц', null, .4, '12')));

// ─── Sound ──────────────────────────────────────────────────────────────────
const BANDS = [['32', 3], ['64', 4], ['125', 2], ['250', 0], ['500', -1], ['1к', -1], ['2к', 1], ['4к', 2], ['8к', 3], ['16к', 2]];
const eqBand = q => { const zero = 90, y = zero - q[1] * 13; return Vt({ w: 'fill', gap: 6, ai: 'c', n: 'eq-band' }, F({ w: 40, h: 180, n: 'eq-track' }, F({ x: 14, y: 0, w: 12, h: 180, r: 6, fill: 'secondary-container' }), F({ x: 14, y: Math.min(y, zero), w: 12, h: Math.max(4, Math.abs(q[1]) * 13), r: 3, fill: 'primary' }), F({ x: 4, y: y - 2, w: 32, h: 4, r: 2, fill: 'primary', n: 'handle' })), Tx(q[0], 'Label/M', 'on-surface-variant')); };
const eqPts = (w, h) => BANDS.map((q, i) => [i / 9 * w, h / 2 - q[1] * (h / 12)]);
const SoundScr = () => SetScreen('sound', 0, Object.assign(P(openCurve(eqPts(400, 110)), 400, 110, { stroke: { c: 'on-lime', w: 6 } }), { x: 450, y: 20 }),
  Sec('Эквалайзер', Row('Включён', null, Sw(1)), Blk(null, null, H({ w: 'fill', wrap: 1, gap: 8, gapY: 8 }, ['Ровно', 'Тёплый винил', 'Басы', 'Голос', 'Ночь', 'Клуб', 'Мои наушники'].map((t, i) => U('Chip', { state: i === 1 ? 'on' : 'off' }, { txt: { label: t } }))), H({ w: 'fill', gap: 4, n: 'eq' }, BANDS.map(eqBand))), RowS('Предусиление', null, .5, '0 дБ'), Row('Сохранить свой пресет', null, Btn('Сохранить', 'outlined', 'S')), Row('Загрузить пресет из файла', null, Btn('Выбрать файл', 'outlined', 'S'))),
  Sec('Громкость', Row('Нормализация', null, Group(['Выкл.', 'Трек', 'Очередь'], 1)), RowS('Целевой уровень', null, .55, '−14 LUFS'), RowS('Баланс', null, .5, 'Центр'), Row('Моно', null, Sw(0)), RowS('Предел громкости', null, .85, '85 %')),
  Sec('Переходы между треками', Row('Без пауз', null, Sw(1)), RowS('Кроссфейд', null, .25, '3 с'), Row('Кроссфейд только в перемешивании', null, Sw(0)), Row('Плавная пауза', null, Sw(1))),
  Sec('Скорость', RowS('Скорость', null, .5, '1×'), Row('Сохранять высоту тона', null, Sw(1))),
  Sec('Устройство', Row('Выход', null, Dd('Системный по умолчанию')), Row('Монопольный режим WASAPI', null, Sw(0)), Row('Следовать за устройством Windows', null, Sw(1))));

// ─── Playback ───────────────────────────────────────────────────────────────
const PlayScr = () => SetScreen('play', 0, decoIcon(CAT.play),
  Sec('Очередь', Row('Автовоспроизведение', null, Sw(1)), Row('Клик по треку', null, Dd('Играть весь список')), Row('Двойной клик', null, Dd('Открыть страницу трека')), Row('Перемешивание', null, Group(['Случайное', 'Умное'], 1)), Row('Повтор при запуске', null, Group(['Выкл.', 'Очередь', 'Трек'], 0))),
  Sec('Перемотка', RowS('Шаг перемотки', null, .3, '5 с'), RowS('«Назад» начинает трек сначала после', null, .3, '3 с'), RowS('Шаг громкости', null, .25, '5 %')),
  Sec('Запуск', Row('Продолжать с того же места', null, Sw(1)), Row('Запоминать громкость', null, Sw(1)), Row('Включать сразу при запуске', null, Sw(0))),
  Sec('Загрузка', Row('Качество потока', null, Dd('Лучшее доступное')), Row('Предзагрузка следующего трека', null, Sw(1)), RowS('Параллельных загрузок', null, .5, '6'), RowS('Предел памяти под аудио', null, .4, '400 МБ')),
  Sec('История', Row('Записывать в историю', null, Sw(1)), RowS('Считать прослушанным после', null, .2, '30 с')));

// ─── Content ────────────────────────────────────────────────────────────────
const shelfRow = (name, on, tag) => H({ w: 'fill', h: 52, p: [0, 16, 0, 12], gap: 12, ai: 'c', fill: 'surface-low', n: 'shelf' }, Ic('drag', 20, 'outline'), Tx(name, 'Title/S', on ? 'on-surface' : 'on-surface-variant'), tag, Grow(), Sw(on));
const ContentScr = () => SetScreen('content', 0, decoIcon(CAT.content),
  Sec('Жанры', Vt({ w: 'fill', p: 20, fill: 'surface-low' }, H({ w: 'fill', wrap: 1, gap: 8, gapY: 8 }, GENRES.map((g, i) => U('Chip', { state: [0, 3, 5, 11, 12, 17].includes(i) ? 'on' : 'off' }, { txt: { label: g } })), H({ h: 36, p: [0, 14, 0, 10], gap: 6, ai: 'c', r: 12, stroke: DASH, n: 'add-tag' }, Ic('add', 18, 'primary-text'), Tx('Свой тег', 'Label/L', 'primary-text'))))),
  Sec('Главная', Row('Блок вверху', null, Group(['Плакат', 'Обычный', 'Скрыть'], 0)), Row('Плитки быстрого доступа', null, Sw(1)), Row('Что показывать в плакате', null, Dd('Продолжить слушать'))),
  Sec('Полки на главной', shelfRow('Лоу-фай', 1), shelfRow('Хаус', 1), shelfRow('Фонк', 1), shelfRow('Эмбиент', 1), shelfRow('Драм-н-бейс', 1), shelfRow('Кассеты и море', 1, MyTag()), shelfRow('Недавно слушали', 0), shelfRow('Похоже на лайки', 0), Row('Своя полка', null, Btn('Добавить', 'tonal', 'S', 'add'))),
  Sec('Фильтры', Row('Скрывать превью Go+', null, Sw(1)), Row('Скрывать треки без полного потока', null, Sw(1)), Row('Скрывать репосты в профилях', null, Sw(0)), Row('Скрывать прослушанное', null, Sw(0)), RowS('Минимальная длительность', null, .15, '0:45'), RowS('Максимальная длительность', null, 1, 'Без предела')),
  Sec('Текст песни', Row('Искать автоматически', null, Sw(1)), Row('Источники', null, Dd('LRCLIB, описание')), Row('Предпочитать синхронный', null, Sw(1)), Row('Папка с файлами .lrc', null, Btn('Выбрать', 'outlined', 'S'))),
  Sec('Страница трека', Row('Комментарии', null, Group(['Сверху', 'Снизу', 'Скрыть'], 0)), Row('Похожие треки', null, Sw(1)), Row('Кто лайкнул', null, Sw(1)), Row('Сворачивать длинное описание', null, Sw(1))));

// ─── Window ─────────────────────────────────────────────────────────────────
const railItem = (icon, name, on) => H({ w: 'fill', h: 52, p: [0, 16, 0, 12], gap: 12, ai: 'c', fill: 'surface-low', n: 'rail-item' }, Ic('drag', 20, 'outline'), Ic(icon, 22, on ? 'on-surface' : 'outline'), Tx(name, 'Title/S', on ? 'on-surface' : 'on-surface-variant', { w: 'fill' }), Sw(on));
const railTile = (name, w, label, on) => Tile(270, name, F({ w: 'fill', h: 112, r: 12, fill: 'surface-low', clip: 1 }, F({ x: 0, y: 0, w, h: 112, fill: 'surface-high' }, [0, 1, 2, 3].map(i => H({ x: 8, y: 10 + i * 24, w: w - 16, h: 18, r: 9, gap: 6, p: [0, 5], ai: 'c', fill: i === 0 ? 'primary' : null }, F({ w: 8, h: 8, r: 4, fill: i === 0 ? 'on-primary' : 'on-surface-variant' }), label && F({ w: w - 42, h: 5, r: 3, fill: i === 0 ? 'on-primary' : 'on-surface-variant' }))))), on);
const WindowScr = () => SetScreen('window', 0, decoIcon(CAT.window),
  Sec('Боковая панель', Blk(null, null, Tiles(railTile('Значки и подписи', 44, false, 1), railTile('Только значки', 34, false), railTile('Развёрнутая', 104, true)))),
  Sec('Разделы', railItem('home', 'Главная', 1), railItem('search', 'Поиск', 1), railItem('heart', 'Лайки', 1), railItem('library', 'Плейлисты', 1), railItem('history', 'Недавнее', 1), railItem('radio', 'Радио', 0), railItem('person', 'Артисты', 0), Row('Закрепить плейлист или артиста', null, Btn('Добавить', 'tonal', 'S', 'add'))),
  Sec('Старт', Row('Открывать при запуске', null, Dd('Главная')), Row('Запускать с Windows', null, Sw(0)), Row('Сворачивать в трей при запуске', null, Sw(0)), Row('Восстанавливать размер окна', null, Sw(1))),
  Sec('Окно', Row('Кнопка закрытия', null, Group(['Выйти', 'В трей'], 1)), Row('Вид заголовка', null, Group(['Встроенный', 'Системный'], 0)), Row('Заголовок окна', null, H({ w: 260, h: 44, p: [0, 14], r: 14, ai: 'c', fill: 'surface-high', n: 'template' }, Tx('{трек} — {артист}', 'Label/L', 'on-surface'))), Row('Иконка приложения', null, H({ gap: 10, ai: 'c' }, Logo(44), Btn('Загрузить', 'outlined', 'S'))), Row('Кнопки в превью панели задач', null, Sw(1))),
  Sec('Мини-плеер', Row('Поверх всех окон', null, Sw(1)), Row('Размер', null, Group(['Маленький', 'Средний', 'С обложкой'], 1)), RowS('Прозрачность', null, 1, '100 %'), Row('Открывать при сворачивании', null, Sw(0))),
  Sec('Уведомления', Row('При смене трека', null, Sw(0)), Row('Снэкбары', null, Sw(1)), RowS('Длительность снэкбара', null, .3, '2,6 с')),
  Sec('Мышь и поиск', Row('Боковая кнопка мыши «назад»', null, Sw(1)), Row('Поиск при вводе', null, Sw(1)), Row('История поиска', null, Sw(1))));

// ─── Keys ───────────────────────────────────────────────────────────────────
const bind = (name, keys, st) => H({ w: 'fill', h: 52, p: [0, 16, 0, 20], gap: 12, ai: 'c', fill: st === 'capture' ? 'tertiary-container' : st === 'conflict' ? 'error-container' : 'surface-low', n: 'binding' },
  Tx(name, 'Title/S', st === 'capture' ? 'on-tertiary-container' : st === 'conflict' ? 'on-error-container' : 'on-surface', { w: 'fill' }),
  st === 'capture' ? Tx('Нажмите сочетание…', 'Label/L Em', 'on-tertiary-container') : st === 'conflict' ? Tx('Занято: «Лайк»', 'Label/L Em', 'on-error-container') : null,
  st === 'capture' ? null : H({ gap: 4, ai: 'c' }, keys.map(key)));
const KeysScr = () => SetScreen('keys', 0, [H({ x: 580, y: 28, gap: 6, ai: 'c' }, H({ h: 88, p: [0, 22], r: 24, ai: 'c', fill: 'on-primary' }, Tx('Ctrl', 'Display/S', 'primary')), Tx('+', 'Display/S', 'on-primary'), H({ w: 88, h: 88, r: 24, ai: 'c', jc: 'c', fill: 'on-primary' }, Tx('K', 'Display/S', 'primary')))],
  Sec('Схема', Row('Набор сочетаний', null, Group(['Стандартная', 'Только мышь', 'Своя'], 2)), Row('Глобальные клавиши', null, Sw(1)), Row('Медиаклавиши', null, Sw(1))),
  Sec('Плеер', bind('Пауза и воспроизведение', ['Пробел']), bind('Следующий трек', ['Ctrl', '→']), bind('Предыдущий трек', ['Ctrl', '←']), bind('Вперёд на 5 секунд', ['→']), bind('Назад на 5 секунд', ['←']), bind('Громче', ['↑']), bind('Тише', ['↓']), bind('Перемешать', ['S'], 'capture'), bind('Повтор', ['R'])),
  Sec('Интерфейс', bind('Лайк', ['L']), bind('Очередь', ['L'], 'conflict'), bind('Поиск', ['Ctrl', 'K']), bind('Плеер на весь экран', ['F']), bind('Мини-плеер', ['M']), bind('Закрыть плеер или диалог', ['Esc'])),
  Sec(null, Row('Сбросить сочетания', null, Btn('Сбросить', 'outlined', 'S'))));

// ─── Data ───────────────────────────────────────────────────────────────────
const usage = () => H({ w: 'fill', h: 16, gap: 2, n: 'usage-bar' }, F({ w: 300, h: 16, r: [8, 2, 2, 8], fill: 'primary' }), F({ w: 120, h: 16, r: 2, fill: 'tertiary' }), F({ w: 40, h: 16, r: 2, fill: 'lime' }), F({ w: 'fill', h: 16, r: [2, 8, 8, 2], fill: 'surface-highest' }));
const legend = (col, t) => H({ gap: 6, ai: 'c' }, F({ w: 10, h: 10, r: 5, fill: col }), Tx(t, 'Label/M', 'on-surface-variant'));
const DataScr = () => SetScreen('data', 0, decoIcon(CAT.data),
  Sec('Ключ доступа', Row('Ключ готов', 'Обновлён 3 часа назад', Btn('Обновить', 'tonal', 'S')), Row('Обновлять автоматически', null, Sw(1)), Row('Свой ключ', null, Dd('Не задан'))),
  Sec('Кэш', Blk('1,2 ГБ из 3 ГБ', null, usage()), RowS('Предел', null, .5, '3 ГБ'), Row('Очистить кэш', null, Btn('Очистить', 'outlined', 'S'))),
  Sec('Библиотека', Row('Экспорт', '128 лайков, 214 в истории, 9 плейлистов', Btn('Экспорт', 'tonal', 'S')), Row('Импорт', null, Btn('Импорт', 'tonal', 'S')), Row('Папка с данными', null, Btn('Открыть', 'outlined', 'S')), Row('Очистить историю', null, Btn('Очистить', 'outlined', 'S'))),
  Sec('Сеть', Row('Прокси', null, Dd('Системный')), RowS('Таймаут запросов', null, .3, '15 с')));

// ─── About ──────────────────────────────────────────────────────────────────
const lib = (n, d) => Row(n, d, Ic('open', 20, 'on-surface-variant'));
const AboutScr = () => SetScreen('about', 0, [Object.assign(Logo(110), { x: 730, y: 4 })],
  Vt({ w: 'fill', p: 24, gap: 8, r: 32, fill: 'surface-low', n: 'about-card' }, Tx('Версия 0.1.0', 'Display/S'), Tx('Неофициальный экспериментальный клиент. Проект не связан с SoundCloud.', 'Body/L', 'on-surface-variant', { w: 'fill' })),
  Sec('Библиотеки', lib('Slint', null), lib('Symphonia', null), lib('rodio', null), lib('material-colors', null)),
  Sec('Отладка', Row('Подробные логи', null, Sw(0)), Row('Панель кадров', null, Sw(0))),
  Sec('Сброс', Row('Вернуть настройки по умолчанию', null, Btn('Сбросить всё', 'outlined', 'S'))));

// ─── Overlays and states ────────────────────────────────────────────────────
const hueBar = w => F({ w, h: 16, r: 8, fill: { g: [['#FF0000', 0], ['#FFFF00', .17], ['#00FF00', .33], ['#00FFFF', .5], ['#0000FF', .67], ['#FF00FF', .83], ['#FF0000', 1]], a: 90 }, n: 'hue' }, F({ x: 22, y: -4, w: 6, h: 24, r: 3, fill: '#FFFFFF', stroke: { c: '#000000', w: 1 } }));
const DlgColor = () => { const s = ColorScr(); s.n = 'Настройки — выбор цвета'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 480) / 2, y: 90, w: 480, p: 24, gap: 14, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  Tx('Свой цвет', 'Display/S'),
  F({ w: 'fill', h: 190, r: 24, clip: 1, fill: ['#FF5500', { g: [['#FFFFFF', 0, 1], ['#FFFFFF', 1, 0]], a: 90 }, { g: [['#000000', 0, 1], ['#000000', 1, 0]], a: 0 }], n: 'sv' }, F({ x: 360, y: 26, w: 24, h: 24, r: 12, fill: '#FF5500', stroke: { c: '#FFFFFF', w: 3 } })),
  hueBar(432),
  H({ w: 'fill', gap: 10, ai: 'c' }, Sh('cookie12', 56, 56, '#FF5500'), Vt({ grow: 1, gap: 0, h: 56, p: [8, 16], r: 16, fill: 'surface-highest', jc: 'c' }, Tx('HEX', 'Label/M', 'primary-text'), Tx('#FF5500', 'Body/L')), IB('eyedropper', 'tonal', 'L')),
  Vt({ w: 'fill', gap: 6 }, Tx('Получится такая схема', 'Label/M', 'on-surface-variant'), H({ w: 'fill', h: 36, r: 12, clip: 1 }, ['#FF6A2A', '#7C2B00', '#FFB59B', '#452A20', '#C4B5FF', '#43359A', '#14100E', '#F6EBE5'].map(k => F({ grow: 1, h: 36, fill: k })))),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Применить', 'filled', 'M')))); };
const pick = (k, on, a) => H({ w: 82, h: 82, r: 18, ai: 'c', jc: 'c', fill: on ? 'secondary-container' : 'surface-container', stroke: on ? { c: 'primary', w: 2 } : null, n: 'pick-' + k }, Sh(k, 58, k === 'arch' ? 64 : 58, a ? art(a) : (on ? 'primary' : 'outline')));
const DlgShape = () => { const s = ShapeScr(); s.n = 'Настройки — выбор формы'; s.H = H0; s.h = H0; const kinds = ['squircle', 'circle', 'arch', 'bun', 'semi', 'leaf', 'cookie4', 'cookie6', 'cookie7', 'cookie9', 'cookie12', 'clover4', 'clover8', 'sunny', 'vsunny', 'flower', 'softburst', 'burst', 'boom', 'puffy', 'gem', 'pent', 'tri', 'diamond', 'slant', 'fan', 'heart']; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 760) / 2, y: 48, w: 760, p: 24, gap: 14, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  H({ w: 'fill', gap: 16, ai: 'c' }, Sh('cookie9', 96, 96, art('c02')), Vt({ w: 'fill', gap: 0 }, Tx('Форма играющего трека', 'Display/S', 'on-surface', { w: 'fill' }), Tx('Сейчас: Cookie 9', 'Body/L', 'on-surface-variant'))),
  H({ w: 'fill', wrap: 1, gap: 8, gapY: 8, n: 'shape-grid' }, kinds.map(k => pick(k, k === 'cookie9')), H({ w: 82, h: 82, r: 18, ai: 'c', jc: 'c', stroke: DASH, n: 'pick-custom' }, PlusDot(40))),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Выбрать', 'filled', 'M')))); };
const DlgReset = () => { const s = AboutScr(); s.n = 'Настройки — сброс'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), DialogCard({ center: 1, y: 200, title: 'Сбросить настройки?', hero: F({ w: 96, h: 96 }, Sh('boom', 96, 96, 'error', { x: 0, y: 0 }), Ic('refresh', 36, 'on-error', { x: 30, y: 30 })), content: Tx('Цвет, формы, шрифты, звук и горячие клавиши вернутся к исходным. Лайки, история и плейлисты останутся.', 'Body/M', 'on-surface-variant', { w: 'fill', align: 'c' }), actions: [Btn('Отмена', 'text', 'M'), Btn('Сбросить', 'danger', 'M', 'refresh')] })); };
const searchHit = (cat, name, sub, right) => H({ w: 'fill', p: [12, 20, 12, 12], gap: 14, ai: 'c', fill: 'surface-low', n: 'search-hit' }, F({ w: 44, h: 44 }, Sh(CAT[cat].sh, 44, 44, CAT[cat].col[0], { x: 0, y: 0 }), Ic(CAT[cat].ic, 22, CAT[cat].col[1], { x: 11, y: 11 })), Vt({ w: 'fill', gap: 0 }, Tx(name, 'Title/M', 'on-surface', { w: 'fill' }), Tx(CAT[cat].t + ' · ' + sub, 'Body/S', 'on-surface-variant', { w: 'fill' })), right);
const SearchSet = () => Shell({ name: 'Настройки — поиск', tab: 'settings', H: H0, query: 'волна', gap: 16, body: [
  H({ w: 'fill', ai: 'c', gap: 12 }, Tx('«волна»', 'Display/M'), Badge('6 совпадений', 4)),
  Sec(null, searchHit('wave', 'Стиль волны', 'Столбики, линии, точки, контур', Dd('Столбики')), searchHit('wave', 'Мини-волна в строках списка', 'Поведение', Sw(1)), searchHit('wave', 'Живой комментарий над волной', 'Поведение', Sw(1)), searchHit('motion', 'Амплитуда волны прогресса', 'Тонкая настройка', H({ gap: 10, ai: 'c' }, Slid(180, .5), Tx('3 px', 'Label/L Em', 'on-surface', { w: 40, align: 'r' }))), searchHit('full', 'Волнистое кольцо вокруг обложки', 'Обложка', Group(['Кольцо', 'Без'], 0)), searchHit('dock', 'Высота волны в панели', 'Размер', H({ gap: 10, ai: 'c' }, Slid(180, .5), Tx('44 px', 'Label/L Em', 'on-surface', { w: 48, align: 'r' }))))] });
const SetSaved = () => { const s = Looks(); s.n = 'Настройки — образ применён'; s.H = H0; s.h = H0; return add(s, U('Snackbar', {}, { txt: { label: 'Образ «Ultraviolet» применён', 'action-label': 'Вернуть' } }, { x: 460, y: 636 })); };
const CompactHub = () => { const Wd = 900, Ht = 600, pW = Wd - 96, pH = Ht - 96; return F({ n: 'Настройки — узкое окно', W: Wd, H: Ht, w: Wd, h: Ht, fill: 'surface-lowest', clip: 1 },
  U('Rail', { tab: 'settings' }, {}, { x: 0, y: 8, h: pH, n: 'rail' }),
  Vt({ x: 88, y: 8, w: pW, h: pH, r: 32, fill: 'surface', clip: 1, n: 'pane' }, H({ w: 'fill', h: 64, p: [12, 12, 0, 24], gap: 12, ai: 'c' }, Tx('Настройки', 'Display/S'), Grow(), U('Caption', {})),
    H({ w: 'fill', wrap: 1, gap: 8, gapY: 8, p: [8, 24, 0, 24] }, CATS.map(q => H({ w: 368, h: 64, p: [0, 16, 0, 10], gap: 12, ai: 'c', r: 20, fill: 'surface-low', n: 'cat-' + q.id }, F({ w: 44, h: 44 }, Sh(q.sh, 44, 44, q.col[0], { x: 0, y: 0 }), Ic(q.ic, 22, q.col[1], { x: 11, y: 11 })), Vt({ w: 'fill', gap: 0 }, Tx(q.t, 'Title/S', 'on-surface', { w: 'fill', maxLines: 1 }), Tx(q.val, 'Body/S', 'on-surface-variant', { w: 'fill', maxLines: 1 })), Ic('chevron-right', 20, 'on-surface-variant'))))),
  DockCompact(Wd)); };

const SETTINGS_FLOW = () => ['Настройки', [Hub(), SearchSet(), Looks(), ColorScr(), ShapeScr(), TypeScr(), WaveScr(), DockScr(), FullScr(), MotionScr(), SoundScr(), PlayScr(), ContentScr(), WindowScr(), KeysScr(), DataScr(), AboutScr(), DlgColor(), DlgShape(), DlgReset(), SetSaved(), CompactHub(), light(ColorScr(2), 'Настройки — цвет, светлая тема'), Object.assign(Hub({ L: LOOKS.violet, n: 'Ultraviolet' }), { theme: 'Dyn Ultraviolet', n: 'Настройки — образ Ultraviolet' })]];
