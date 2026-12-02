// "Своё": everything the user can add themselves: fonts, images, shapes, colors, curves, shelves, lyrics.

Object.assign(ICONS, {
  folder: "M10 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z",
  image: "M21 19V5c0-1.1-.9-2-2-2H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2zM8.5 13.5l2.5 3.01L14.5 12l4.5 6H5l3.5-4.5z",
});

CATS.splice(1, 0, { id: 'assets', t: 'Мои материалы', s: 'Всё, что вы добавили: шрифты, картинки, формы', ic: 'folder', sh: 'softburst', col: ['lime', 'on-lime'], val: '3 шрифта, 6 картинок' });
CAT.assets = CATS[1];

// ─── Pattern ────────────────────────────────────────────────────────────────
const DASH = { c: 'primary', w: 2, dash: 1 };
const PlusDot = (s, icon) => H({ w: s || 44, h: s || 44, r: (s || 44) / 2, ai: 'c', jc: 'c', fill: 'primary', n: 'plus' }, Ic(icon || 'add', (s || 44) * .55, 'on-primary'));
// The "add your own" tile: same structure as Tile, dashed outline instead of a fill.
const AddTile = (w, label, previewH, sub, icon) => Vt({ w, p: 10, gap: 8, r: 20, stroke: DASH, n: 'add-tile' },
  H({ w: 'fill', h: previewH, ai: 'c', jc: 'c' }, PlusDot(40, icon)),
  Tx(label, 'Label/L', 'primary-text', { w: 'fill', maxLines: 1 }), sub && Tx(sub, 'Body/S', 'on-surface-variant', { w: 'fill' }));
const MyTag = () => H({ h: 20, p: [0, 8], r: 10, ai: 'c', fill: 'lime', n: 'my-tag' }, Tx('СВОЁ', 'Label/S', 'on-lime'));
// A tile holding something the user added.
const MyTile = (w, label, preview, sel, sub) => Vt({ w, p: 10, gap: 8, r: 20, fill: sel ? 'secondary-container' : 'surface-container', stroke: sel ? { c: 'primary', w: 2 } : null, n: 'my-tile' }, preview,
  H({ w: 'fill', gap: 6, ai: 'c' }, Tx(label, 'Label/L', sel ? 'on-secondary-container' : 'on-surface', { w: 'fill', maxLines: 1 }), MyTag()), sub && Tx(sub, 'Body/S', 'on-surface-variant', { w: 'fill' }));
const Thumb = (a, kind) => Sh(kind || 'squircle', 48, 48, art(a));
const Field = (label, value, o) => Vt(Object.assign({ w: 'fill', h: 60, p: [10, 16], jc: 'c', r: [16, 16, 4, 4], fill: 'surface-highest', n: 'field' }, o || {}), Tx(label, 'Label/M', 'primary-text'), Tx(value, 'Body/L', 'on-surface', { w: 'fill', maxLines: 1 }));
// On a dialog's surface the button group would melt into the background, so dialogs use chips.
const Pick = (items, sel) => H({ gap: 8, wrap: 1, gapY: 8, w: 'fill', n: 'chips' }, items.map((t, i) => U('Chip', { state: (Array.isArray(sel) ? sel.includes(i) : sel === i) ? 'on' : 'off' }, { txt: { label: t } })));
const RowD = (title, sub, right) => Object.assign(Row(title, sub, right), { r: 16, fill: 'surface-container' });
const myShape = (n, d, w, h, fill, o) => P(radial(lobes(n, d), w, h, n * 10), w, h, Object.assign({ fill }, o || {}));

