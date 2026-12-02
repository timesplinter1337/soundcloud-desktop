// "Сценарии": automation rules that read as a sentence. ЕСЛИ → И → ТО → ПОТОМ.

Object.assign(ICONS, {
  bolt: "M11 21h-1l1-7H7.5c-.58 0-.57-.32-.38-.66.19-.34.05-.08.07-.12C8.48 10.94 10.42 7.54 13 3h1l-1 7h3.5c.49 0 .56.33.47.51l-.07.15C12.96 17.55 11 21 11 21z",
  mic: "M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3zm5.91-3c-.49 0-.9.36-.98.85C16.52 14.2 14.47 16 12 16s-4.52-1.8-4.93-4.15c-.08-.49-.49-.85-.98-.85-.61 0-1.09.54-1 1.14.49 3 2.89 5.35 5.91 5.78V20c0 .55.45 1 1 1s1-.45 1-1v-2.08c3.02-.43 5.42-2.78 5.91-5.78.1-.6-.39-1.14-1-1.14z",
  lock: "M18 8h-1V6c0-2.76-2.24-5-5-5S7 3.24 7 6v2H6c-1.1 0-2 .9-2 2v10c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V10c0-1.1-.9-2-2-2zm-6 9c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2zm3.1-9H8.9V6c0-1.71 1.39-3.1 3.1-3.1 1.71 0 3.1 1.39 3.1 3.1v2z",
  wifi: "M1 9l2 2c4.97-4.97 13.03-4.97 18 0l2-2C16.93 2.93 7.08 2.93 1 9zm8 8l3 3 3-3c-1.65-1.66-4.34-1.66-6 0zm-4-4l2 2c2.76-2.76 7.24-2.76 10 0l2-2C15.14 9.14 8.87 9.14 5 13z",
  battery: "M15.67 4H14V2h-4v2H8.33C7.6 4 7 4.6 7 5.33v15.33C7 21.4 7.6 22 8.33 22h7.33c.74 0 1.34-.6 1.34-1.33V5.33C17 4.6 16.4 4 15.67 4z",
  bell: "M12 22c1.1 0 2-.9 2-2h-4c0 1.1.9 2 2 2zm6-6v-5c0-3.07-1.63-5.64-4.5-6.32V4c0-.83-.67-1.5-1.5-1.5s-1.5.67-1.5 1.5v.68C7.64 5.36 6 7.92 6 11v5l-2 2v1h16v-1l-2-2z",
  apps: "M4 8h4V4H4v4zm6 12h4v-4h-4v4zm-6 0h4v-4H4v4zm0-6h4v-4H4v4zm6 0h4v-4h-4v4zm6-10v4h4V4h-4zm-6 4h4V4h-4v4zm6 6h4v-4h-4v4zm0 6h4v-4h-4v4z",
  moon: "M12 3a9 9 0 1 0 9 9c0-.46-.04-.92-.1-1.36a5.39 5.39 0 0 1-4.4 2.26 5.4 5.4 0 0 1-3.14-9.8c-.44-.06-.9-.1-1.36-.1z",
  game: "M21 6H3c-1.1 0-2 .9-2 2v8c0 1.1.9 2 2 2h18c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2zm-10 7H8v3H6v-3H3v-2h3V8h2v3h3v2zm4.5 2c-.83 0-1.5-.67-1.5-1.5s.67-1.5 1.5-1.5 1.5.67 1.5 1.5-.67 1.5-1.5 1.5zm4-3c-.83 0-1.5-.67-1.5-1.5S18.67 9 19.5 9s1.5.67 1.5 1.5-.67 1.5-1.5 1.5z",
  code: "M9.4 16.6L4.8 12l4.6-4.6L8 6l-6 6 6 6 1.4-1.4zm5.2 0l4.6-4.6-4.6-4.6L16 6l6 6-6 6-1.4-1.4z",
  undo: "M12.5 8c-2.65 0-5.05.99-6.9 2.6L2 7v9h9l-3.62-3.62c1.39-1.16 3.16-1.88 5.12-1.88 3.54 0 6.55 2.31 7.6 5.5l2.37-.78C21.08 11.03 17.15 8 12.5 8z",
  bluetooth: "M17.71 7.71L12 2h-1v7.59L6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 11 14.41V22h1l5.71-5.71-4.3-4.29 4.3-4.29zM13 5.83l1.88 1.88L13 9.59V5.83zm1.88 10.46L13 18.17v-3.76l1.88 1.88z",
});

