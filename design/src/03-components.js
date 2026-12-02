// Component definitions. Every combination of `variants` becomes a Figma variant; layers
// named here (title, art, icon…) are what instances override.

const COMPS = {};
const def = (name, variants, build, desc) => { COMPS[name] = { name, variants, build, desc: desc || '' }; };

// ─── Actions ────────────────────────────────────────────────────────────────
const BTN = {
  filled: ['primary', 'on-primary'], tonal: ['secondary-container', 'on-secondary-container'], outlined: [null, 'on-surface'],
  text: [null, 'primary-text'], danger: ['error', 'on-error'], ink: ['on-primary', 'primary'], inverse: ['inverse-surface', 'inverse-on-surface'],
};
const BTN_SZ = { S: [40, 16, 18, 'Label/L'], M: [48, 20, 20, 'Label/L Em'], L: [56, 28, 22, 'Title/M'] };
def('Button', { kind: Object.keys(BTN), size: ['S', 'M', 'L'] }, v => {
  const [bg, on] = BTN[v.kind], [h, px, ic, st] = BTN_SZ[v.size];
  return H({ h, p: [0, px], gap: 8, ai: 'c', jc: 'c', r: h / 2, fill: bg, stroke: v.kind === 'outlined' ? { c: 'outline-variant', w: 1.5 } : null },
    Ic('play', ic, on, { n: 'icon' }), Tx('Кнопка', st, on, { n: 'label' }));
}, 'Полностью скруглённая кнопка M3E. При нажатии угол морфится к 8 px.');

const IBTN = { std: [null, 'on-surface-variant'], tonal: ['secondary-container', 'on-secondary-container'], filled: ['primary', 'on-primary'], outlined: [null, 'on-surface'], accent: [null, 'primary'], ink: ['on-primary', 'primary'] };
const IBTN_SZ = { S: [36, 20], M: [44, 24], L: [56, 28] };
def('IconButton', { style: Object.keys(IBTN), size: ['S', 'M', 'L'] }, v => {
  const [bg, on] = IBTN[v.style], [s, ic] = IBTN_SZ[v.size];
  return H({ w: s, h: s, ai: 'c', jc: 'c', r: s / 2, fill: bg, stroke: v.style === 'outlined' ? { c: 'outline-variant', w: 1.5 } : null }, Ic('more', ic, on, { n: 'icon' }));
});

const PLAY_SZ = { S: [44, 22], M: [64, 30], L: [96, 44] };
def('PlayToggle', { state: ['play', 'pause'], size: ['S', 'M', 'L'], tone: ['primary', 'ink'] }, v => {
  const [s, ic] = PLAY_SZ[v.size], bg = v.tone === 'ink' ? 'on-primary' : 'primary', on = v.tone === 'ink' ? 'primary' : 'on-primary';
  return F({ w: s, h: s },
    v.state === 'pause' ? Sh('cookie12', s, s, bg, { x: 0, y: 0, n: 'shape' }) : Sh('squircle', s, s, bg, { x: 0, y: 0, n: 'shape' }),
    Ic(v.state === 'pause' ? 'pause' : 'play', ic, on, { x: (s - ic) / 2, y: (s - ic) / 2, n: 'icon' }));
}, 'Сквиркл на паузе, cookie-12 во время игры: морфинг формы и есть индикатор состояния.');

def('Chip', { state: ['off', 'on'] }, v => H({ h: 36, p: [0, 14, 0, v.state === 'on' ? 10 : 14], gap: 6, ai: 'c', r: 12, fill: v.state === 'on' ? 'secondary-container' : null, stroke: v.state === 'on' ? null : { c: 'outline-variant', w: 1.5 } },
  v.state === 'on' && Ic('check', 18, 'on-secondary-container', { n: 'check' }), Tx('Чип', 'Label/L', v.state === 'on' ? 'on-secondary-container' : 'on-surface-variant', { n: 'label' })));

