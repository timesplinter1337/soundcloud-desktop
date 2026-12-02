// Foundations boards: the cover, principles, color, type, shape, motion and MD3E deviations.

const BW = 1600;
const Board = (name, h, ...kids) => F({ n: name, W: BW, H: h, w: BW, h, fill: 'surface', clip: 1 }, ...kids);
const Head = (eyebrow, title) => Vt({ x: 64, y: 56, gap: 8, w: BW - 128 }, Tx(eyebrow, 'Label/L Em', 'primary-text'), Tx(title, 'Display/L', 'on-surface', { w: 'fill' }));

const Cover = () => F({ n: 'Обложка', W: BW, H: 900, w: BW, h: 900, fill: 'primary', clip: 1 },
  Sh('cookie12', 620, 620, art('c01'), { x: 1040, y: -70 }),
  Sh('softburst', 300, 300, 'lime', { x: 880, y: 470 }),
  Sh('arch', 260, 360, art('c02'), { x: 1200, y: 580 }),
  Sh('flower', 180, 180, 'pink', { x: 1420, y: 480 }),
  Sh('clover4', 200, 200, 'on-primary', { x: 690, y: 690 }),
  Object.assign(Wave(600, 150, 3.2, .42, 'on-primary', c('on-primary', .26), { n: 'wave', bar: 6, gap: 5 }), { x: 64, y: 680 }),
  Object.assign(Logo(96, 'on-primary', 'primary'), { x: 64, y: 56 }),
  Tx('SC Desktop', 'Title/L', 'on-primary', { x: 176, y: 94 }),
  Tx('Sculpted\nSound', 'Display/XXL', 'on-primary', { x: 64, y: 190 }),
  Tx('Material 3 Expressive для десктопного клиента SoundCloud.\nЗвук, вылепленный из формы, цвета и волны.', 'Title/L', 'on-primary', { x: 64, y: 480 }));

const principle = (n, title, body, shape, fill, on, icon) => Vt({ w: 352, h: 400, p: 28, gap: 12, r: 40, fill, jc: 'sb', n: 'principle' },
  F({ w: 120, h: 120 }, Sh(shape, 120, 120, on, { x: 0, y: 0 }), Ic(icon, 48, fill, { x: 36, y: 36 })),
  Vt({ w: 'fill', gap: 8 }, Tx(title, 'Display/XS', on, { w: 'fill' }), Tx(body, 'Body/M', on, { w: 'fill' })));
const Principles = () => Board('Принципы', 660, Head('КОНЦЕПЦИЯ', 'Четыре правила дизайна'),
  H({ x: 64, y: 196, gap: 24 },
    principle(1, 'Волна — это подпись', 'Настоящая форма волны заменяет полоску прогресса: в панели, строках списка, на странице трека и в плеере. Такого нет ни у одного клиента на MD3.', 'cookie12', 'primary', 'on-primary', 'note'),
    principle(2, 'Форма значит тип', 'Трек — сквиркл, играющий — cookie, артист — круг, плейлист — арка, радио — солнце. Тип контента читается раньше, чем подпись.', 'arch', 'lime', 'on-lime', 'library'),
    principle(3, 'Цвет — плакат', 'Вместо приглушённых тональных плашек — большие насыщенные плоскости и обрезанные формы. Плеер на весь экран окрашивается под обложку.', 'flower', 'tertiary', 'on-tertiary', 'palette'),
    principle(4, 'Голос заголовка', 'Unbounded Black для коротких громких заголовков, Google Sans для всего остального. Эмфаза M3E, доведённая до характера.', 'softburst', 'pink', 'on-pink', 'lyrics')));