CATS.splice(2, 0, { id: 'auto', t: 'Сценарии', s: 'Плеер сам реагирует на то, что происходит на компьютере', ic: 'bolt', sh: 'burst', col: ['sky', 'on-sky'], val: '5 сценариев' });
CAT.auto = CATS[2];

// ─── Components ─────────────────────────────────────────────────────────────
const RK = { when: ['sky', 'on-sky', 'ЕСЛИ'], and: ['tertiary', 'on-tertiary', 'И'], then: ['lime', 'on-lime', 'ТО'], after: ['pink', 'on-pink', 'ПОТОМ'] };
def('RuleChip', { kind: Object.keys(RK) }, v => H({ h: 32, p: [0, 12, 0, 8], gap: 6, ai: 'c', r: 10, fill: RK[v.kind][0] }, Ic('bolt', 18, RK[v.kind][1], { n: 'icon' }), Tx('Правило', 'Label/L', RK[v.kind][1], { n: 'label' })), 'Часть сценария: цвет показывает роль (если, и, то, потом).');

// ─── Sentence ───────────────────────────────────────────────────────────────
const Chip2 = (kind, icon, text) => U('RuleChip', { kind }, { txt: { label: text }, ic: { icon } });
const Sentence = rules => H({ w: 'fill', wrap: 1, gap: 6, gapY: 6, ai: 'c', n: 'sentence' }, rules.map((r, i) => {
  const again = i > 0 && rules[i - 1][0] === r[0];
  return [Tx(again ? 'и' : RK[r[0]][2], 'Label/M Em', 'on-surface-variant'), Chip2(r[0], r[1], r[2])];
}));
const ScenCard = (title, rules, on, active) => H({ w: 'fill', p: [14, 16, 14, 20], gap: 16, ai: 'c', fill: 'surface-low', n: 'scenario' },
  Vt({ w: 'fill', gap: 8 }, H({ gap: 8, ai: 'c' }, Tx(title, 'Title/M'), active && F({ w: 10, h: 10, r: 5, fill: 'lime', n: 'active-dot' })), Sentence(rules)), Sw(on));