const groupRadius = (pos, sel) => {
  if (sel === '1') return 22;
  return pos === 'first' ? [22, 6, 6, 22] : pos === 'last' ? [6, 22, 22, 6] : 6;
};
def('GroupItem', { pos: ['first', 'mid', 'last'], sel: ['0', '1'] }, v => H({ h: 44, p: [0, 20], ai: 'c', jc: 'c', r: groupRadius(v.pos, v.sel), fill: v.sel === '1' ? 'primary' : 'surface-high' },
  Tx('Пункт', 'Label/L Em', v.sel === '1' ? 'on-primary' : 'on-surface-variant', { n: 'label' })), 'Connected button group: выбранный сегмент морфится в пилюлю.');

def('Tab', { sel: ['0', '1'] }, v => Vt({ gap: 8, ai: 'c', p: [10, 4, 0, 4] },
  Tx('Вкладка', v.sel === '1' ? 'Title/S' : 'Label/L', v.sel === '1' ? 'primary-text' : 'on-surface-variant', { n: 'label' }),
  F({ w: 36, h: 4, r: [4, 4, 0, 0], fill: v.sel === '1' ? 'primary' : null, n: 'indicator' })));

def('Switch', { on: ['0', '1'] }, v => F({ w: 52, h: 32, r: 16, fill: v.on === '1' ? 'primary' : 'surface-highest', stroke: v.on === '1' ? null : { c: 'outline', w: 2 } },
  v.on === '1'
    ? F({ x: 22, y: 2, w: 28, h: 28, r: 14, fill: 'on-primary', dir: 'h', ai: 'c', jc: 'c' }, Ic('check', 16, 'primary'))
    : F({ x: 8, y: 8, w: 16, h: 16, r: 8, fill: 'outline' })));

// ─── Navigation ─────────────────────────────────────────────────────────────
def('NavItem', { sel: ['0', '1'] }, v => Vt({ w: 76, gap: 4, ai: 'c' },
  H({ w: v.sel === '1' ? 64 : 56, h: 36, r: 18, ai: 'c', jc: 'c', fill: v.sel === '1' ? 'primary' : null, n: 'indicator' }, Ic('home', 24, v.sel === '1' ? 'on-primary' : 'on-surface-variant', { n: 'icon' })),
  Tx('Пункт', v.sel === '1' ? 'Label/M Em' : 'Label/M', v.sel === '1' ? 'on-surface' : 'on-surface-variant', { n: 'label' })));

const RAIL = [['home', 'home-filled', 'Главная'], ['search', 'search', 'Поиск'], ['heart', 'heart-filled', 'Лайки'], ['library', 'library-filled', 'Плейлисты'], ['history', 'history', 'Недавнее']];
const TABS = ['home', 'search', 'likes', 'lists', 'history', 'settings', 'none'];
def('Rail', { tab: TABS }, v => Vt({ w: 88, h: 692, ai: 'c', jc: 'sb', p: [8, 0, 8, 0] },
  Vt({ gap: 12, ai: 'c' }, F({ w: 48, h: 64, n: 'logo-wrap' }, Object.assign(Logo(48), { x: 0, y: 4 })),
    RAIL.map((r, i) => { const on = TABS[i] === v.tab; return U('NavItem', { sel: on ? '1' : '0' }, { txt: { label: r[2] }, ic: { icon: on ? r[1] : r[0] } }, { n: 'nav-' + TABS[i] }); })),
  U('IconButton', { style: v.tab === 'settings' ? 'filled' : 'std', size: 'M' }, { ic: { icon: 'settings' } }, { n: 'settings' })),
  'Вертикальный рейл M3E: активный индикатор залит primary, а не тональным цветом.');

def('Caption', {}, () => H({ gap: 2, n: 'caption' }, ['minimize', 'maximize', 'close'].map(i => H({ w: 40, h: 32, ai: 'c', jc: 'c', r: 12, n: i }, Ic(i, 18, 'on-surface-variant')))), 'Кнопки окна вместо системной рамки (no-frame).');

