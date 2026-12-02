// Screens, part A: shell, shared blocks, onboarding, home, search, library.

const W0 = 1280, H0 = 800;
const TR = [
  ['Тихий прилив', 'Мира Соль', '281 тыс.', '3:42', '12 тыс.', 'c01'],
  ['Неоновый дождь', 'Ночной рейс', '94 тыс.', '2:58', '3,1 тыс.', 'c02'],
  ['Soft Static', 'Kōda', '1,2 млн', '4:07', '48 тыс.', 'c13'],
  ['Полночь на Садовом', 'Обочина', '56 тыс.', '3:15', '1,9 тыс.', 'c11'],
  ['Кислород', 'VANTA', '403 тыс.', '2:36', '21 тыс.', 'c05'],
  ['Стеклянный город', 'Lumen Kid', '77 тыс.', '5:01', '2,4 тыс.', 'c08'],
  ['Low Tide', 'Aya Reyes', '612 тыс.', '3:28', '30 тыс.', 'c06'],
  ['Пятый этаж', 'Тёплый шум', '18 тыс.', '2:21', '640', 'c18'],
  ['Орбита', 'Kōda', '340 тыс.', '3:54', '17 тыс.', 'c17'],
  ['Ржавый закат', 'Обочина', '41 тыс.', '4:12', '980', 'c20'],
  ['Ghost Signal', 'VANTA', '220 тыс.', '3:03', '9,7 тыс.', 'c19'],
  ['Сон в электричке', 'Мира Соль', '129 тыс.', '6:18', '6,2 тыс.', 'c10'],
];
const ARTISTS = [['Мира Соль', '48 тыс. подписчиков', 'c15'], ['Ночной рейс', '112 тыс. подписчиков', 'c06'], ['Kōda', '1,4 млн подписчиков', 'c13'], ['Обочина', '9,8 тыс. подписчиков', 'c16'], ['VANTA', '320 тыс. подписчиков', 'c19'], ['Lumen Kid', '27 тыс. подписчиков', 'c10'], ['Aya Reyes', '640 тыс. подписчиков', 'c04'], ['Тёплый шум', '3,2 тыс. подписчиков', 'c08'], ['Сигнал', '71 тыс. подписчиков', 'c02'], ['Дом 12', '15 тыс. подписчиков', 'c14']];
const LISTS = [['Ночная смена', '24 трека · Обочина', 'c04'], ['Лоу-фай на утро', '58 треков · Мира Соль', 'c11'], ['Тёплый аналог', '31 трек · Тёплый шум', 'c08'], ['Кислотный дом', '42 трека · VANTA', 'c05'], ['После дождя', '17 треков · Lumen Kid', 'c06'], ['Берег', '12 треков · Aya Reyes', 'c10'], ['Пыль и плёнка', '36 треков · Kōda', 'c18'], ['Бетон', '20 треков · VANTA', 'c17'], ['Вечерний эфир', '64 трека · Сигнал', 'c15'], ['Ultra', '9 треков · Дом 12', 'c14']];
const GENRES = ['lofi', 'hip-hop', 'electronic', 'house', 'techno', 'phonk', 'pop', 'rock', 'indie', 'r&b', 'jazz', 'ambient', 'drum & bass', 'dubstep', 'trap', 'classical', 'metal', 'chill'];
const GCOL = [['primary', 'on-primary'], ['lime', 'on-lime'], ['tertiary', 'on-tertiary'], ['pink', 'on-pink'], ['sky', 'on-sky'], ['secondary', 'on-secondary']];
const GSH = ['cookie12', 'arch', 'clover4', 'squircle', 'softburst', 'gem', 'flower', 'bun', 'puffy', 'cookie6', 'semi', 'vsunny', 'leaf', 'burst', 'fan', 'clover8', 'boom', 'cookie9'];