// ─── Data ───────────────────────────────────────────────────────────────────
const CALL = [['when', 'mic', 'Занят микрофон'], ['then', 'volume', 'Громкость 15 %'], ['after', 'undo', 'Вернуть как было']];
const SCEN = [
  ['Созвон', CALL, 'Сработал сегодня в 14:20 · 6 раз за неделю', 1],
  ['Вечер за кодом', [['when', 'code', 'Открыт VS Code'], ['and', 'clock', 'С 18:00 до 23:00'], ['then', 'library', 'Плейлист «Лоу-фай»'], ['then', 'volume', 'Громкость 40 %'], ['after', 'undo', 'Вернуть как было']], 'Сработал вчера в 19:02', 1],
  ['Игра', [['when', 'game', 'Игра на весь экран'], ['then', 'pip', 'Мини-плеер'], ['then', 'equalizer', 'Пресет «Басы»'], ['after', 'undo', 'Вернуть как было']], 'Сработал 2 дня назад', 1],
  ['Выдернул наушники', [['when', 'headphones', 'Отключены наушники'], ['then', 'pause', 'Пауза']], 'Сработал 3 дня назад', 1],
  ['Перед сном', [['when', 'clock', 'В 23:30'], ['and', 'tag', 'Сегодня будний день'], ['then', 'moon', 'Затихнуть за 30 минут'], ['then', 'stop', 'Стоп']], 'Ещё не срабатывал', 0],
];
const WHEN = [
  ['Приложения', 'apps', [['apps', 'Приложение запущено', 'Выберите любую программу'], ['close', 'Приложение закрыто', 'Вернуть всё после работы'], ['window', 'Окно в фокусе', 'Пока вы работаете именно в нём'], ['game', 'Игра на весь экран', 'Любая программа во весь экран'], ['code', 'Открыта рабочая программа', 'Свой список: редактор, Figma, таблицы'], ['pip', 'Любое окно развёрнуто', 'Фильм, презентация, игра']]],
  ['Звук и устройства', 'headphones', [['mic', 'Занят микрофон', 'Созвон, голосовой чат, запись'], ['mic', 'Микрофон освободился', 'Разговор закончился'], ['volume', 'Другая программа играет звук', 'Видео, игра, браузер'], ['headphones', 'Подключены наушники', 'Любые или конкретные'], ['headphones', 'Отключены наушники', 'Музыка не заиграет из колонок'], ['bluetooth', 'Подключено Bluetooth-устройство', 'Колонка или наушники'], ['volume', 'Сменилось устройство вывода', 'В Windows выбрали другой выход'], ['volume', 'Громкость Windows выше', 'Порог в процентах']]],
  ['Время', 'clock', [['clock', 'В указанное время', 'Например, в 23:30'], ['clock', 'В промежутке', 'С 18:00 до 23:00'], ['tag', 'В дни недели', 'Будни, выходные или свои'], ['clock', 'Через время после запуска', 'Например, через 2 часа'], ['moon', 'Ночью', 'В заданные вами часы'], ['clock', 'Таймер', 'Обратный отсчёт от момента включения']]],
  ['Компьютер', 'window', [['lock', 'Компьютер заблокирован', 'Win + L или автоблокировка'], ['lock', 'Компьютер разблокирован', 'Вы вернулись'], ['moon', 'Выход из сна', 'После крышки ноутбука'], ['clock', 'Нет действий', 'Мышь и клавиатура не двигаются N минут'], ['bell', 'Включён режим «Не беспокоить»', 'Настройка Windows'], ['battery', 'Работа от батареи', 'Ноутбук отключён от сети'], ['battery', 'Заряд ниже', 'Порог в процентах'], ['battery', 'Подключена зарядка', 'Ноутбук снова от сети']]],
  ['Сеть', 'wifi', [['wifi', 'Подключён к Wi-Fi', 'Дом, офис или своё имя сети'], ['offline', 'Интернет пропал', 'Что делать без связи'], ['wifi', 'Интернет вернулся', 'Продолжить с того же места'], ['download', 'Лимитное подключение', 'Мобильный интернет']]],
  ['Музыка', 'note', [['note', 'Начался трек', 'С условием или без'], ['note', 'Трек закончился', 'После любого трека'], ['tag', 'Играет жанр или тег', 'Например, #phonk'], ['person', 'Играет артист', 'Конкретный артист'], ['queue', 'Очередь закончилась', 'Что играть дальше'], ['clock', 'Музыка играет дольше', 'Например, больше двух часов'], ['heart', 'Трек получил лайк', 'Сразу после нажатия на сердце'], ['pause', 'Пауза дольше', 'Например, больше 30 минут']]],
  ['Клавиши', 'keyboard', [['keyboard', 'Нажато сочетание', 'Запустить сценарий вручную'], ['bolt', 'Кнопка в панели плеера', 'Сценарий в один клик'], ['arrow-up', 'Запуск приложения', 'Каждый раз при старте плеера']]],
];
const THEN = [
  ['Плеер', 'play', [['pause', 'Пауза', 'Остановить без потери места'], ['play', 'Продолжить', 'С того же места'], ['stop', 'Стоп', 'Полностью остановить'], ['next', 'Следующий трек', 'Сразу переключить'], ['shuffle', 'Перемешивание', 'Включить или выключить'], ['repeat', 'Повтор', 'Выключить, очередь или трек'], ['refresh', 'Перемотать к началу', 'Или на заданное время']]],
  ['Что играть', 'library', [['library', 'Плейлист', 'Свой или с SoundCloud'], ['heart', 'Мои лайки', 'В случайном порядке'], ['radio', 'Радио по жанру', 'Любой жанр или тег'], ['person', 'Артист', 'Популярные треки'], ['search', 'Результаты поиска', 'Любой запрос'], ['history', 'Последнее из истории', 'То, что играло до этого'], ['queue', 'Добавить в очередь', 'Не прерывая текущий трек']]],
  ['Громкость', 'volume', [['volume', 'Установить громкость', 'Точное значение'], ['volume', 'Убавить на', 'Относительно текущей'], ['volume', 'Прибавить на', 'Относительно текущей'], ['moon', 'Плавно затихнуть', 'За заданное время'], ['volume', 'Плавно нарастить', 'Мягкий будильник'], ['stop', 'Выключить звук', 'Без паузы']]],
  ['Звук', 'equalizer', [['equalizer', 'Пресет эквалайзера', 'Любой, включая свои'], ['headphones', 'Устройство вывода', 'Колонки, наушники, Bluetooth'], ['graphic-eq', 'Нормализация', 'Включить или выключить'], ['speed', 'Скорость', 'От 0,5× до 2×'], ['refresh', 'Кроссфейд', 'Задать длину']]],
  ['Оформление', 'palette', [['sparkle', 'Применить образ', 'Например, тёмный на ночь'], ['contrast', 'Сменить тему', 'Тёмная, светлая, AMOLED'], ['speed', 'Упростить анимации', 'На слабом заряде или в игре'], ['pip', 'Открыть мини-плеер', 'Поверх всех окон'], ['expand', 'Плеер на весь экран', 'С текстом песни'], ['minimize', 'Свернуть в трей', 'Убрать с глаз']]],
  ['Уведомления', 'bell', [['bell', 'Уведомление Windows', 'Свой текст'], ['info', 'Снэкбар в приложении', 'Короткое сообщение'], ['volume', 'Звуковой сигнал', 'Короткий звук поверх музыки']]],
  ['Логика', 'bolt', [['clock', 'Подождать', 'Пауза между действиями'], ['bolt', 'Запустить другой сценарий', 'Собрать цепочку'], ['close', 'Остановить другой сценарий', 'Когда он больше не нужен'], ['history', 'Не записывать в историю', 'Для приватного прослушивания'], ['open', 'Открыть программу', 'Вместе с музыкой']]],
];