def('SearchBar', { state: ['empty', 'filled'] }, v => H({ w: 560, h: 56, r: 28, fill: 'surface-high', p: [0, 8, 0, 20], gap: 12, ai: 'c' },
  Ic('search', 24, v.state === 'filled' ? 'primary' : 'on-surface-variant', { n: 'icon' }),
  Tx(v.state === 'filled' ? 'лоу-фай' : 'Треки, артисты, плейлисты', 'Body/L', v.state === 'filled' ? 'on-surface' : 'on-surface-variant', { n: 'query', w: 'fill', maxLines: 1 }),
  v.state === 'filled'
    ? U('IconButton', { style: 'std', size: 'S' }, { ic: { icon: 'close' } }, { n: 'clear' })
    : H({ h: 28, p: [0, 10], r: 8, ai: 'c', fill: 'surface-highest', n: 'hint' }, Tx('Ctrl K', 'Label/M', 'on-surface-variant'))));

// ─── Player ─────────────────────────────────────────────────────────────────
const DOCK_W = 1264;
function dockLeft(state) {
  const on = state === 'playing';
  return H({ w: 300, gap: 12, ai: 'c', n: 'now' },
    on ? Sh('cookie9', 64, 64, art('c01'), { n: 'art' }) : Sh('squircle', 64, 64, art('c01'), { n: 'art' }),
    Vt({ w: 'fill', gap: 0 }, Tx('Тихий прилив', 'Title/M', 'on-surface', { n: 'title', w: 'fill', maxLines: 1 }), Tx('Мира Соль', 'Body/M', 'on-surface-variant', { n: 'artist', w: 'fill', maxLines: 1 })),
    U('IconButton', { style: 'accent', size: 'S' }, { ic: { icon: 'heart-filled' } }, { n: 'like' }));
}
const dockTransport = st => H({ gap: 2, ai: 'c', n: 'transport' },
  U('IconButton', { style: 'std', size: 'M' }, { ic: { icon: 'previous' } }, { n: 'prev' }),
  U('PlayToggle', { state: st, size: 'M', tone: 'primary' }, {}, { n: 'play' }),
  U('IconButton', { style: 'std', size: 'M' }, { ic: { icon: 'next' } }, { n: 'next' }));
const dockSlider = () => H({ w: 72, h: 20, ai: 'c', gap: 2, n: 'volume-slider' }, F({ w: 44, h: 8, r: [4, 2, 2, 4], fill: 'primary' }), F({ w: 3, h: 20, r: 2, fill: 'primary' }), F({ w: 'fill', h: 8, r: [2, 4, 4, 2], fill: 'surface-highest' }));
const dockRight = () => H({ gap: 0, ai: 'c', n: 'tools' },
  U('IconButton', { style: 'accent', size: 'S' }, { ic: { icon: 'shuffle' } }, { n: 'shuffle' }),
  U('IconButton', { style: 'std', size: 'S' }, { ic: { icon: 'repeat' } }, { n: 'repeat' }),
  Gap(6), Ic('volume', 20, 'on-surface-variant', { n: 'volume' }), Gap(6), dockSlider(), Gap(6),
  U('IconButton', { style: 'std', size: 'S' }, { ic: { icon: 'queue' } }, { n: 'queue' }),
  U('IconButton', { style: 'std', size: 'S' }, { ic: { icon: 'expand' } }, { n: 'expand' }));