// ─── Hub banner ─────────────────────────────────────────────────────────────
const inkBtn = (label, icon) => H({ h: 44, p: [0, 18, 0, 14], gap: 8, ai: 'c', r: 22, fill: 'on-lime', n: 'ink-button' }, Ic(icon, 20, 'lime'), Tx(label, 'Label/L Em', 'lime'));
const CustomBanner = () => F({ grow: 1, h: 120, r: 36, fill: 'lime', clip: 1, n: 'custom-banner' },
  Vt({ x: 28, y: 28, gap: 2 }, Tx('Своё', 'Display/S', 'on-lime'), Tx('Шрифты, картинки, формы', 'Body/L', 'on-lime')),
  Sh('softburst', 88, 88, art('c17'), { x: 340, y: 16 }),
  F({ x: 428, y: 16, w: 88, h: 88, n: 'font-badge' }, myShape(8, .24, 88, 88, 'on-lime', { x: 0, y: 0 }), H({ x: 0, y: 0, w: 88, h: 88, ai: 'c', jc: 'c' }, Tx('Aa', 'Display/S', 'lime'))));

// ─── My assets ──────────────────────────────────────────────────────────────
const fontRow = (name, meta, cyr, role) => H({ w: 'fill', p: [12, 12, 12, 20], gap: 16, ai: 'c', fill: 'surface-low', n: 'font-row' },
  H({ w: 92, h: 56, r: 14, ai: 'c', jc: 'c', fill: 'surface-high' }, Tx('Аа', 'Sample/' + name[1], 'on-surface')),
  Tx(name[0], 'Title/M', 'on-surface', { w: 'fill' }),
  !cyr && H({ gap: 4, ai: 'c' }, Ic('error', 16, 'error'), Tx('Без кириллицы', 'Label/M', 'error')),
  Dd(role), IB('delete', 'std', 'S'));
const assetTile = (name, preview) => Tile(200, name, preview, false);
const useBar = () => H({ w: 'fill', h: 14, gap: 2 }, F({ w: 180, h: 14, r: [7, 2, 2, 7], fill: 'lime' }), F({ w: 90, h: 14, r: 2, fill: 'primary' }), F({ w: 'fill', h: 14, r: [2, 7, 7, 2], fill: 'surface-highest' }));
const AssetsScr = () => SetScreen('assets', 0, [F({ x: 620, y: 14, w: 120, h: 120 }, myShape(8, .24, 120, 120, 'on-lime', { x: 0, y: 0 }), H({ x: 0, y: 0, w: 120, h: 120, ai: 'c', jc: 'c' }, Tx('Aa', 'Display/M', 'lime'))), Sh('arch', 100, 120, art('c14'), { x: 752, y: 14 })],
  Sec(null, Blk('Занято 86 МБ', null, useBar(), H({ gap: 8 }, Btn('Открыть папку', 'tonal', 'S'), Btn('Экспорт', 'outlined', 'S'), Btn('Импорт', 'outlined', 'S')))),
  Sec('Шрифты', fontRow(['Nocturne Black', 'Dela Gothic One'], 'Nocturne-Black.otf · 1 начертание · 412 КБ', 1, 'Заголовки'), fontRow(['Mono Tape', 'Onest'], 'MonoTape.ttf · 4 начертания · 1,2 МБ', 1, 'Числа'), fontRow(['Gridnik', 'Rubik'], 'Gridnik.ttf · 2 начертания · 96 КБ', 0, 'Не используется'), H({ w: 'fill', p: [12, 20], gap: 12, ai: 'c', r: 6, stroke: DASH, n: 'add-row' }, PlusDot(36), Tx('Добавить шрифт', 'Title/M', 'primary-text', { w: 'fill' }))),
  Sec('Картинки', Vt({ w: 'fill', p: 20, fill: 'surface-low' }, Tiles(assetTile('Туман', F({ w: 'fill', h: 96, r: 12, fill: art('c06') })), assetTile('Плёнка', F({ w: 'fill', h: 96, r: 12, fill: art('c09') })), assetTile('Порт', F({ w: 'fill', h: 96, r: 12, fill: art('c10') })), AddTile(200, 'Добавить картинку', 96, null, 'image')))),
  Sec('Формы', Vt({ w: 'fill', p: 20, fill: 'surface-low' }, Tiles(assetTile('Шестерня', H({ w: 'fill', h: 96, ai: 'c', jc: 'c' }, myShape(7, .24, 84, 84, 'primary'))), assetTile('Цветок 5', H({ w: 'fill', h: 96, ai: 'c', jc: 'c' }, myShape(5, .4, 84, 84, 'tertiary'))), assetTile('Логотип', H({ w: 'fill', h: 96, ai: 'c', jc: 'c' }, Sh('gem', 84, 84, 'pink'))), AddTile(200, 'Новая форма', 96)))),
  Sec('Другое', Row('Частицы лайка', null, Ic('chevron-right', 22, 'on-surface-variant')), Row('Пресеты эквалайзера', null, Ic('chevron-right', 22, 'on-surface-variant')), Row('Кривые движения', null, Ic('chevron-right', 22, 'on-surface-variant')), Row('Тексты песен', null, Ic('chevron-right', 22, 'on-surface-variant'))));
