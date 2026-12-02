// First run: a welcome, four short steps (each with its own colour poster) and a finale.

const OB_STEPS = 4;
// Step N of 4: a waveform-style progress made of the M3E wavy line.
const obProgress = step => H({ gap: 14, ai: 'c', n: 'progress' }, WavyLine(420, step / OB_STEPS, 'primary', 'surface-highest', { h: 18, weight: 5, amp: 3.5, wl: 30 }), Tx(`${step} / ${OB_STEPS}`, 'Label/L Em', 'on-surface-variant'));

function ObStep(step, name, col, title, deco, content, next) {
  return F({ n: name, W: W0, H: H0, w: W0, h: H0, fill: 'surface', clip: 1 },
    F({ x: 16, y: 16, w: 432, h: 768, r: 40, fill: col[0], clip: 1, n: 'poster' },
      deco,
      Tx(`0${step}`, 'Display/XL', col[1], { x: 32, y: 28, op: .3 }),
      Tx(title, 'Display/M', col[1], { x: 32, y: 136, w: 368 })),
    H({ x: 504, y: 48, w: 736, ai: 'c', n: 'top-bar' }, obProgress(step), Grow(), Btn('Пропустить', 'text', 'M')),
    Vt({ x: 504, y: 128, w: 736, n: 'content' }, content),
    H({ x: 504, y: 704, w: 736, ai: 'c', jc: 'sb', n: 'bottom-bar' }, step > 1 ? Btn('Назад', 'text', 'L', 'back') : Gap(1, 1), Btn(next || 'Дальше', 'filled', 'L')),
    U('Caption', {}, {}, { x: W0 - 132, y: 8 }));
}

// ─── Welcome ────────────────────────────────────────────────────────────────
const Welcome = () => F({ n: 'Первый запуск — привет', W: W0, H: H0, w: W0, h: H0, fill: 'surface', clip: 1 },
  // A constellation of the app's shapes, every one a different kind of content.
  Sh('cookie12', 360, 360, art('c01'), { x: 700, y: 60 }),
  Sh('arch', 220, 268, art('c04'), { x: 1010, y: 300 }),
  Sh('softburst', 200, 200, 'lime', { x: 620, y: 430 }),
  Sh('circle', 150, 150, art('c15'), { x: 860, y: 520 }),
  Sh('flower', 150, 150, 'pink', { x: 1080, y: 70 }),
  Sh('clover4', 120, 120, 'tertiary', { x: 600, y: 120 }),
  Sh('squircle', 110, 110, art('c13'), { x: 1150, y: 600 }),
  Object.assign(Wave(380, 64, 3.2, .42, 'primary', 'outline-variant', { n: 'wave', bar: 4, gap: 3 }), { x: 64, y: 600 }),
  Vt({ x: 64, y: 96, w: 520, gap: 24, n: 'intro' },
    Logo(72),
    Tx('Привет', 'Display/XXL', 'on-surface'),
    Tx('Слушайте SoundCloud без аккаунта. Настроим всё под вас за минуту.', 'Title/L', 'on-surface-variant', { w: 'fill' }),
    H({ gap: 8, ai: 'c' }, Btn('Начать', 'filled', 'L'), Btn('Пропустить', 'text', 'L'))),
  H({ x: 64, y: 704, gap: 10, ai: 'c', n: 'key-status' }, Loader(22), Tx('Получаем ключ доступа…', 'Label/L', 'on-surface-variant')),
  U('Caption', {}, {}, { x: W0 - 132, y: 8 }));

// ─── 1. Genres ──────────────────────────────────────────────────────────────
const genreDeco = () => [Sh('cookie12', 300, 300, art('c01'), { x: 160, y: 470 }), Sh('arch', 170, 210, art('c04'), { x: -30, y: 540 }), Sh('softburst', 130, 130, 'lime', { x: 40, y: 420 })];
const OnbGenres = (sel) => ObStep(1, sel.length ? 'Первый запуск — жанры' : 'Первый запуск — жанры не выбраны', ['primary', 'on-primary'], 'Что вы\nлюбите\nслушать?', genreDeco(),
  [H({ w: 736, wrap: 1, gap: 12, gapY: 12, n: 'genre-wall' }, GENRES.map((_, i) => genreCell(i, 112, sel.includes(i)))),
   Gap(1, 20), Tx(sel.length ? `Выбрано: ${sel.length}` : 'Можно выбрать сколько угодно', 'Title/M', sel.length ? 'primary-text' : 'on-surface-variant')],
  sel.length ? 'Дальше' : 'Дальше без жанров');