const Rows = (idx, o) => {
  o = o || {};
  return Vt({ w: 'fill', gap: 2, n: 'tracks' }, idx.map((id, i) => {
    const t = TR[id], last = idx.length - 1;
    const pos = idx.length === 1 ? 'solo' : i === 0 ? 'first' : i === last ? 'last' : 'mid';
    const state = o.cur === i ? (o.curState || 'playing') : o.hover === i ? 'hover' : o.loading === i ? 'loading' : 'default';
    const ov = { txt: { title: t[0], artist: t[1], plays: t[2], dur: t[3], count: t[4] }, art: { art: t[5] } };
    if ((o.liked || []).includes(i)) ov.sw = { like: { liked: '1' } };
    return U('TrackRow', { pos, state }, ov, { w: 'fill', n: 'row-' + (i + 1) });
  }));
};
const Mini = (idx, o) => {
  o = o || {};
  return Vt({ w: 'fill', gap: 2, n: 'mini-list' }, idx.map((id, i) => {
    const t = TR[id], last = idx.length - 1;
    const pos = idx.length === 1 ? 'solo' : i === 0 ? 'first' : i === last ? 'last' : 'mid';
    return U('MiniRow', { pos, state: o.cur === i ? 'current' : 'default' }, { txt: { title: t[0], artist: t[1], dur: t[3] }, art: { art: t[5] } }, { w: 'fill' });
  }));
};
const Btn = (label, kind, size, icon) => U('Button', { kind: kind || 'filled', size: size || 'M' }, icon ? { txt: { label }, ic: { icon } } : { txt: { label }, hide: ['icon'] });
const IB = (icon, style, size, o) => U('IconButton', { style: style || 'std', size: size || 'M' }, { ic: { icon } }, o);
const PlayShuffle = () => H({ gap: 8, ai: 'c', n: 'play-buttons' }, Btn('Слушать', 'filled', 'M', 'play'), Btn('Перемешать', 'tonal', 'M', 'shuffle'));
const SecHead = (title, action) => H({ w: 'fill', h: 40, ai: 'c', jc: 'sb', n: 'section-header' }, Tx(title, 'Display/XS'), action && Btn(action, 'text', 'S'));
const Card = (i, size, state) => { const t = TR[i % TR.length]; return U('TrackCard', { size: size || 'small', state: state || 'default' }, { txt: { title: t[0], artist: t[1] }, art: { art: t[5] } }); };
const Carousel = (from, o) => H({ w: 'fill', gap: 16, clip: 1, n: 'carousel' }, Card(from, 'large', o && o.state), [1, 2, 3, 4].map(i => Card(from + i, 'small')));
const ArtistC = (i, hover) => U('ArtistCard', { hover: hover ? '1' : '0' }, { txt: { title: ARTISTS[i][0], meta: ARTISTS[i][1] }, art: { art: ARTISTS[i][2] } });
const ListC = (i, kind) => U('ListCard', { kind: kind || 'arch' }, { txt: { title: LISTS[i][0], meta: LISTS[i][1] }, art: { art: LISTS[i][2] } });
const Group = (items, sel) => H({ gap: 2, n: 'button-group' }, items.map((t, i) => U('GroupItem', { pos: i === 0 ? 'first' : i === items.length - 1 ? 'last' : 'mid', sel: sel === i ? '1' : '0' }, { txt: { label: t } })));
// drop lowers the pill to the middle of the lowercase letters next to it: the text box centers on capitals, which sit higher.
const Badge = (t, drop) => H({ p: [(drop || 0) * 2, 0, 0, 0], n: 'badge-wrap' }, U('CountBadge', {}, { txt: { label: t } }));
const ErrorBox = (text, action) => H({ w: 'fill', p: [12, 12, 12, 16], gap: 12, ai: 'c', r: 20, fill: 'error-container', n: 'error-box' }, Ic('error', 24, 'on-error-container'), Tx(text, 'Body/M', 'on-error-container', { w: 'fill' }), action && Btn(action, 'danger', 'S', 'refresh'));

function Empty(shape, fill, icon, on, title, body, action, o) {
  o = o || {};
  const s = o.size || 176;
  return Vt({ w: 'fill', grow: o.grow == null ? 1 : o.grow, gap: 16, ai: 'c', jc: 'c', n: 'empty-state', p: o.p },
    F({ w: s, h: s }, Sh(shape, s, s, fill, { x: 0, y: 0 }), Ic(icon, s * .36, on, { x: s * .32, y: s * .32 })),
    Vt({ gap: 8, ai: 'c', w: 520 }, Tx(title, 'Display/S', 'on-surface', { w: 'fill', align: 'c' }), Tx(body, 'Body/L', 'on-surface-variant', { w: 'fill', align: 'c' })),
    action);
}