def('Dock', { state: ['playing', 'paused', 'loading', 'idle', 'error'] }, v => {
  const box = { w: DOCK_W, h: 84, r: 42, fill: 'surface-high', p: [0, 18, 0, 10], gap: 16, ai: 'c' };
  if (v.state === 'idle') return H(box, Gap(4), H({ w: 64, h: 64, ai: 'c', jc: 'c', r: 32, fill: 'surface-highest', n: 'art' }, Ic('note', 28, 'on-surface-variant')), Tx('Выберите трек, чтобы начать', 'Title/M', 'on-surface', { n: 'title', w: 'fill' }), U('IconButton', { style: 'std', size: 'S' }, { ic: { icon: 'queue' } }, { n: 'queue' }));
  if (v.state === 'loading') return H(box, Gap(4), F({ w: 64, h: 64 }, Object.assign(Loader(52, 'primary'), { x: 6, y: 6 })), Vt({ w: 240, gap: 0 }, Tx('Загружаем трек…', 'Title/M', 'on-surface', { n: 'title', w: 'fill' }), Tx('Сегменты 12 из 48', 'Body/M', 'on-surface-variant', { n: 'artist', w: 'fill' })), F({ grow: 1, h: 16, n: 'wave-slot' }, WavyLine(560, .24, 'primary', 'surface-highest')), U('IconButton', { style: 'std', size: 'S' }, { ic: { icon: 'queue' } }, { n: 'queue' }));
  if (v.state === 'error') return H(box, Gap(4), H({ w: 64, h: 64, ai: 'c', jc: 'c', r: 32, fill: 'error-container', n: 'art' }, Ic('error', 28, 'on-error-container')), Vt({ grow: 1, gap: 0 }, Tx('Не удалось открыть поток', 'Title/M', 'on-surface', { n: 'title', w: 'fill' }), Tx('SoundCloud вернул 403. Ключ обновляется автоматически.', 'Body/M', 'error', { n: 'artist', w: 'fill' })), U('Button', { kind: 'tonal', size: 'S' }, { txt: { label: 'Повторить' }, ic: { icon: 'refresh' } }, { n: 'retry' }), U('IconButton', { style: 'std', size: 'S' }, { ic: { icon: 'queue' } }, { n: 'queue' }));
  return H(box, dockLeft(v.state), dockTransport(v.state === 'playing' ? 'pause' : 'play'),
    H({ grow: 1, gap: 10, ai: 'c', n: 'seek' }, Tx('1:24', 'Label/M Em', 'on-surface-variant', { n: 'pos' }), Wave(312, 44, 3.2, .42, 'primary', 'outline-variant', { n: 'wave' }), Tx('3:42', 'Label/M Em', 'on-surface-variant', { n: 'dur' })),
    dockRight());
}, 'Волновая панель плеера — главная подпись интерфейса: вместо тонкой полоски настоящая форма волны трека.');

// ─── Lists ──────────────────────────────────────────────────────────────────
const rowRadius = (pos, state) => {
  if (state === 'current' || state === 'playing') return 28;
  const o = 24, i = 6;
  return pos === 'first' ? [o, o, i, i] : pos === 'last' ? [i, i, o, o] : pos === 'solo' ? o : i;
};
def('LikePill', { liked: ['0', '1'] }, v => H({ h: 32, p: [0, 12, 0, 10], gap: 6, ai: 'c', r: 16, fill: v.liked === '1' ? 'primary' : 'secondary-container' },
  Ic(v.liked === '1' ? 'heart-filled' : 'heart', 18, v.liked === '1' ? 'on-primary' : 'on-secondary-container', { n: 'icon' }), Tx('12 тыс.', 'Label/M Em', v.liked === '1' ? 'on-primary' : 'on-secondary-container', { n: 'count' })));

def('TrackRow', { pos: ['first', 'mid', 'last', 'solo'], state: ['default', 'hover', 'current', 'playing', 'loading'] }, v => {
  const cur = v.state === 'current' || v.state === 'playing';
  const on = cur ? 'on-primary-container' : 'on-surface', onV = cur ? 'on-primary-container' : 'on-surface-variant';
  const bg = cur ? 'primary-container' : v.state === 'hover' ? 'surface-high' : 'surface-low';
  const artNode = v.state === 'playing' ? Sh('cookie9', 52, 52, art('c01'), { n: 'art' }) : Sh('squircle', 52, 52, art('c01'), { n: 'art' });
  return H({ w: 1104, h: 72, r: rowRadius(v.pos, v.state), fill: bg, p: [0, 8, 0, 10], gap: 14, ai: 'c' },
    artNode,
    Vt({ w: 'fill', gap: 0, n: 'text' }, Tx('Тихий прилив', 'Title/M', on, { n: 'title', w: 'fill', maxLines: 1 }),
      H({ gap: 4, ai: 'c', n: 'meta' }, Tx('Мира Соль', 'Body/M', onV, { n: 'artist' }), Tx('·', 'Body/M', onV, { n: 'dot' }), Ic('play', 14, onV, { n: 'plays-icon' }), Tx('281 тыс.', 'Body/M', onV, { n: 'plays' }))),
    Wave(164, 32, 2.4, cur ? .42 : 0, cur ? 'on-primary-container' : 'primary', cur ? c('on-primary-container', .35) : 'outline-variant', { n: 'mini-wave', bar: 2, gap: 2 }),
    U('LikePill', { liked: '0' }, {}, { n: 'like' }),
    Tx('3:42', 'Label/M', onV, { n: 'dur', w: 34, align: 'r' }),
    H({ w: 40, h: 40, ai: 'c', jc: 'c', n: 'trailing' },
      v.state === 'playing' ? Eq('on-primary-container') : v.state === 'loading' ? Loader(28, 'primary') : (v.state === 'hover' || v.state === 'current') ? H({ w: 36, h: 36, r: 18, ai: 'c', jc: 'c', fill: cur ? 'primary' : 'secondary-container' }, Ic('play', 18, cur ? 'on-primary' : 'on-secondary-container')) : null),
    U('IconButton', { style: 'std', size: 'S' }, { ic: { icon: 'more' } }, { n: 'more' }));
}, 'Сегментный список M3E: внешние углы 24, внутренние 6. Текущий трек морфится в пилюлю 28 с обложкой-cookie.');