const swatch = (th, name, w) => { const lum = parseInt(th[name].slice(1, 3), 16) * .3 + parseInt(th[name].slice(3, 5), 16) * .59 + parseInt(th[name].slice(5, 7), 16) * .11; const on = th['on-' + name] || (lum > 128 ? '#14100E' : '#F6EBE5'); return Vt({ w: w || 168, h: 92, p: 12, r: 20, fill: th[name], jc: 'sb', n: name, stroke: { c: th['outline-variant'], w: 1 } }, Tx(name, 'Label/M Em', on, { w: 'fill' }), Tx(th[name], 'Label/M', on)); };
const palette = (title, th, names, y) => Vt({ x: 64, y, gap: 10, w: BW - 128, n: 'palette-' + title }, Tx(title, 'Display/XS'), H({ gap: 8, wrap: 1, gapY: 8, w: 'fill' }, names.map(n => swatch(th, n))));
const MAIN = ['primary', 'primary-container', 'primary-text', 'secondary', 'secondary-container', 'tertiary', 'tertiary-container', 'lime', 'pink', 'sky', 'error', 'error-container'];
const SURF = ['surface-lowest', 'surface-dim', 'surface', 'surface-low', 'surface-container', 'surface-high', 'surface-highest', 'surface-bright', 'on-surface', 'on-surface-variant', 'outline', 'outline-variant'];
const Colors = () => Board('Цвет', 1260, Head('ЦВЕТ', 'Сид #FF5500, вибрантная схема'),
  Tx('Primary поднят с тона 80 до насыщенного оранжевого (тон 65), остальное следует ролям M3. Lime, pink и sky — расширенные цвета для плакатных плоскостей. Схемы Ultraviolet и Acid показывают окрашивание под обложку.', 'Body/L', 'on-surface-variant', { x: 64, y: 180, w: 980 }),
  palette('Тёмная: акценты', DARK, MAIN, 260), palette('Тёмная: поверхности', DARK, SURF, 520),
  palette('Светлая', LIGHT, ['primary', 'primary-container', 'tertiary', 'lime', 'pink', 'surface', 'surface-low', 'surface-high'], 780),
  palette('Ultraviolet (из обложки)', VIOLET, ['primary', 'primary-container', 'secondary', 'surface', 'surface-high', 'on-surface'], 930),
  palette('Acid (из обложки)', ACID, ['primary', 'primary-container', 'secondary', 'surface', 'surface-high', 'on-surface'], 1090));

const typeRow = (name, sample) => { const [f, s, sz, lh] = TYPE[name]; return H({ w: 'fill', ai: 'c', gap: 24, n: 'type-row', p: [6, 0] }, Vt({ w: 220, gap: 0 }, Tx(name, 'Title/S', 'primary-text'), Tx(`${f} ${s} ${sz}/${lh}`, 'Body/S', 'on-surface-variant')), Tx(sample, name, 'on-surface', { w: 'fill', maxLines: 1 })); };
const Types = () => Board('Типографика', 1040, Head('ТИПОГРАФИКА', 'Два голоса'),
  Vt({ x: 64, y: 190, w: BW - 128, gap: 2 },
    typeRow('Display/XL', 'Лайки 128'), typeRow('Display/L', 'Что послушаем?'), typeRow('Display/M', 'Тихий прилив'), typeRow('Display/S', 'Ночная смена'), typeRow('Display/XS', 'Похожие треки'), typeRow('Numeric/L', '1,9 млн'), typeRow('Lyric/Active', 'тихий прилив у самой кровати'), typeRow('Headline/S', 'Заголовок экрана'), typeRow('Title/L', 'Мира Соль'), typeRow('Title/M', 'Название трека'), typeRow('Body/L', 'Неофициальный клиент SoundCloud: поиск, артисты, плейлисты, очередь'), typeRow('Body/M', 'Вход в аккаунт не нужен. Лайки и история лежат на этом компьютере.'), typeRow('Label/L Em', 'Слушать'), typeRow('Label/M', '281 тыс. прослушиваний')));

const shapeCell = (k, fill, label) => Vt({ w: 124, gap: 8, ai: 'c', n: 'shape-' + k }, Sh(k, 104, 104, fill), Tx(label || k, 'Label/M', 'on-surface-variant'));
const semantic = (shape, a, title, body) => H({ w: 'fill', h: 132, gap: 20, ai: 'c', p: [0, 20, 0, 14], r: 32, fill: 'surface-low', n: 'semantic' }, Sh(shape, 104, 104, art(a)), Vt({ w: 'fill', gap: 2 }, Tx(title, 'Display/XS', 'on-surface', { w: 'fill' }), Tx(body, 'Body/M', 'on-surface-variant', { w: 'fill' })));
const Shapes = () => { const cols = ['primary', 'lime', 'tertiary', 'pink', 'sky', 'secondary']; const kinds = ['cookie4', 'cookie6', 'cookie7', 'cookie9', 'cookie12', 'clover4', 'clover8', 'sunny', 'vsunny', 'flower', 'softburst', 'burst', 'boom', 'puffy', 'gem', 'pent', 'tri', 'diamond', 'slant', 'fan', 'heart', 'arch', 'semi', 'bun', 'leaf', 'squircle', 'circle']; return Board('Форма', 1160, Head('ФОРМА', 'Форма значит тип контента'),
  H({ x: 64, y: 190, w: 1472, wrap: 1, gap: 16, gapY: 16, n: 'semantics' }, [['squircle', 'c01', 'Трек', 'Сквиркл, угол 30 %. Как в src/shapes.rs'], ['cookie9', 'c02', 'Играющий трек', 'Cookie-9, медленно вращается'], ['circle', 'c15', 'Артист', 'Круг; при наведении и в профиле cookie-12'], ['arch', 'c04', 'Плейлист и альбом', 'Арка: верх полный, низ 14 %'], ['softburst', 'c12', 'Радио', 'Мягкое солнце с бейджем эфира'], ['heart', 'c14', 'Лайки', 'Сердце как плоскость, а не только значок']].map(s => F({ w: 480, h: 132 }, Object.assign(semantic(...s), { x: 0, y: 0, w: 480 })))),
  H({ x: 64, y: 500, w: 1472, wrap: 1, gap: 20, gapY: 24, n: 'shape-library' }, kinds.map((k, i) => shapeCell(k, cols[i % cols.length])))); };