// The window: rail, rounded content pane and the wave dock on an almost-black backdrop.
function Shell(o) {
  const W = o.W || W0, Ht = o.H || H0, dockH = o.dock === 'none' ? 0 : 100;
  const qw = o.queue ? 376 : 0, paneW = W - 88 - 8 - qw, paneH = Ht - 8 - (dockH || 8);
  const head = o.noHead ? H({ w: 'fill', h: 40, p: [8, 12, 0, 0], jc: 'e', n: 'header' }, U('Caption', {})) : H({ w: 'fill', h: 72, p: [16, 12, 0, 40], gap: 12, ai: 'c', n: 'header' },
    o.back && IB('back', 'tonal', 'M', { n: 'back' }),
    U('SearchBar', { state: o.query ? 'filled' : 'empty' }, o.query ? { txt: { query: o.query } } : o.placeholder ? { txt: { query: o.placeholder }, hide: ['hint'] } : {}, { n: 'search' }),
    Grow(), !o.queue && U('Caption', {}));
  return F({ n: o.name, W, H: Ht, w: W, h: Ht, fill: 'surface-lowest', clip: 1, theme: o.theme, r: 0 },
    U('Rail', { tab: o.tab || 'none' }, {}, { x: 0, y: 8, h: paneH, n: 'rail' }),
    Vt({ x: 88, y: 8, w: paneW, h: paneH, r: 32, fill: 'surface', clip: 1, n: 'pane' }, head,
      Vt({ w: 'fill', grow: 1, p: o.noPad ? 0 : [o.padT == null ? 12 : o.padT, 40, 0, 40], gap: o.gap == null ? 20 : o.gap, n: 'body' }, o.body)),
    o.queue && Object.assign(o.queue, { x: W - 8 - 368, y: 8, h: paneH }),
    dockH ? U('Dock', { state: o.dock || 'playing' }, {}, { x: 8, y: Ht - 92, n: 'dock', w: W - 16 }) : null,
    o.top);
}
const add = (s, ...kids) => { s.kids.push(...kids.flat(9).filter(Boolean)); return s; };

// ─── Splash & onboarding ────────────────────────────────────────────────────
const Splash = () => F({ n: 'Запуск', W: W0, H: H0, w: W0, h: H0, fill: 'primary', clip: 1 },
  Sh('cookie12', 760, 760, 'primary-container', { x: 260, y: 20, op: .55 }),
  Sh('softburst', 300, 300, 'lime', { x: -90, y: 560 }),
  Sh('arch', 220, 300, 'tertiary', { x: 1100, y: 590 }),
  Sh('flower', 180, 180, 'pink', { x: 1120, y: -40 }),
  Vt({ x: 0, y: 0, w: W0, h: H0, ai: 'c', jc: 'c', gap: 24 },
    Logo(120, 'on-primary', 'primary'),
    Tx('SC Desktop', 'Display/L', 'on-primary'),
    H({ gap: 10, ai: 'c' }, Loader(24, 'on-primary'), Tx('Получаем ключ доступа…', 'Title/M', 'on-primary'))),
  U('Caption', {}, {}, { x: W0 - 132, y: 8 }));