def('MiniRow', { pos: ['first', 'mid', 'last', 'solo'], state: ['default', 'current'] }, v => {
  const cur = v.state === 'current', on = cur ? 'on-primary-container' : 'on-surface', onV = cur ? 'on-primary-container' : 'on-surface-variant';
  return H({ w: 328, h: 60, r: rowRadius(v.pos, cur ? 'current' : 'default'), fill: cur ? 'primary-container' : 'surface-container', p: [0, 12, 0, 10], gap: 12, ai: 'c' },
    cur ? Sh('cookie9', 40, 40, art('c02'), { n: 'art' }) : Sh('squircle', 40, 40, art('c02'), { n: 'art' }),
    Vt({ w: 'fill', gap: 0 }, Tx('Неоновый дождь', 'Title/S', on, { n: 'title', w: 'fill', maxLines: 1 }), Tx('Ночной рейс', 'Body/S', onV, { n: 'artist', w: 'fill', maxLines: 1 })),
    Tx('2:58', 'Label/M', onV, { n: 'dur' }));
});

def('TrackCard', { size: ['large', 'small'], state: ['default', 'playing', 'hover'] }, v => {
  const w = v.size === 'large' ? 336 : 152;
  return Vt({ w, gap: 8 },
    F({ w, h: 192, r: 28, fill: art('c02'), n: 'art', clip: 1 },
      v.state !== 'default' && H({ x: w - 56, y: 192 - 56, w: 44, h: 44, r: 22, ai: 'c', jc: 'c', fill: 'primary', n: 'badge' }, v.state === 'playing' ? Eq('on-primary') : Ic('play', 22, 'on-primary'))),
    Vt({ w: 'fill', gap: 2 }, Tx('Неоновый дождь', 'Title/S', v.state === 'playing' ? 'primary-text' : 'on-surface', { n: 'title', w: 'fill', maxLines: 2 }), Tx('Ночной рейс', 'Body/S', 'on-surface-variant', { n: 'artist', w: 'fill', maxLines: 1 })));
}, 'Карточка multi-browse карусели: большой слот 336, обычные 152.');

def('ArtistCard', { hover: ['0', '1'] }, v => Vt({ w: 168, gap: 10, ai: 'c' },
  v.hover === '1' ? Sh('cookie12', 168, 168, art('c06'), { n: 'art' }) : Sh('circle', 168, 168, art('c06'), { n: 'art' }),
  Vt({ w: 'fill', gap: 0, ai: 'c' }, Tx('Ночной рейс', 'Title/M', 'on-surface', { n: 'title', w: 'fill', align: 'c', maxLines: 1 }), Tx('48 тыс. подписчиков', 'Body/S', 'on-surface-variant', { n: 'meta', w: 'fill', align: 'c', maxLines: 1 }))), 'Артист всегда круг; при наведении — cookie-12.');