// ─── Hub banner and shared chrome ───────────────────────────────────────────
const ScenarioBanner = () => F({ grow: 1, h: 120, r: 36, fill: 'sky', clip: 1, n: 'scenario-banner' },
  Vt({ x: 28, y: 28, gap: 2 }, Tx('Сценарии', 'Display/S', 'on-sky'), Tx('Если одно, то другое', 'Body/L', 'on-sky')),
  H({ x: 340, y: 20, w: 176, h: 80, ai: 'c', jc: 'sb', n: 'example' }, H({ w: 76, h: 80, r: 24, ai: 'c', jc: 'c', fill: 'on-sky' }, Ic('mic', 36, 'sky')), Ic('chevron-right', 20, 'on-sky'), H({ w: 76, h: 80, r: 24, ai: 'c', jc: 'c', fill: 'on-sky' }, Ic('volume', 36, 'sky'))));

// A settings page without the poster band: the constructor needs the height.
function ScenPage(name, Ht, ...blocks) {
  return Shell({ name, tab: 'settings', H: Ht, noPad: 1, placeholder: 'Поиск по настройкам', body: [
    H({ w: 'fill', grow: 1, gap: 24, p: [8, 32, 32, 20], n: 'settings-layout' }, SetNav('auto'), Vt({ w: 'fill', gap: 16, n: 'detail' }, blocks))] });
}
const PageHead = (title, ...actions) => H({ w: 'fill', gap: 12, ai: 'c', n: 'page-head' }, IB('back', 'tonal', 'M'), Tx(title, 'Display/S', 'on-surface', { w: 'fill', maxLines: 1 }), actions);

// ─── List ───────────────────────────────────────────────────────────────────
const scenDeco = () => [H({ x: 500, y: 26, gap: 6, ai: 'c', n: 'deco' }, H({ w: 96, h: 96, r: 28, ai: 'c', jc: 'c', fill: 'on-sky' }, Ic('mic', 44, 'sky')), Ic('chevron-right', 32, 'on-sky'), H({ w: 96, h: 96, r: 48, ai: 'c', jc: 'c', fill: 'on-sky' }, Ic('volume', 44, 'sky')), Ic('chevron-right', 32, 'on-sky'), H({ w: 96, h: 96, r: 28, ai: 'c', jc: 'c', fill: 'on-sky' }, Ic('undo', 44, 'sky')))];
const tmplTile = (title, text, shape, icon, col, w) => Vt({ w: w || 276, h: 176, p: 16, gap: 8, r: 28, fill: col[0], clip: 1, jc: 'sb', n: 'template' },
  H({ w: 'fill', jc: 'sb' }, F({ w: 56, h: 56 }, Sh(shape, 56, 56, col[1], { x: 0, y: 0 }), Ic(icon, 26, col[0], { x: 15, y: 15 })), H({ w: 36, h: 36, r: 18, ai: 'c', jc: 'c', fill: col[1], n: 'add' }, Ic('add', 20, col[0]))),
  Vt({ w: 'fill', gap: 0 }, Tx(title, 'Title/L', col[1], { w: 'fill' }), Tx(text, 'Body/S', col[1], { w: 'fill', maxLines: 1 })));
const ScenList = () => SetScreen('auto', 0, scenDeco(),
  H({ w: 'fill', gap: 8, ai: 'c' }, Btn('Новый сценарий', 'filled', 'M', 'add'), Btn('Шаблоны', 'tonal', 'M'), Btn('Журнал', 'tonal', 'M')),
  Sec(null, SCEN.map((s, i) => ScenCard(s[0], s[1], s[3], i === 1))),
  Sec('Общие', Row('Приостановить все сценарии', null, Sw(0)), Row('Если сценарии спорят', null, Dd('Побеждает верхний')), Row('Предупреждать о спорах', null, Sw(1)), Row('Хранить журнал', null, Dd('7 дней'))));