const AssetsEmpty = () => { const s = SetScreen('assets', 990, [Sh('softburst', 170, 170, 'on-lime', { x: 700, y: -12 }), Ic('folder', 64, 'lime', { x: 753, y: 41 })], Empty('softburst', 'surface-high', 'folder', 'on-surface-variant', 'Пока ничего своего', 'Добавьте шрифт, картинку или соберите форму. Всё появится здесь.', H({ gap: 8 }, Btn('Добавить шрифт', 'filled', 'M', 'title'), Btn('Собрать форму', 'tonal', 'M', 'category')), { size: 120, grow: 0 })); s.n = 'Мои материалы — пусто'; return s; };

// ─── Font upload ────────────────────────────────────────────────────────────
const FontDrop = () => { const s = TypeScr(); s.n = 'Свой шрифт — перетаскивание'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), Vt({ x: 240, y: 150, w: 800, h: 500, r: 48, ai: 'c', jc: 'c', gap: 16, fill: 'surface-container', stroke: DASH, n: 'drop-zone' },
  F({ w: 136, h: 136 }, Sh('cookie12', 136, 136, 'primary', { x: 0, y: 0 }), Tx('Aa', 'Display/M', 'on-primary', { x: 34, y: 44 })),
  Tx('Отпустите файл', 'Display/M'), Tx('Nocturne-Black.otf', 'Title/L', 'primary-text'), Tx('Подойдут TTF и OTF', 'Body/L', 'on-surface-variant'))); };
const roleGroup = sel => Vt({ w: 'fill', gap: 6 }, Tx('Где использовать (можно несколько)', 'Label/M', 'on-surface-variant'), Pick(['Заголовки', 'Интерфейс', 'Текст песни', 'Числа'], sel));
const FontCheck = () => { const s = TypeScr(); s.n = 'Свой шрифт — проверка'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 600) / 2, y: 90, w: 600, p: 24, gap: 14, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  H({ w: 'fill', ai: 'c', jc: 'sb' }, Tx('Новый шрифт', 'Display/S'), IB('close', 'std', 'S')),
  Vt({ w: 'fill', p: [16, 20], gap: 2, r: 24, fill: 'surface-container', n: 'specimen' }, Tx('Тихий прилив', 'Sample/Dela Gothic One', 'on-surface'), Tx('Съешь ещё этих мягких булок 0123456789', 'Body/L', 'on-surface-variant', { w: 'fill' })),
  H({ w: 'fill', gap: 8, wrap: 1, gapY: 8 }, [['check', 'Кириллица'], ['check', 'Латиница'], ['check', 'Цифры'], ['title', '1 начертание'], ['download', '412 КБ']].map(q => H({ h: 32, p: [0, 12, 0, 8], gap: 6, ai: 'c', r: 12, fill: 'surface-highest' }, Ic(q[0], 16, 'primary-text'), Tx(q[1], 'Label/M', 'on-surface')))),
  Field('Название', 'Nocturne Black'), roleGroup(0),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Добавить и применить', 'filled', 'M')))); };