// ─── 2. Artists ─────────────────────────────────────────────────────────────
// Picks from the chosen genres; stored locally and used to fill the home screen.
const obArtist = (i, on) => Vt({ w: 128, gap: 8, ai: 'c', n: 'artist' },
  F({ w: 128, h: 128 }, on ? Sh('cookie12', 128, 128, art(ARTISTS[i][2]), { x: 0, y: 0 }) : Sh('circle', 128, 128, art(ARTISTS[i][2]), { x: 0, y: 0 }),
    on && H({ x: 92, y: 0, w: 36, h: 36, r: 18, ai: 'c', jc: 'c', fill: 'primary', n: 'check' }, Ic('check', 22, 'on-primary'))),
  Tx(ARTISTS[i][0], 'Title/S', on ? 'primary-text' : 'on-surface', { w: 'fill', align: 'c', maxLines: 1 }));
const artistDeco = () => [Sh('circle', 220, 220, art('c15'), { x: 20, y: 500 }), Sh('cookie12', 200, 200, art('c06'), { x: 190, y: 410 }), Sh('circle', 150, 150, art('c13'), { x: 240, y: 600 })];
const OnbArtists = () => ObStep(2, 'Первый запуск — артисты', ['pink', 'on-pink'], 'Кого\nслушаете\nчаще?', artistDeco(),
  Vt({ w: 736, gap: 24, n: 'artists' },
    H({ w: 'fill', h: 56, p: [0, 22], gap: 12, ai: 'c', r: 28, fill: 'surface-high', n: 'search' }, Ic('search', 24, 'on-surface-variant'), Tx('Найти артиста', 'Body/L', 'on-surface-variant')),
    Tx('Популярные в ваших жанрах', 'Title/M', 'on-surface-variant'),
    H({ w: 'fill', wrap: 1, gap: 24, gapY: 20, n: 'artist-grid' }, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(i => obArtist(i, [0, 2, 4, 6].includes(i))))));

// ─── 3. Look ────────────────────────────────────────────────────────────────
const lookDeco = () => [Sh('circle', 210, 210, '#FF6A2A', { x: 24, y: 470 }), Sh('circle', 210, 210, '#C4B5FF', { x: 150, y: 400 }), Sh('circle', 210, 210, '#D4F54A', { x: 200, y: 540 }), Sh('flower', 120, 120, 'pink', { x: 300, y: 330 })];
const OnbLook = () => ObStep(3, 'Первый запуск — образ', ['tertiary', 'on-tertiary'], 'Какой\nвыберете\nобраз?', lookDeco(),
  H({ w: 736, wrap: 1, gap: 16, gapY: 16, n: 'looks' }, lookCard(LOOKS.ember, 'Ember', 1, 360), lookCard(LOOKS.violet, 'Ultraviolet', 0, 360), lookCard(LOOKS.acid, 'Acid', 0, 360), lookCard(LOOKS.paper, 'Paper', 0, 360)));