const ScenEmpty = () => { const s = SetScreen('auto', 990, scenDeco(),
  Vt({ w: 'fill', ai: 'c', gap: 16, p: [16, 0] }, Tx('Пока ни одного сценария', 'Display/S'), Btn('Создать', 'filled', 'L', 'add')),
  Sec('Или начните с готового', Vt({ w: 'fill', p: 20, fill: 'surface-low' }, Tiles(tmplTile('Созвон', 'Микрофон занят → тише', 'softburst', 'mic', ['sky', 'on-sky'], 270), tmplTile('Наушники', 'Отключены → пауза', 'cookie9', 'headphones', ['lime', 'on-lime'], 270), tmplTile('Игра', 'Весь экран → мини-плеер', 'clover4', 'game', ['pink', 'on-pink'], 270))))); s.n = 'Сценарии — пусто'; return s; };

// ─── Templates ──────────────────────────────────────────────────────────────
const T = (t, x, sh, ic, col) => tmplTile(t, x, sh, ic, col);
const C1 = ['sky', 'on-sky'], C2 = ['lime', 'on-lime'], C3 = ['pink', 'on-pink'], C4 = ['tertiary', 'on-tertiary'], C5 = ['secondary', 'on-secondary'], C6 = ['primary', 'on-primary'];
const tmplSec = (title, ...t) => Vt({ w: 'fill', gap: 10, n: 'template-group' }, Tx(title, 'Display/XS'), H({ w: 'fill', wrap: 1, gap: 12, gapY: 12 }, t));
const ScenTemplates = () => ScenPage('Сценарии — шаблоны', 1640, PageHead('Шаблоны'),
  tmplSec('Звонки', T('Созвон', 'Микрофон занят → тише', 'softburst', 'mic', C1), T('Важный звонок', 'Микрофон занят → пауза', 'gem', 'pause', C4), T('Другой звук', 'Играет видео → тише', 'cookie6', 'volume', C5)),
  tmplSec('Игры', T('Игра', 'Весь экран → мини-плеер', 'clover4', 'game', C3), T('Без отвлечений', 'Игра → без уведомлений', 'pent', 'bell', C6), T('Катка закончилась', 'Игра закрыта → как было', 'vsunny', 'undo', C2)),
  tmplSec('Работа', T('Фокус', 'Открыт редактор → лоу-фай', 'squircle', 'code', C2), T('Презентация', 'Окно на весь экран → пауза', 'bun', 'pip', C1), T('Пора размяться', '2 часа музыки → напомнить', 'flower', 'clock', C3)),
  tmplSec('Сон и утро', T('Перед сном', '23:30 → затихнуть', 'cookie12', 'moon', C4), T('Мягкий будильник', '7:30 → нарастить звук', 'softburst', 'clock', C6), T('Ночной образ', '22:00 → тёмный образ', 'arch', 'sparkle', C5)),
  tmplSec('Устройства', T('Выдернул наушники', 'Отключены → пауза', 'cookie9', 'headphones', C2), T('Колонка дома', 'Bluetooth → пресет', 'gem', 'bluetooth', C4), T('Экономия заряда', 'Меньше 20 % → проще анимации', 'bun', 'battery', C3)),
  tmplSec('Сеть', T('Нет интернета', 'Связь пропала → пауза', 'boom', 'offline', C5), T('Мобильный интернет', 'Лимит → без предзагрузки', 'semi', 'download', C1), T('Вернулся', 'Разблокировка → продолжить', 'clover8', 'lock', C6)));

// ─── Constructor ────────────────────────────────────────────────────────────
// One line per rule: icon, what it is, its value on the right. Editing opens on click.
const RB = (kind, ic, title, value, sel) => H({ w: 'fill', h: 52, p: [0, 14, 0, 8], gap: 12, ai: 'c', r: 14, fill: 'surface-container', stroke: sel ? { c: 'primary', w: 2 } : null, n: 'rule-block' },
  H({ w: 36, h: 36, r: 12, ai: 'c', jc: 'c', fill: RK[kind][0] }, Ic(ic, 20, RK[kind][1])), Tx(title, 'Title/S', 'on-surface', { w: 'fill' }),
  typeof value === 'string' ? Tx(value, 'Label/L', 'on-surface-variant') : value);