const FontNoCyr = () => { const s = TypeScr(); s.n = 'Свой шрифт — нет кириллицы'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 600) / 2, y: 80, w: 600, p: 24, gap: 14, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  Tx('Новый шрифт', 'Display/S'),
  Vt({ w: 'fill', p: [16, 20], gap: 2, r: 24, fill: 'surface-container', n: 'specimen' }, Tx('Quiet Tide', 'Sample/Rubik', 'on-surface'), Tx('Тихий прилив', 'Sample/Google Sans', 'on-surface-variant')),
  ErrorBox('В Gridnik нет кириллицы: русские буквы будут показаны запасным шрифтом, как во второй строке.'),
  RowD('Запасной шрифт для кириллицы', null, Dd('Google Sans')),
  roleGroup(0),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Всё равно добавить', 'tonal', 'M')))); };
const FontBad = () => { const s = TypeScr(); s.n = 'Свой шрифт — файл не подошёл'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), DialogCard({ center: 1, y: 210, title: 'Файл не подошёл', hero: F({ w: 96, h: 96 }, Sh('boom', 96, 96, 'error', { x: 0, y: 0 }), Ic('title', 36, 'on-error', { x: 30, y: 30 })), content: Tx('«archive.zip» не похож на шрифт. Распакуйте архив и добавьте файл .ttf или .otf.', 'Body/M', 'on-surface-variant', { w: 'fill', align: 'c' }), actions: [Btn('Закрыть', 'text', 'M'), Btn('Выбрать другой', 'filled', 'M')] })); };

// ─── Color editor ───────────────────────────────────────────────────────────
const tokenRow = (name, hint, tok, hex, warn) => H({ w: 'fill', h: 60, p: [0, 8, 0, 14], gap: 12, ai: 'c', fill: warn ? 'error-container' : 'surface-low', n: 'token-row' }, F({ w: 36, h: 36, r: 12, fill: tok, stroke: { c: 'outline-variant', w: 1 } }), Vt({ w: 'fill', gap: 0 }, Tx(name, 'Title/S', warn ? 'on-error-container' : 'on-surface', { w: 'fill' }), Tx(warn || hint, 'Body/S', warn ? 'on-error-container' : 'on-surface-variant', { w: 'fill' })), Tx(hex, 'Label/L Em', warn ? 'on-error-container' : 'on-surface'), IB('eyedropper', 'std', 'S'));
const ColorEditor = () => { const s = SetScreen('color', 1500, colorDeco(),
  H({ w: 'fill', ai: 'c', gap: 8 }, Vt({ w: 'fill', gap: 0 }, Tx('Редактор цветов', 'Display/S', 'on-surface', { w: 'fill' }), Tx('Можно заменить любую роль. Остальные цвета останутся из схемы.', 'Body/M', 'on-surface-variant', { w: 'fill' })), Btn('Сбросить', 'outlined', 'S', 'refresh'), Btn('Сохранить как образ', 'filled', 'S', 'sparkle')),
  H({ w: 'fill', gap: 16 },
    Vt({ w: 'fill', gap: 20 },
      Sec('Акценты', tokenRow('Основной', 'Кнопки, волна, рейл', 'primary', '#FF6A2A'), tokenRow('На основном', 'Текст поверх основного', 'on-primary', '#1F0800'), tokenRow('Контейнер основного', 'Текущий трек', 'primary-container', '#7C2B00'), tokenRow('Третичный', 'Счётчики и выделения', 'tertiary', '#C4B5FF')),
      Sec('Поверхности', tokenRow('Фон окна', 'За панелями', 'surface-lowest', '#0B0807'), tokenRow('Панель', 'Основная область', 'surface', '#14100E'), tokenRow('Строка', 'Списки и блоки', 'surface-low', '#1A1512'), tokenRow('Высокая', 'Панель плеера, поиск', 'surface-high', '#2B2421')),
      Sec('Текст', tokenRow('Основной текст', 'Заголовки и названия', 'on-surface', '#F6EBE5'), tokenRow('Второстепенный', 'Подписи', 'on-surface-variant', '#5A4A42', 'Контраст 2,1:1, текст будет плохо читаться')),
      Sec('Плакаты', tokenRow('Лайм', 'Плитка радио', 'lime', '#D4F54A'), tokenRow('Розовый', 'Лайки', 'pink', '#FF8FC7'), tokenRow('Голубой', 'Волна и контент', 'sky', '#7FD8F5'))),
    Vt({ w: 300, gap: 10, n: 'preview-column' }, Tx('Предпросмотр', 'Display/XS'), MiniApp(LOOKS.ember, 300, 196), Vt({ w: 'fill', p: 16, gap: 10, r: 24, fill: 'surface-low' }, Tx('Цвет с картинки', 'Title/S'), Tx('Выберите файл, и приложение предложит цвета из него.', 'Body/S', 'on-surface-variant', { w: 'fill' }), Btn('Выбрать файл', 'tonal', 'S', 'image')), Vt({ w: 'fill', p: 16, gap: 10, r: 24, fill: 'surface-low' }, Tx('Поделиться', 'Title/S'), Tx('Палитра сохраняется в обычный файл .json.', 'Body/S', 'on-surface-variant', { w: 'fill' }), H({ gap: 8 }, Btn('Экспорт', 'outlined', 'S', 'upload'), Btn('Импорт', 'outlined', 'S', 'download')))))); s.n = 'Свои цвета — редактор'; return s; };