function genreCell(i, size, on) {
  const col = GCOL[i % GCOL.length], s = GSH[i % GSH.length];
  return F({ w: size, h: size, n: 'genre-' + GENRES[i] },
    Sh(s, size, size, on ? col[0] : 'surface-high', { x: 0, y: 0, n: 'shape' }),
    H({ x: 0, y: 0, w: size, h: size, ai: 'c', jc: 'c', n: 'label-wrap' }, Tx(GENRES[i], 'Title/S', on ? col[1] : 'on-surface-variant', { n: 'label' })),
    on && H({ x: size - 30, y: 2, w: 28, h: 28, r: 14, ai: 'c', jc: 'c', fill: 'on-surface', n: 'check' }, Ic('check', 18, 'surface')));
}
function Onboarding(name, sel, key) {
  const keyCard = key === 'busy'
    ? H({ w: 'fill', p: [14, 16], gap: 14, ai: 'c', r: 20, fill: 'surface-container', n: 'key-status' }, Loader(26), Tx('Получаем ключ доступа из веб-версии SoundCloud…', 'Body/M', 'on-surface', { w: 'fill' }))
    : key === 'fail'
      ? H({ w: 'fill', p: [12, 12, 12, 16], gap: 14, ai: 'c', r: 20, fill: 'error-container', n: 'key-status' }, Ic('key', 24, 'on-error-container'), Tx('Не удалось получить ключ. Поиск может не работать.', 'Body/M', 'on-error-container', { w: 'fill' }), Btn('Повторить', 'danger', 'S', 'refresh'))
      : H({ w: 'fill', p: [14, 16], gap: 14, ai: 'c', r: 20, fill: 'surface-container', n: 'key-status' }, H({ w: 26, h: 26, r: 13, fill: 'primary', ai: 'c', jc: 'c' }, Ic('check', 18, 'on-primary')), Tx('Ключ доступа готов (источник: кэш)', 'Body/M', 'on-surface', { w: 'fill' }));
  const cells = GENRES.map((_, i) => genreCell(i, 124, sel.includes(i)));
  return F({ n: name, W: W0, H: H0, w: W0, h: H0, fill: 'surface', clip: 1 },
    Vt({ x: 56, y: 48, w: 460, h: 704, jc: 'sb', n: 'intro' },
      Vt({ w: 'fill', gap: 20 }, Logo(64),
        Tx('Что вы\nлюбите\nслушать?', 'Display/L', 'on-surface', { w: 'fill' }),
        Tx('Неофициальный клиент SoundCloud: поиск, артисты, плейлисты, очередь и избранное. Вход в аккаунт не нужен.', 'Body/L', 'on-surface-variant', { w: 'fill' })),
      Vt({ w: 'fill', gap: 16 }, keyCard,
        H({ gap: 8, ai: 'c' }, Btn(sel.length ? 'Начать слушать' : 'Продолжить без жанров', 'filled', 'L', sel.length ? 'play' : null), Btn('Пропустить', 'text', 'L')))),
    H({ x: 566, y: 92, w: 668, wrap: 1, gap: 12, gapY: 12, n: 'genre-wall' }, cells),
    H({ x: 566, y: 56, w: 668, jc: 'sb', ai: 'c' }, Tx(sel.length ? `Выбрано: ${sel.length}` : 'Выберите жанры, на главной появятся подборки', 'Title/M', sel.length ? 'primary-text' : 'on-surface-variant')),
    U('Caption', {}, {}, { x: W0 - 132, y: 8 }));
}

// ─── Home ───────────────────────────────────────────────────────────────────
const HeroTile = () => F({ w: 724, h: 300, r: 40, fill: 'primary', clip: 1, n: 'hero' },
  Sh('cookie12', 390, 390, art('c01'), { x: 374, y: -45, n: 'hero-art' }),
  F({ x: 340, y: 192, w: 96, h: 96, n: 'live' }, Sh('softburst', 96, 96, 'lime', { x: 0, y: 0 }), Object.assign(Eq('on-lime', 1.6), { x: 34, y: 35 })),
  Tx('ПРОДОЛЖИТЬ СЛУШАТЬ', 'Label/M Em', 'on-primary', { x: 32, y: 28 }),
  Tx('Тихий\nприлив', 'Display/M', 'on-primary', { x: 32, y: 50 }),
  Tx('Мира Соль', 'Title/L', 'on-primary', { x: 32, y: 152 }),
  H({ x: 32, y: 208, gap: 14, ai: 'c', n: 'hero-player' }, U('PlayToggle', { state: 'pause', size: 'M', tone: 'ink' }), Wave(212, 56, 3.2, .42, 'on-primary', c('on-primary', .28), { n: 'hero-wave' })));
const SideTiles = () => Vt({ w: 364, gap: 16, n: 'side-tiles' },
  F({ w: 364, h: 142, r: 32, fill: 'lime', clip: 1, n: 'radio-tile' },
    F({ x: 228, y: -10, w: 164, h: 164 }, Sh('burst', 164, 164, 'on-lime', { x: 0, y: 0 }), Ic('radio', 60, 'lime', { x: 52, y: 52 })),
    Tx('Радио\nпо треку', 'Display/XS', 'on-lime', { x: 24, y: 22 }), Tx('Похоже на «Тихий прилив»', 'Body/S', 'on-lime', { x: 24, y: 104 })),
  F({ w: 364, h: 142, r: 32, fill: 'pink', clip: 1, n: 'likes-tile' },
    Sh('heart', 176, 160, 'on-pink', { x: 214, y: 6 }),
    Tx('128', 'Display/M', 'on-pink', { x: 24, y: 18 }), Tx('лайков на этом компьютере', 'Body/S', 'on-pink', { x: 24, y: 104 })));