const AddLink = label => H({ h: 32, p: [0, 8, 0, 4], gap: 4, ai: 'c', n: 'add-link' }, Ic('add', 18, 'primary-text'), Tx(label, 'Label/L', 'primary-text'));
const Stage = (kind, blocks, ...links) => H({ w: 'fill', p: [12, 14], gap: 14, fill: 'surface-low', n: 'stage-' + kind },
  Vt({ w: 76, p: [10, 0, 0, 0] }, H({ w: 'fill', h: 32, r: 16, ai: 'c', jc: 'c', fill: RK[kind][0] }, Tx(RK[kind][2], 'Label/L Em', RK[kind][1]))),
  Vt({ w: 'fill', gap: 6 }, blocks, links.length ? H({ gap: 8 }, links.map(AddLink)) : null));
const valSlider = (frac, val) => H({ gap: 10, ai: 'c' }, Slid(220, frac), Tx(val, 'Label/L Em', 'on-surface', { w: 44, align: 'r' }));
const Reads = (text, active) => Vt({ w: 'fill', p: [16, 20], gap: 6, r: 24, fill: 'surface-high', n: 'reads-as' }, Tx(text, 'Title/L', 'on-surface', { w: 'fill' }), active && H({ gap: 8, ai: 'c' }, F({ w: 10, h: 10, r: 5, fill: 'lime' }), Tx('Сейчас работает', 'Label/M', 'on-surface-variant')));
const afterPick = () => Pick(['Вернуть как было', 'Ничего', 'Своё действие'], 0);
const editActions = () => [IB('more', 'std', 'M'), Btn('Проверить', 'tonal', 'M', 'play'), Btn('Сохранить', 'filled', 'M')];
const runOptions = () => Sec('Запуск', Row('Срабатывать', null, Dd('Каждый раз')), Row('Не чаще', null, Dd('Без ограничений')), Row('Показывать снэкбар', null, Sw(1)));
const EditCall = () => ScenPage('Сценарий — простой', 990, PageHead('Созвон', editActions()),
  Reads('Если занят микрофон, сделать громкость 15 %, а потом вернуть как было.'),
  Sec(null, Stage('when', RB('when', 'mic', 'Занят микрофон', 'Любая программа'), 'Событие', 'Условие'), Stage('then', RB('then', 'volume', 'Громкость', valSlider(.15, '15 %')), 'Действие'), Stage('after', afterPick())), runOptions());
const EditBig = () => ScenPage('Сценарий — сложный', 1450, PageHead('Вечер за кодом', editActions()),
  Reads('Если в фокусе VS Code или запущена Figma, с 18 до 23 по будням, кроме созвонов: лоу-фай на 40 %, пресет «Голос» и образ Deep Sea. Потом вернуть как было.', 1),
  Sec(null, Stage('when', [RB('when', 'code', 'Окно в фокусе', 'VS Code'), RB('when', 'apps', 'Приложение запущено', 'Figma')], 'Событие'),
    Stage('and', [RB('and', 'clock', 'В промежутке', '18:00 – 23:00'), RB('and', 'tag', 'Дни недели', 'Пн – Пт'), RB('and', 'close', 'Кроме', 'Занят микрофон')], 'Условие'),
    Stage('then', [RB('then', 'library', 'Плейлист', 'Лоу-фай на вечер'), RB('then', 'volume', 'Громкость', valSlider(.4, '40 %')), RB('then', 'equalizer', 'Эквалайзер', 'Голос'), RB('then', 'sparkle', 'Образ', 'Deep Sea')], 'Действие'),
    Stage('after', afterPick())), runOptions());