// ─── Shape constructor ──────────────────────────────────────────────────────
const lblSlider = (label, val, frac, w) => Vt({ w: 'fill', gap: 2, n: 'labeled-slider' }, H({ w: 'fill', jc: 'sb' }, Tx(label, 'Label/L', 'on-surface'), Tx(val, 'Label/L Em', 'primary-text')), Slid(w, frac));
const ShapeMaker = () => { const s = ShapeScr(); s.n = 'Своя форма — конструктор'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 800) / 2, y: 90, w: 800, p: 24, gap: 16, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  H({ w: 'fill', ai: 'c', jc: 'sb' }, Tx('Конструктор формы', 'Display/S'), IB('close', 'std', 'S')),
  H({ w: 'fill', gap: 20 },
    H({ w: 300, h: 300, r: 28, ai: 'c', jc: 'c', fill: 'surface-container', n: 'preview' }, myShape(7, .24, 248, 248, art('c02'))),
    Vt({ w: 'fill', gap: 12 },
      Pick(['Волны', 'Лучи', 'Лепестки', 'Многоугольник'], 0),
      lblSlider('Количество', '7', .3, 402), lblSlider('Глубина', '24 %', .24, 402), lblSlider('Скругление', '60 %', .6, 402), lblSlider('Поворот', '0°', 0, 402),
      Field('Название', 'Шестерня'))),
  H({ w: 'fill', ai: 'c', gap: 8 }, Btn('Загрузить SVG', 'outlined', 'M', 'upload'), Grow(), Btn('Отмена', 'text', 'M'), Btn('Сохранить форму', 'filled', 'M')))); };