const Bento = () => H({ w: 'fill', gap: 16, n: 'bento' }, HeroTile(), SideTiles());

const Home = () => Shell({ name: 'Главная', tab: 'home', body: [Bento(), Vt({ w: 'fill', gap: 8 }, SecHead('Лоу-фай', 'Показать всё'), Carousel(1, { state: 'hover' }))] });
const HomeFull = () => Shell({ name: 'Главная — вся страница', tab: 'home', H: 1420, body: [Bento(),
  Vt({ w: 'fill', gap: 8 }, SecHead('Лоу-фай', 'Показать всё'), Carousel(1, { state: 'hover' })),
  Vt({ w: 'fill', gap: 8 }, SecHead('Хаус', 'Показать всё'), Carousel(5)),
  Vt({ w: 'fill', gap: 8 }, SecHead('Эмбиент', 'Показать всё'), Carousel(8))] });
const Skel = (w, h, r, o) => F(Object.assign({ w, h, r: r == null ? 12 : r, fill: 'surface-high', n: 'skeleton' }, o || {}));
const HomeLoading = () => Shell({ name: 'Главная — загрузка', tab: 'home', dock: 'idle', body: [
  H({ w: 'fill', gap: 16 }, Skel(724, 300, 40), Vt({ w: 364, gap: 16 }, Skel(364, 142, 32), Skel(364, 142, 32))),
  Vt({ w: 'fill', gap: 12 }, H({ gap: 12, ai: 'c', h: 40 }, Loader(28), Tx('Загружаем подборку…', 'Title/M', 'on-surface-variant')),
    H({ w: 'fill', gap: 16, clip: 1 }, Skel(336, 192, 28), Skel(152, 192, 28), Skel(152, 192, 28), Skel(152, 192, 28), Skel(152, 192, 28)))] });
const HomeNoGenres = () => Shell({ name: 'Главная — нет жанров', tab: 'home', dock: 'idle', body: [
  Empty('flower', 'tertiary', 'tune', 'on-tertiary', 'Подборок пока нет', 'Выберите любимые жанры, и здесь появятся популярные треки.', Btn('Выбрать жанры', 'filled', 'L', 'tune'))] });
const HomeShelfError = () => Shell({ name: 'Главная — ошибка подборки', tab: 'home', dock: 'error', body: [Bento(), Vt({ w: 'fill', gap: 12 }, SecHead('Лоу-фай'), ErrorBox('Не удалось загрузить подборку: сервер не отвечает.', 'Повторить')), Vt({ w: 'fill', gap: 8 }, SecHead('Хаус', 'Показать всё'), H({ gap: 12, ai: 'c', h: 40 }, Loader(28), Tx('Загружаем подборку…', 'Title/M', 'on-surface-variant')))] });

// ─── Search ─────────────────────────────────────────────────────────────────
const searchHead = (sel, count) => H({ w: 'fill', ai: 'c', gap: 12, n: 'search-head' }, Tx('«лоу-фай»', 'Display/M'), Badge(count, 4), Grow(), Group(['Треки', 'Артисты', 'Плейлисты'], sel));
function genreTile(i, w, h) {
  const col = GCOL[i % GCOL.length], s = GSH[(i + 3) % GSH.length], t = TR[i % TR.length];
  return F({ w, h, r: 28, fill: col[0], clip: 1, n: 'tile-' + GENRES[i] },
    Sh(s, h * 1.05, h * 1.05, art(t[5]), { x: w - h * .78, y: h * .02 }),
    Tx(GENRES[i], 'Title/M', col[1], { x: 16, y: 14 }));
}
const SearchIdle = () => Shell({ name: 'Поиск — старт', tab: 'search', dock: 'idle', body: [
  Vt({ w: 'fill', gap: 12 }, Tx('Что послушаем?', 'Display/L'), H({ gap: 8, ai: 'c', n: 'recent' }, Ic('history', 20, 'on-surface-variant'), ['лоу-фай', 'VANTA', 'ночной рейс', 'phonk 2026'].map(t => U('Chip', { state: 'off' }, { txt: { label: t } })))),
  H({ w: 'fill', wrap: 1, gap: 12, gapY: 12, n: 'genres' }, GENRES.slice(0, 18).map((_, i) => genreTile(i, 174, 118)))] });