const motionCard = (title, body, spec, shape, fill) => Vt({ w: 464, h: 280, p: 24, gap: 10, r: 32, fill: 'surface-low', n: 'motion-card' }, H({ w: 'fill', jc: 'sb', ai: 'c' }, Tx(title, 'Display/XS'), Sh(shape, 56, 56, fill)), Tx(body, 'Body/M', 'on-surface-variant', { w: 'fill' }), Grow(), H({ h: 28, p: [0, 12], r: 14, ai: 'c', fill: 'tertiary-container' }, Tx(spec, 'Label/M Em', 'on-tertiary-container')));
const Motions = () => Board('Движение', 800, Head('ДВИЖЕНИЕ', 'Пружины вместо кривых'),
  H({ x: 64, y: 190, w: 1472, wrap: 1, gap: 24, gapY: 24 },
    motionCard('Плей / пауза', 'Сквиркл морфится в cookie-12, а значок проворачивается на 90°. Во время игры форма остаётся cookie.', 'spring: stiffness 700, damping 0.6', 'cookie12', 'primary'),
    motionCard('Обложка', 'В текущем треке квадрат морфится в cookie-9 и вращается: 1 оборот за 20 с. На паузе вращение плавно гаснет.', 'shapes::mask(morph, rotation)', 'cookie9', 'lime'),
    motionCard('Волна', 'Сыгранные бары заполняются слева. При наведении — превью на 45 % и время. При перемотке амплитуда пружинит.', 'spring: stiffness 400, damping 0.7', 'squircle', 'tertiary'),
    motionCard('Переход страниц', 'Сдвиг на 32 px и проявление: вглубь — справа, назад — слева. Уже есть в app.slint.', 'emphasized decelerate, 280 мс', 'arch', 'pink'),
    motionCard('Лайк', 'Сердце подпрыгивает, и из него вылетают сердечки и искры цветами схемы. Пилюля заполняется primary.', 'spring + частицы, 700 мс', 'heart', 'primary'),
    motionCard('Цвет из обложки', 'Схема плеера перетекает к новой при смене трека. Цвет берётся из обложки через material-colors.', 'cross-fade токенов, 500 мс', 'flower', 'sky')));

const devRow = (a, b) => H({ w: 'fill', p: [14, 24], gap: 24, ai: 'c', r: 8, fill: 'surface-low', n: 'deviation' }, Tx(a, 'Title/M', 'on-surface', { w: 500 }), Tx(b, 'Body/M', 'on-surface-variant', { w: 'fill' }));
const Devs = () => Board('Отклонения от MD3E', 860, Head('ОТКЛОНЕНИЯ', 'Где мы сознательно отошли от правил'),
  Vt({ x: 64, y: 190, w: 1472, gap: 3 },
    devRow('Unbounded в заголовках', 'В M3 весь текст одной гарнитурой. Здесь она только для коротких громких заголовков и чисел, а роли шкалы сохранены.'),
    devRow('Primary тона 65 на тёмной схеме', 'Стандартно это тон 80, более бледный. Для текста на поверхности есть primary-text тона 80, контраст проходит 4.5:1.'),
    devRow('Расширенные цвета lime, pink, sky', 'M3 допускает custom colors. Все идут парами color / on-color, как обычные роли.'),
    devRow('Активный индикатор рейла залит primary', 'По гайду это secondary-container. Так вкладка считывается быстрее на почти чёрном фоне.'),
    devRow('Волна вместо линейного прогресса', 'В плеере на весь экран остаётся и wavy-индикатор M3E: кольцо вокруг обложки.'),
    devRow('Обложка как плоскость, обрезанная краем', 'Карточки M3 держат контент внутри. Плакатная обрезка используется только в героях и плитках, не в списках.'),
    devRow('Новые экраны', 'Настройки, горячие клавиши, мини-плеер, история по дням и мини-волна в строках — предложения: их ещё нет в коде приложения.')));

const BOARDS = () => [Cover(), Principles(), Colors(), Types(), Shapes(), Motions(), Devs()];