// ─── Player background ──────────────────────────────────────────────────────
const BgDialog = () => { const s = FullScr(); s.n = 'Свой фон плеера — настройка'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 800) / 2, y: 70, w: 800, p: 24, gap: 16, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  Tx('Своя картинка на фоне', 'Display/S'),
  H({ w: 'fill', gap: 20 },
    F({ w: 440, h: 276, r: 24, clip: 1, fill: art('c06'), n: 'crop' },
      F({ x: 0, y: 0, w: 440, h: 276, fill: c('surface', .35), n: 'dim' }),
      F({ x: 24, y: 28, w: 392, h: 220, r: 12, stroke: { c: '#FFFFFF', w: 2 }, n: 'crop-frame' }),
      Sh('cookie12', 92, 92, art('c01'), { x: 44, y: 92 }), Tx('Тихий прилив', 'Title/L', '#FFFFFF', { x: 150, y: 110 }), Tx('Текст песни читается поверх', 'Body/M', '#FFFFFF', { x: 150, y: 142 })),
    Vt({ w: 'fill', gap: 12 }, lblSlider('Размытие', '8 px', .1, 262), lblSlider('Затемнение', '35 %', .35, 262), lblSlider('Оттенок акцента', '10 %', .1, 262), RowD('Только для этого трека', null, Sw(0)))),
  H({ w: 'fill', ai: 'c', gap: 8 }, Btn('Другая картинка', 'outlined', 'M', 'image'), Grow(), Btn('Отмена', 'text', 'M'), Btn('Применить', 'filled', 'M')))); };
const NPCustomBg = () => NowPlaying({ name: 'Плеер — своя картинка на фоне', art: 'c01', bg: 'c06', title: 'Тихий прилив', artist: 'Мира Соль', source: 'LRCLIB', lyrics: lyricsSynced(3) });

// ─── Motion curve ───────────────────────────────────────────────────────────
const CurveEditor = () => { const s = MotionScr(); s.n = 'Своя кривая движения'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 800) / 2, y: 90, w: 800, p: 24, gap: 16, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  Tx('Своя пружина', 'Display/S'),
  H({ w: 'fill', gap: 20 },
    F({ w: 420, h: 280, r: 24, fill: 'surface-container', clip: 1, n: 'graph' },
      F({ x: 0, y: 100, w: 420, h: 1, fill: 'outline-variant' }), [84, 168, 252, 336].map(x => F({ x, y: 0, w: 1, h: 280, fill: c('outline-variant', .5) })),
      Object.assign(P(springCurve(420, 280, 2.6, 13), 420, 280, { stroke: { c: 'primary', w: 5 } }), { x: 0, y: 0 }),
      F({ x: 74, y: 46, w: 20, h: 20, r: 10, fill: 'primary', stroke: { c: 'on-surface', w: 3 }, n: 'drag-point' }), F({ x: 176, y: 130, w: 20, h: 20, r: 10, fill: 'primary', stroke: { c: 'on-surface', w: 3 }, n: 'drag-point' })),
    Vt({ w: 'fill', gap: 12 }, lblSlider('Жёсткость', '700', .7, 282), lblSlider('Затухание', '0,45', .45, 282), lblSlider('Длительность', '420 мс', .4, 282),
      H({ w: 'fill', p: 12, gap: 12, ai: 'c', r: 20, fill: 'surface-container' }, F({ w: 56, h: 56 }, Sh('cookie12', 56, 56, 'primary', { x: 0, y: 0 }), Ic('play', 28, 'on-primary', { x: 14, y: 14 })), Vt({ w: 'fill', gap: 0 }, Tx('Попробовать', 'Title/S', 'on-surface', { w: 'fill' }), Tx('Нажмите, чтобы увидеть движение', 'Body/S', 'on-surface-variant', { w: 'fill' }))),
      Field('Название', 'Мягкий отскок'))),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Сохранить', 'filled', 'M')))); };