const SearchTracks = (liked) => Shell({ name: 'Поиск — треки', tab: 'search', query: 'лоу-фай', body: [searchHead(0, '2,4 тыс.'), Rows([0, 1, 2, 3, 4, 5, 6], { cur: 0, hover: 2, liked: liked || [0, 4] })] });
const SearchArtists = () => Shell({ name: 'Поиск — артисты', tab: 'search', query: 'лоу-фай', body: [searchHead(1, '86'), H({ w: 'fill', wrap: 1, gap: 66, gapY: 20, n: 'grid' }, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(i => ArtistC(i, i === 1)))] });
const SearchLists = () => Shell({ name: 'Поиск — плейлисты', tab: 'search', query: 'лоу-фай', body: [searchHead(2, '312'), H({ w: 'fill', wrap: 1, gap: 66, gapY: 20, n: 'grid' }, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(i => ListC(i)))] });
const SearchLoading = () => Shell({ name: 'Поиск — загрузка', tab: 'search', query: 'лоу-фай', dock: 'idle', body: [searchHead(0, '…'), Vt({ w: 'fill', gap: 2 }, [24, 6, 6, 6, 6, 6, 24].slice(0, 7).map((r, i) => Skel('fill', 72, i === 0 ? [24, 24, 6, 6] : i === 6 ? [6, 6, 24, 24] : 6, { fill: 'surface-low' })))] });
const SearchEmpty = () => Shell({ name: 'Поиск — ничего не найдено', tab: 'search', query: 'ывапролд', dock: 'idle', body: [Empty('cookie4', 'surface-high', 'search', 'on-surface-variant', 'Ничего не найдено', 'Попробуйте другой запрос или посмотрите жанры.', H({ gap: 8 }, ['lofi', 'house', 'ambient'].map(t => U('Chip', { state: 'off' }, { txt: { label: t } }))))] });
const SearchError = () => Shell({ name: 'Поиск — ошибка ключа', tab: 'search', query: 'лоу-фай', dock: 'idle', body: [searchHead(0, '—'), ErrorBox('Ключ доступа устарел (401), а обновить его не получилось. Проверьте соединение.', 'Обновить ключ'), Empty('boom', 'error-container', 'key', 'on-error-container', 'Поиск временно недоступен', 'Клиент сам повторит запрос, как только получит свежий ключ.')] });

// ─── Library ────────────────────────────────────────────────────────────────
function Band(o) {
  return F({ w: 'fill', h: o.h || 188, r: 36, fill: o.fill, clip: 1, n: 'band' },
    o.deco,
    Vt({ x: 32, y: 24, gap: 2 }, Tx(o.label, 'Label/M Em', o.on), Tx(o.title, 'Display/L', o.on), Tx(o.meta, 'Body/L', o.on)),
    o.actions && Object.assign(o.actions, { x: o.ax == null ? 32 : o.ax, y: (o.h || 188) - 68 }));
}
const inkPlay = () => H({ gap: 8, ai: 'c', n: 'play-buttons' }, Btn('Слушать', 'ink', 'S', 'play'), U('IconButton', { style: 'ink', size: 'S' }, { ic: { icon: 'shuffle' } }));
const LikesBand = () => F({ w: 'fill', h: 176, r: 36, fill: 'pink', clip: 1, n: 'band' },
  Sh('heart', 300, 276, 'on-pink', { x: 790, y: -40 }), Sh('heart', 110, 100, 'pink-container', { x: 680, y: 52 }),
  Vt({ x: 32, y: 22, gap: 0 }, Tx('Лайки', 'Display/L', 'on-pink'), Tx('128 треков · 7 ч 42 мин · только на этом компьютере', 'Body/L', 'on-pink')),
  Object.assign(inkLike(), { x: 32, y: 120 }));