// ─── Pickers ────────────────────────────────────────────────────────────────
const pickItem = (it, kind, on) => H({ w: 266, h: 56, p: [0, 12, 0, 8], gap: 12, ai: 'c', r: 18, fill: on ? 'secondary-container' : 'surface-container', stroke: on ? { c: 'primary', w: 2 } : null, n: 'pick-item' }, H({ w: 40, h: 40, r: 12, ai: 'c', jc: 'c', fill: RK[kind][0] }, Ic(it[0], 22, RK[kind][1])), Tx(it[1], 'Title/S', on ? 'on-secondary-container' : 'on-surface', { w: 'fill', maxLines: 2 }));
function Picker(name, kind, title, catalog, sel, chosen) {
  const s = EditCall(); s.n = name; s.h = H0; s.H = H0;
  return add(s, Scrim(W0, H0), Vt({ x: (W0 - 860) / 2, y: 160, w: 860, p: 24, gap: 14, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' },
    H({ w: 'fill', ai: 'c', gap: 12 }, Tx(title, 'Display/S', 'on-surface', { w: 'fill' }), IB('close', 'std', 'S')),
    H({ w: 'fill', h: 48, p: [0, 16], gap: 10, ai: 'c', r: 24, fill: 'surface-highest', n: 'search' }, Ic('search', 22, 'on-surface-variant'), Tx('Поиск', 'Body/L', 'on-surface-variant')),
    H({ w: 'fill', gap: 12 },
      Vt({ w: 216, gap: 2, n: 'categories' }, catalog.map((q, i) => H({ w: 'fill', h: 44, p: [0, 12], gap: 10, ai: 'c', r: 22, fill: i === sel ? 'primary' : null }, Ic(q[1], 20, i === sel ? 'on-primary' : 'on-surface-variant'), Tx(q[0], i === sel ? 'Label/L Em' : 'Label/L', i === sel ? 'on-primary' : 'on-surface', { w: 'fill' })))),
      H({ w: 'fill', wrap: 1, gap: 8, gapY: 8, n: 'items' }, catalog[sel][2].map((it, i) => pickItem(it, kind, i === chosen))))));
}
const AppPick = () => { const s = EditBig(); s.n = 'Сценарий — выбор программы'; s.h = H0; s.H = H0; const apps = [['VS Code', 1], ['Figma', 1], ['Discord', 0], ['Google Chrome', 0], ['Photoshop', 0], ['Steam', 0]]; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 480) / 2, y: 110, w: 480, p: 24, gap: 12, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' }, Tx('Какие программы?', 'Display/S'),
  H({ w: 'fill', h: 48, p: [0, 16], gap: 10, ai: 'c', r: 24, fill: 'surface-highest' }, Ic('search', 22, 'on-surface-variant'), Tx('Поиск', 'Body/L', 'on-surface-variant')),
  Vt({ w: 'fill', gap: 2 }, apps.map(a => H({ w: 'fill', h: 52, p: [0, 14, 0, 10], gap: 12, ai: 'c', r: 14, fill: a[1] ? 'secondary-container' : 'surface-container' }, H({ w: 32, h: 32, r: 10, ai: 'c', jc: 'c', fill: 'surface-highest' }, Tx(a[0][0], 'Title/S')), Tx(a[0], 'Title/S', 'on-surface', { w: 'fill' }), a[1] ? Ic('check', 22, 'primary-text') : null))),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Готово', 'filled', 'M')))); };
const TimePick = () => { const s = EditBig(); s.n = 'Сценарий — выбор времени'; s.h = H0; s.H = H0; return add(s, Scrim(W0, H0), Vt({ x: (W0 - 520) / 2, y: 150, w: 520, p: 24, gap: 16, r: 40, fill: 'surface-high', shadow: SH, n: 'dialog' }, Tx('Когда?', 'Display/S'),
  H({ w: 'fill', gap: 12, ai: 'c', jc: 'c' }, H({ w: 190, h: 96, r: 28, ai: 'c', jc: 'c', fill: 'tertiary-container' }, Tx('18:00', 'Display/M', 'on-tertiary-container')), Tx('до', 'Title/L', 'on-surface-variant'), H({ w: 190, h: 96, r: 28, ai: 'c', jc: 'c', fill: 'surface-highest' }, Tx('23:00', 'Display/M', 'on-surface'))),
  H({ w: 'fill', jc: 'sb' }, ['Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб', 'Вс'].map((d, i) => H({ w: 56, h: 56, r: 28, ai: 'c', jc: 'c', fill: i < 5 ? 'primary' : 'surface-highest' }, Tx(d, 'Label/L Em', i < 5 ? 'on-primary' : 'on-surface-variant')))),
  H({ w: 'fill', jc: 'e', gap: 8 }, Btn('Отмена', 'text', 'M'), Btn('Готово', 'filled', 'M')))); };

// ─── States ─────────────────────────────────────────────────────────────────
const stepRow = (state, text) => H({ w: 'fill', gap: 10, ai: 'c', n: 'test-step' }, state === 'done' ? H({ w: 24, h: 24, r: 12, ai: 'c', jc: 'c', fill: 'primary' }, Ic('check', 16, 'on-primary')) : state === 'run' ? Loader(24) : F({ w: 24, h: 24, r: 12, stroke: { c: 'outline', w: 2 } }), Tx(text, 'Body/L', state === 'wait' ? 'on-surface-variant' : 'on-surface', { w: 'fill' }));
const EditTest = () => ScenPage('Сценарий — проверка', 990, PageHead('Созвон', Btn('Остановить', 'outlined', 'M', 'stop')),
  Vt({ w: 'fill', p: [16, 20], gap: 10, r: 24, fill: 'surface-high', n: 'test-run' }, stepRow('done', 'Условие выполнено'), stepRow('run', 'Громкость 62 → 15 %'), stepRow('wait', 'Вернуть как было')),
  Sec(null, Stage('when', RB('when', 'mic', 'Занят микрофон', 'Любая программа', 1), 'Событие', 'Условие'), Stage('then', RB('then', 'volume', 'Громкость', valSlider(.15, '15 %'), 1), 'Действие'), Stage('after', afterPick())));
const Conflict = () => ScenPage('Сценарии — конфликт', 990, PageHead('Два сценария спорят'),
  H({ w: 'fill', p: [14, 20], gap: 12, ai: 'c', r: 20, fill: 'error-container', n: 'conflict' }, Ic('error', 22, 'on-error-container'), Tx('Громкость станет 15 %: «Созвон» выше в списке', 'Title/M', 'on-error-container', { w: 'fill' })),
  Sec(null, ScenCard('Созвон', CALL, 1), ScenCard('Игра', [['when', 'game', 'Игра на весь экран'], ['then', 'volume', 'Громкость 70 %'], ['then', 'pip', 'Мини-плеер']], 1)),
  H({ w: 'fill', gap: 8 }, Btn('Оставить так', 'filled', 'M'), Btn('Поменять местами', 'tonal', 'M')));
const logRow = (time, name, what, st) => H({ w: 'fill', p: [10, 12, 10, 20], gap: 14, ai: 'c', fill: 'surface-low', n: 'log-row' }, Tx(time, 'Numeric/M', 'on-surface', { w: 72 }), Vt({ w: 'fill', gap: 0 }, Tx(name, 'Title/S', 'on-surface', { w: 'fill' }), Tx(what, 'Body/S', st === 'skip' ? 'error' : 'on-surface-variant', { w: 'fill' })), st === 'undo' && Btn('Отменить', 'tonal', 'S'));
const ScenLog = () => ScenPage('Сценарии — журнал', 990, PageHead('Журнал', IB('more', 'std', 'M')),
  Sec('Сегодня', logRow('19:02', 'Вечер за кодом', 'Лоу-фай, 40 %, пресет «Голос»', 'undo'), logRow('14:52', 'Созвон', 'Громкость вернулась на 62 %'), logRow('14:20', 'Созвон', 'Громкость 15 %'), logRow('13:05', 'Игра', 'Не сработал: «Созвон» важнее', 'skip')),
  Sec('Вчера', logRow('23:30', 'Перед сном', 'Затихло за 30 минут'), logRow('18:44', 'Выдернул наушники', 'Пауза')));
const Fired = () => { const s = Home(); s.n = 'Сценарий сработал'; return add(s, H({ x: 420, y: 636, h: 52, p: [0, 8, 0, 14], gap: 10, ai: 'c', r: 16, fill: 'inverse-surface', n: 'scenario-snackbar' }, Ic('bolt', 20, 'inverse-primary'), Tx('«Созвон»: громкость 15 %', 'Body/M', 'inverse-on-surface'), H({ h: 36, p: [0, 12], ai: 'c', r: 18 }, Tx('Отменить', 'Label/L Em', 'inverse-primary')))); };

const catalogGroup = (title, kind, data) => Vt({ w: 'fill', gap: 12, n: 'catalog-' + kind }, Tx(title, 'Display/XS'), data.map(q => Vt({ w: 'fill', p: 16, gap: 10, r: 24, fill: 'surface-low' }, H({ gap: 8, ai: 'c' }, Ic(q[1], 20, 'on-surface-variant'), Tx(q[0], 'Title/M'), Tx(String(q[2].length), 'Label/M', 'on-surface-variant')), H({ w: 'fill', wrap: 1, gap: 6, gapY: 6 }, q[2].map(it => Chip2(kind, it[0], it[1]))))));
const count = list => list.reduce((n, q) => n + q[2].length, 0);
const Catalog = () => ScenPage('Сценарии — все варианты', 2310, PageHead(`Все варианты: ${count(WHEN) + count(THEN)}`),
  catalogGroup('Если', 'when', WHEN), catalogGroup('То', 'then', THEN));

const SCENARIO_FLOW = () => ['Сценарии', [ScenList(), ScenEmpty(), EditCall(), EditBig(), Picker('Выбор события — звук и устройства', 'when', 'Что должно случиться?', WHEN, 1, 0), Picker('Выбор события — приложения', 'when', 'Что должно случиться?', WHEN, 0, 3), Picker('Выбор условия — время', 'and', 'Какое условие?', WHEN, 2, 1), Picker('Выбор действия — громкость', 'then', 'Что сделать?', THEN, 2, 0), Picker('Выбор действия — что играть', 'then', 'Что сделать?', THEN, 1, 0), AppPick(), TimePick(), EditTest(), Conflict(), ScenLog(), ScenTemplates(), Catalog(), Fired()]];