// ─── 4. Import ──────────────────────────────────────────────────────────────
const importDeco = () => [Sh('arch', 190, 236, art('c11'), { x: 40, y: 470 }), Sh('arch', 190, 236, art('c06'), { x: 130, y: 440 }), Sh('arch', 190, 236, art('c04'), { x: 220, y: 410 }), H({ x: 300, y: 330, w: 88, h: 88, r: 44, ai: 'c', jc: 'c', fill: 'on-lime' }, Ic('link', 40, 'lime'))];
const importedRow = (a, title, meta, state) => H({ w: 'fill', h: 76, p: [0, 20, 0, 12], gap: 14, ai: 'c', r: 24, fill: 'surface-low', n: 'imported' }, Sh('arch', 48, 56, art(a)), Vt({ w: 'fill', gap: 0 }, Tx(title, 'Title/M', 'on-surface', { w: 'fill' }), Tx(meta, 'Body/M', 'on-surface-variant')), state === 'busy' ? Loader(28) : H({ w: 32, h: 32, r: 16, ai: 'c', jc: 'c', fill: 'primary' }, Ic('check', 20, 'on-primary')));
const OnbImport = () => ObStep(4, 'Первый запуск — импорт', ['lime', 'on-lime'], 'Перенести\nплейлисты?', importDeco(),
  Vt({ w: 736, gap: 16, n: 'import' },
    H({ w: 'fill', h: 64, p: [0, 8, 0, 22], gap: 12, ai: 'c', r: 32, fill: 'surface-high', n: 'link-field' }, Ic('link', 24, 'on-surface-variant'), Tx('Ссылка на плейлист или альбом SoundCloud', 'Body/L', 'on-surface-variant', { w: 'fill' }), Btn('Добавить', 'filled', 'M')),
    importedRow('c04', 'Ночная смена', '24 трека', 'done'),
    importedRow('c11', 'Лоу-фай на утро', 'Загружаем треки…', 'busy'),
    H({ w: 'fill', h: 76, p: [0, 20, 0, 12], gap: 14, ai: 'c', r: 24, stroke: DASH, n: 'from-file' }, PlusDot(44, 'download'), Tx('Библиотека из файла', 'Title/M', 'primary-text', { w: 'fill' }), Tx('.json', 'Label/L', 'on-surface-variant'))),
  'Готово');

// ─── Finale ─────────────────────────────────────────────────────────────────
const doneChip = (icon, text) => H({ h: 48, p: [0, 18, 0, 14], gap: 10, ai: 'c', r: 24, fill: 'on-primary', n: 'summary' }, Ic(icon, 22, 'primary'), Tx(text, 'Label/L Em', 'primary'));
function OnbDone(fail) {
  return F({ n: fail ? 'Первый запуск — готово, ключ не получен' : 'Первый запуск — готово', W: W0, H: H0, w: W0, h: H0, fill: 'primary', clip: 1 },
    // The covers of the chosen genres, in the shapes they will take in the app.
    Sh('cookie12', 340, 340, art('c01'), { x: 760, y: -40 }),
    Sh('arch', 230, 280, art('c06'), { x: 1080, y: 230 }),
    Sh('circle', 200, 200, art('c15'), { x: 760, y: 340 }),
    Sh('softburst', 220, 220, art('c12'), { x: 940, y: 560 }),
    Sh('squircle', 160, 160, art('c13'), { x: 1150, y: 560 }),
    Sh('flower', 150, 150, 'lime', { x: 640, y: 600 }),
    Vt({ x: 64, y: 120, w: 620, gap: 28, n: 'summary-column' },
      Tx('Готово!', 'Display/XXL', 'on-primary'),
      H({ w: 'fill', wrap: 1, gap: 8, gapY: 8 }, doneChip('tune', '6 жанров'), doneChip('sparkle', 'Ember'), doneChip('person', '4 артиста'), doneChip('library', '1 плейлист')),
      U('Button', { kind: 'ink', size: 'L' }, { txt: { label: 'Начать слушать' }, ic: { icon: 'play' } })),
    fail
      ? H({ x: 64, y: 688, h: 56, p: [0, 8, 0, 18], gap: 12, ai: 'c', r: 28, fill: 'error-container', n: 'key-status' }, Ic('key', 22, 'on-error-container'), Tx('Ключ доступа не получен, поиск может не работать', 'Label/L', 'on-error-container'), Btn('Повторить', 'danger', 'S', 'refresh'))
      : H({ x: 64, y: 700, gap: 10, ai: 'c', n: 'key-status' }, H({ w: 24, h: 24, r: 12, ai: 'c', jc: 'c', fill: 'on-primary' }, Ic('check', 16, 'primary')), Tx('Ключ доступа готов', 'Label/L', 'on-primary')),
    U('Caption', {}, {}, { x: W0 - 132, y: 8 }));
}

const FIRST_RUN_FLOW = () => ['Первый запуск', [Splash(), Welcome(), OnbGenres([]), OnbGenres([0, 3, 5, 11, 12, 17]), OnbArtists(), OnbLook(), OnbImport(), OnbDone(), OnbDone(true)]];