function inkLike() { return H({ gap: 8, ai: 'c', n: 'play-buttons' }, H({ h: 40, p: [0, 16], gap: 8, ai: 'c', r: 20, fill: 'on-pink' }, Ic('play', 18, 'pink'), Tx('Слушать', 'Label/L Em', 'pink')), H({ w: 40, h: 40, r: 20, ai: 'c', jc: 'c', fill: 'on-pink' }, Ic('shuffle', 18, 'pink'))); }
const Likes = () => Shell({ name: 'Лайки', tab: 'likes', gap: 16, body: [LikesBand(), Rows([0, 4, 6, 2, 8, 1], { cur: 0, liked: [0, 1, 2, 3, 4, 5] })] });
const LikesEmpty = () => Shell({ name: 'Лайки — пусто', tab: 'likes', dock: 'idle', body: [Empty('heart', 'pink', 'note', 'on-pink', 'Здесь будут ваши лайки', 'Нажмите на сердце у трека, чтобы сохранить его на этом компьютере.', Btn('Найти музыку', 'tonal', 'M', 'search'))] });
const dayHead = t => Tx(t, 'Display/XS', 'on-surface', { n: 'day' });
const History = () => Shell({ name: 'Недавнее', tab: 'history', gap: 12, body: [
  H({ w: 'fill', ai: 'c', gap: 12, h: 66 }, Tx('Недавнее', 'Display/L'), Badge('214', 5), Grow(), PlayShuffle()),
  dayHead('Сегодня'), Rows([0, 3, 7], { cur: 0 }), dayHead('Вчера'), Rows([9, 11, 5], {})] });
const HistoryEmpty = () => Shell({ name: 'Недавнее — пусто', tab: 'history', dock: 'idle', body: [Empty('clover8', 'sky', 'history', 'on-sky', 'Вы ещё ничего не слушали', 'Сыгранные треки появятся здесь.')] });

const CreateTile = () => Vt({ w: 168, gap: 10, n: 'create-tile' }, Vt({ w: 168, h: 196, ai: 'c', jc: 'c', gap: 8, r: [84, 84, 24, 24], fill: 'surface-low', stroke: { c: 'primary', w: 2 } }, F({ w: 56, h: 56, r: 28, fill: 'primary', dir: 'h', ai: 'c', jc: 'c' }, Ic('add', 28, 'on-primary'))), Vt({ gap: 0 }, Tx('Новый плейлист', 'Title/M', 'primary-text'), Tx('Пустой, на этом компьютере', 'Body/S', 'on-surface-variant')));
const listsHead = () => H({ w: 'fill', ai: 'c', gap: 12, h: 66, n: 'head' }, Tx('Плейлисты', 'Display/L'), Grow(), Btn('Создать плейлист', 'filled', 'M', 'playlist-add'), Btn('Импорт из SoundCloud', 'tonal', 'M', 'link'));
const listGrid = n => H({ w: 'fill', wrap: 1, gap: 66, gapY: 20, n: 'grid' }, CreateTile(), [...Array(n)].map((_, i) => ListC(i)));
const Lists = () => Shell({ name: 'Плейлисты', tab: 'lists', body: [listsHead(), listGrid(9)] });
const ListsEmpty = () => Shell({ name: 'Плейлисты — пусто', tab: 'lists', dock: 'idle', body: [listsHead(), Empty('arch', 'tertiary', 'library', 'on-tertiary', 'Своих плейлистов пока нет', 'Создайте новый или импортируйте по ссылке с SoundCloud.', null)] });
function ImportCard(state) {
  return Vt({ w: 'fill', p: 24, gap: 12, r: 32, fill: 'lime', clip: 1, n: 'import-card' },
    Tx('Импорт плейлиста', 'Display/S', 'on-lime'),
    Tx('Вставьте ссылку на плейлист или альбом: soundcloud.com/…/sets/… или on.soundcloud.com/…', 'Body/M', 'on-lime', { w: 'fill' }),
    H({ w: 'fill', gap: 8, ai: 'c' },
      H({ w: 'fill', h: 56, p: [0, 20], ai: 'c', gap: 10, r: 28, fill: 'on-lime', n: 'link-field' }, Ic('link', 22, 'lime'), Tx(state === 'empty' ? 'https://soundcloud.com/…/sets/…' : 'https://soundcloud.com/obochina/sets/night-shift', 'Body/L', 'lime', { w: 'fill', maxLines: 1, op: state === 'empty' ? .7 : 1 })),
      state === 'busy' ? H({ h: 56, p: [0, 20], gap: 10, ai: 'c' }, Loader(28, 'on-lime'), Tx('Загружаем треки…', 'Title/S', 'on-lime')) : H({ gap: 8, ai: 'c' }, H({ h: 56, p: [0, 24], ai: 'c', r: 28, fill: 'on-lime' }, Tx('Импортировать', 'Title/S', 'lime')), H({ h: 56, p: [0, 16], ai: 'c' }, Tx('Отмена', 'Title/S', 'on-lime')))),
    state === 'error' && H({ w: 'fill', p: [10, 16], gap: 10, ai: 'c', r: 16, fill: 'error-container' }, Ic('error', 20, 'on-error-container'), Tx('Это не похоже на ссылку на плейлист SoundCloud.', 'Body/M', 'on-error-container', { w: 'fill' })));
}
const ListsImport = (state, name) => Shell({ name, tab: 'lists', body: [listsHead(), ImportCard(state), H({ w: 'fill', gap: 66, clip: 1 }, CreateTile(), [0, 1, 2, 3].map(i => ListC(i)))] });