def('ListCard', { kind: ['arch', 'radio'] }, v => Vt({ w: 168, gap: 10 },
  v.kind === 'radio' ? Sh('softburst', 168, 168, art('c12'), { n: 'art' }) : Sh('arch', 168, 196, art('c04'), { n: 'art' }),
  Vt({ w: 'fill', gap: 0 }, Tx('Ночная смена', 'Title/M', 'on-surface', { n: 'title', w: 'fill', maxLines: 1 }), Tx('24 трека · Обочина', 'Body/S', 'on-surface-variant', { n: 'meta', w: 'fill', maxLines: 1 }))), 'Плейлист всегда арка, радио всегда солнце.');

def('Stat', {}, () => Vt({ gap: 2, n: 'stat' }, Tx('281 тыс.', 'Numeric/L', 'on-surface', { n: 'value' }), Tx('прослушиваний', 'Label/M', 'on-surface-variant', { n: 'label' })));
// Digits sit about half a pixel up and left of their line box, so the padding is uneven on purpose.
def('CountBadge', {}, () => H({ h: 28, p: [1, 12, 0, 13], ai: 'c', r: 14, fill: 'tertiary-container' }, Tx('2,4 тыс.', 'Label/M Em', 'on-tertiary-container', { n: 'label' })));
def('SourceChip', {}, () => H({ h: 24, p: [0, 10], ai: 'c', r: 12, fill: 'surface-highest' }, Tx('LRCLIB', 'Label/M Em', 'on-surface-variant', { n: 'label' })));

def('MenuItem', { state: ['default', 'hover', 'danger'] }, v => H({ w: 256, h: 44, p: [0, 12], gap: 12, ai: 'c', r: 12, fill: v.state === 'hover' ? 'tertiary-container' : null },
  Ic('next', 20, v.state === 'danger' ? 'error' : v.state === 'hover' ? 'on-tertiary-container' : 'on-surface-variant', { n: 'icon' }),
  Tx('Пункт меню', 'Label/L', v.state === 'danger' ? 'error' : v.state === 'hover' ? 'on-tertiary-container' : 'on-surface', { n: 'label', w: 'fill', maxLines: 1 })));

def('Snackbar', {}, () => H({ h: 52, p: [0, 8, 0, 20], gap: 20, ai: 'c', r: 16, fill: 'inverse-surface' }, Tx('Добавлено в «Ночная смена»', 'Body/M', 'inverse-on-surface', { n: 'label' }), H({ h: 36, p: [0, 12], ai: 'c', r: 18, n: 'action' }, Tx('Открыть', 'Label/L Em', 'inverse-primary', { n: 'action-label' }))));

def('TextField', { state: ['default', 'focus', 'error'] }, v => Vt({ w: 340, gap: 4 },
  Vt({ w: 'fill', h: 60, p: [10, 16], gap: 0, jc: 'c', r: [16, 16, 4, 4], fill: 'surface-highest', stroke: null, n: 'field' },
    Tx('Название', 'Label/M', v.state === 'error' ? 'error' : v.state === 'focus' ? 'primary-text' : 'on-surface-variant', { n: 'caption' }),
    Tx('Ночная смена', 'Body/L', 'on-surface', { n: 'value', w: 'fill', maxLines: 1 })),
  F({ w: 'fill', h: v.state === 'default' ? 1 : 3, r: 2, fill: v.state === 'error' ? 'error' : v.state === 'focus' ? 'primary' : 'outline', n: 'underline' })));

def('Comment', {}, () => H({ w: 760, gap: 12, n: 'comment' },
  Sh('circle', 40, 40, art('c10'), { n: 'avatar' }),
  Vt({ w: 'fill', gap: 2 }, H({ gap: 8, ai: 'c' }, Tx('sasha_nights', 'Title/S', 'on-surface', { n: 'name' }), H({ h: 22, p: [0, 8], r: 11, ai: 'c', fill: 'primary-container', n: 'stamp' }, Tx('1:24', 'Label/M Em', 'on-primary-container', { n: 'time' })), Tx('2 дня назад', 'Label/M', 'on-surface-variant', { n: 'ago' })),
    Tx('Вот этот переход на минуте двадцать — просто космос.', 'Body/M', 'on-surface', { n: 'body', w: 'fill' }))));