// ─── Custom shelf ───────────────────────────────────────────────────────────
const ShelfDialog = () => { const s = ContentScr(); s.n = 'Своя полка на главной'; s.H = H0; s.h = H0; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 760) / 2, y: 80, w: 760, p: 24, gap: 14, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  Tx('Новая полка', 'Display/S'), Field('Название', 'Кассеты и море'),
  Vt({ w: 'fill', gap: 6 }, Tx('Откуда брать треки', 'Label/M', 'on-surface-variant'), Pick(['Поиск', 'Тег', 'Плейлист', 'Артист', 'Мои лайки'], 1)),
  H({ w: 'fill', gap: 8 }, Field('Тег', '#tape', { w: 'fill' }), H({ gap: 8, ai: 'c' }, Dd('Сначала популярные'), Dd('12 карточек'))),
  Vt({ w: 'fill', gap: 8 }, Tx('Что получится', 'Label/M', 'on-surface-variant'), H({ w: 'fill', gap: 12, clip: 1 }, [5, 11, 6, 13, 18, 8].map(i => Sh('squircle', 108, 108, art('c' + String(i).padStart(2, '0')))))),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Добавить полку', 'filled', 'M')))); };

// ─── Own lyrics and playlist cover ──────────────────────────────────────────
const LyricsDialog = () => { const s = NPMissing(); s.n = 'Свой текст песни'; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 640) / 2, y: 80, w: 640, p: 24, gap: 14, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  H({ w: 'fill', ai: 'c', jc: 'sb' }, Tx('Свой текст песни', 'Display/S'), H({ gap: 8 }, U('Chip', { state: 'on' }, { txt: { label: 'Вставить' } }), U('Chip', { state: 'off' }, { txt: { label: 'Файл .lrc' } }))),
  Vt({ w: 'fill', h: 300, p: 16, gap: 4, r: 20, fill: 'surface-highest', clip: 1, n: 'text-area' }, ['[00:12.40] Я оставила окно открытым', '[00:16.10] и море вошло в комнату,', '[00:20.75] лёгкое, как плёночный шум,', '[00:25.30] тихий прилив у самой кровати.', '[00:31.00] Кто-то зовёт меня с берега,', '[00:35.60] но я не слышу слов —', '[00:39.90] только волна и волна.'].map(l => Tx(l, 'Body/L', 'on-surface', { w: 'fill' }))),
  H({ w: 'fill', gap: 8, ai: 'c' }, Ic('check', 18, 'primary-text'), Tx('Найдены таймкоды: текст будет идти за песней', 'Body/M', 'primary-text', { w: 'fill' })),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Сохранить для этого трека', 'filled', 'M')))); };
const CoverDialog = () => { const s = LocalList(); s.n = 'Своя обложка плейлиста'; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 760) / 2, y: 100, w: 760, p: 24, gap: 16, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
  Tx('Обложка плейлиста', 'Display/S'),
  H({ w: 'fill', gap: 20 },
    Sh('arch', 216, 256, art('c10'), { n: 'preview' }),
    Vt({ w: 'fill', gap: 12 },
      H({ w: 'fill', h: 92, gap: 12, ai: 'c', p: [0, 16], r: 20, stroke: DASH, n: 'add-row' }, PlusDot(44, 'image'), Vt({ w: 'fill', gap: 0 }, Tx('Загрузить картинку', 'Title/M', 'primary-text', { w: 'fill' }), Tx('Или перетащите файл сюда', 'Body/S', 'on-surface-variant', { w: 'fill' }))),
      Tx('Из треков плейлиста', 'Label/M', 'on-surface-variant'),
      H({ w: 'fill', gap: 8 }, ['c06', 'c13', 'c17', 'c01', 'c02'].map(a => Sh('squircle', 84, 84, art(a)))),
      RowD('Форма обложки', null, Dd('Арка')))),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Сохранить', 'filled', 'M')))); };

const CUSTOM_FLOW = () => ['Своё: шрифты, цвета, формы', [AssetsScr(), AssetsEmpty(), FontDrop(), FontCheck(), FontNoCyr(), FontBad(), ColorEditor(), ShapeMaker(), BgDialog(), NPCustomBg(), CurveEditor(), ShelfDialog(), LyricsDialog(), CoverDialog()]];