function PlaylistHead(o) {
  return F({ w: 'fill', h: o.h || 236, r: 36, fill: [o.bg, { g: [['surface', 0, .62], ['surface', 1, .97]], a: 90 }], clip: 1, n: 'playlist-head' },
    Sh(o.shape, 176, o.shape === 'arch' ? 204 : 176, art(o.art), { x: 28, y: o.shape === 'arch' ? 16 : 30, n: 'cover' }),
    o.badge && F({ x: 150, y: 142, w: 60, h: 60, r: 30, fill: 'primary', dir: 'h', ai: 'c', jc: 'c' }, Ic('radio', 32, 'on-primary')),
    Vt({ x: 232, y: 22, w: 800, gap: 4 }, Tx(o.label, 'Label/L Em', 'primary-text'), Tx(o.title, 'Display/M', 'on-surface', { w: 'fill', maxLines: 1 }),
      H({ gap: 6, ai: 'c' }, o.author && Tx(o.author, 'Title/S', 'primary-text'), Tx(o.meta, 'Body/M', 'on-surface-variant')), Gap(1, 12), o.actions || PlayShuffle()));
}
const Playlist = () => Shell({ name: 'Плейлист', tab: 'none', back: 1, gap: 16, body: [PlaylistHead({ bg: art('c04'), shape: 'arch', art: 'c04', label: 'Плейлист', title: 'Ночная смена', author: 'Обочина', meta: '· 24 трека · 1 ч 38 мин' }), Rows([3, 9, 5, 7, 11], { cur: 1, hover: 3 })] });
const Radio = () => Shell({ name: 'Радио', tab: 'none', back: 1, gap: 16, body: [PlaylistHead({ bg: art('c12'), shape: 'softburst', art: 'c12', badge: 1, label: 'Радио', title: 'Похожее на «Кислород»', author: 'VANTA', meta: '· бесконечная очередь' }), Rows([4, 10, 2, 8, 6], { cur: 0 })] });
const LocalList = () => Shell({ name: 'Мой плейлист', tab: 'lists', back: 1, gap: 16, body: [PlaylistHead({ bg: art('c10'), shape: 'arch', art: 'c10', label: 'Мой плейлист', title: 'Берег', meta: '12 треков · 44 мин · на этом компьютере', actions: H({ gap: 8, ai: 'c' }, Btn('Слушать', 'filled', 'M', 'play'), Btn('Перемешать', 'tonal', 'M', 'shuffle'), IB('edit', 'tonal', 'M'), IB('delete', 'tonal', 'M')) }), Rows([6, 2, 8, 0, 1], { hover: 1 })] });
const LocalEmpty = () => Shell({ name: 'Мой плейлист — пусто', tab: 'lists', back: 1, dock: 'idle', gap: 16, body: [PlaylistHead({ bg: 'surface-high', shape: 'arch', art: 'c19', label: 'Мой плейлист', title: 'Новый плейлист', meta: 'Пока пусто', actions: H({ gap: 8 }, IB('edit', 'tonal', 'M'), IB('delete', 'tonal', 'M')) }), Empty('arch', 'tertiary', 'note', 'on-tertiary', 'Здесь пока пусто', 'Добавляйте треки через меню ⋮ у любого трека.', null, { size: 120 })] });
