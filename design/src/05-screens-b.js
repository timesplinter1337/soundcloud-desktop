// Screens, part B: artist, track, queue, full-window player, overlays and new proposals.

// ─── Artist ─────────────────────────────────────────────────────────────────
const ArtistHero = () => F({ w: 'fill', h: 340, n: 'artist-hero' },
  F({ x: 0, y: 0, w: 1104, h: 216, r: 36, fill: [art('b01'), { g: [['surface', 0, .7], ['surface', .6, 0]], a: 0 }], n: 'banner' }),
  Sh('cookie12', 176, 176, 'surface', { x: 20, y: 124 }),
  Sh('cookie12', 160, 160, art('c15'), { x: 28, y: 132, n: 'avatar' }),
  Vt({ x: 208, y: 228, gap: 2 }, H({ gap: 10, ai: 'c' }, Tx('Мира Соль', 'Display/M'), H({ w: 28, h: 28, r: 14, ai: 'c', jc: 'c', fill: 'primary', n: 'verified' }, Ic('check', 20, 'on-primary'))),
    H({ gap: 6, ai: 'c' }, Ic('location', 18, 'on-surface-variant'), Tx('Калининград', 'Body/M', 'on-surface-variant'))),
  Object.assign(H({ gap: 8, ai: 'c' }, Btn('Слушать', 'filled', 'M', 'play'), Btn('Перемешать', 'tonal', 'M', 'shuffle'), IB('open', 'tonal', 'M')), { x: 784, y: 236 }));
const statPill = (v, l, bg, on) => Vt({ grow: 1, p: [14, 20], gap: 0, r: 24, fill: bg, n: 'stat' }, Tx(v, 'Numeric/L', on), Tx(l, 'Label/M', on));
const ArtistStats = () => H({ w: 'fill', gap: 8, n: 'stats' }, statPill('48 тыс.', 'подписчиков', 'surface-low', 'on-surface'), statPill('212', 'подписок', 'surface-low', 'on-surface'), statPill('86', 'треков', 'surface-low', 'on-surface'), statPill('1,9 млн', 'прослушиваний', 'primary-container', 'on-primary-container'));
const TABS_A = ['Популярное', 'Треки', 'Альбомы', 'Плейлисты', 'Репосты', 'Лайки', 'Подписки', 'Подписчики'];
const ArtistTabs = sel => Vt({ w: 'fill', n: 'tabs' }, H({ gap: 24, n: 'tab-row' }, TABS_A.map((t, i) => U('Tab', { sel: i === sel ? '1' : '0' }, { txt: { label: t } }))), F({ w: 'fill', h: 1, fill: 'outline-variant' }));
const About = () => Vt({ w: 'fill', p: [14, 20], r: 24, fill: 'surface-low', n: 'about' }, Tx('Пишу медленную музыку у моря: плёнка, старые синтезаторы и шум прибоя. Новый альбом выйдет весной. Концерты и сотрудничество — в личные сообщения.', 'Body/M', 'on-surface', { w: 'fill' }));
const More = () => Btn('Показать ещё', 'tonal', 'M');
const Artist = () => Shell({ name: 'Артист — популярное', tab: 'none', back: 1, H: 1290, gap: 16, body: [ArtistHero(), ArtistStats(), About(), ArtistTabs(0), Rows([0, 11, 6, 3, 2, 8], { cur: 0, hover: 2, liked: [0] }), More()] });
const ArtistView = () => Shell({ name: 'Артист — экран', tab: 'none', back: 1, gap: 16, body: [ArtistHero(), ArtistStats(), ArtistTabs(0), Rows([0, 11, 6], { cur: 0, liked: [0] })] });
const ArtistAlbums = () => Shell({ name: 'Артист — альбомы', tab: 'none', back: 1, H: 1150, gap: 16, body: [ArtistHero(), ArtistStats(), ArtistTabs(2), H({ w: 'fill', wrap: 1, gap: 66, gapY: 20, n: 'grid' }, [1, 5, 9, 2, 4, 6, 3, 0].map(i => ListC(i)))] });
const ArtistFollowers = () => Shell({ name: 'Артист — подписчики', tab: 'none', back: 1, H: 1120, gap: 16, body: [ArtistHero(), ArtistStats(), ArtistTabs(7), H({ w: 'fill', wrap: 1, gap: 66, gapY: 20, n: 'grid' }, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(i => ArtistC(i, i === 2))), More()] });
const ArtistLoading = () => Shell({ name: 'Артист — загрузка', tab: 'none', back: 1, dock: 'idle', gap: 16, body: [
  F({ w: 'fill', h: 340 }, Skel(1104, 216, 36, { x: 0, y: 0 }), Sh('cookie12', 176, 176, 'surface', { x: 20, y: 124 }), Sh('cookie12', 160, 160, 'surface-high', { x: 28, y: 132 }), Skel(320, 44, 16, { x: 208, y: 232 }), Skel(140, 20, 8, { x: 208, y: 284 })),
  H({ w: 'fill', gap: 8 }, [1, 2, 3, 4].map(() => Skel('fill', 74, 24, { fill: 'surface-low' })))] });

// ─── Track ──────────────────────────────────────────────────────────────────
const Marker = (x, a) => Sh('circle', 24, 24, art(a), { x, y: 170, n: 'marker' });
const TrackHero = (o) => {
  o = o || {};
  return F({ w: 'fill', h: 408, r: 40, fill: 'surface-low', clip: 1, n: 'track-hero' },
    Sh('squircle', 232, 232, art('c01'), { x: 848, y: 24, n: 'cover' }),
    U('PlayToggle', { state: 'pause', size: 'L', tone: 'primary' }, {}, { x: 28, y: 28 }),
    Vt({ x: 140, y: 24, w: 680, gap: 2 }, Tx('Тихий прилив', 'Display/M', 'on-surface', { w: 'fill', maxLines: 1 }), Tx('Мира Соль', 'Title/L', 'primary-text'), Tx('2 марта 2026 · ambient · 192 кбит/с HLS', 'Label/M', 'on-surface-variant')),
    F({ x: 28, y: 140, w: 804, h: 180, n: 'wave-block' },
      !o.noLive && H({ x: 240, y: 0, h: 36, p: [0, 14, 0, 6], gap: 8, ai: 'c', r: 18, fill: 'tertiary-container', n: 'live-comment' }, Sh('circle', 24, 24, art('c10')), Tx('sasha_nights', 'Label/M Em', 'on-tertiary-container'), Tx('вот этот переход — космос', 'Label/L', 'on-tertiary-container')),
      !o.noLive && P('M0 0 L12 0 L6 7 Z', 12, 7, { x: 330, y: 36, fill: 'tertiary-container', n: 'caret' }),
      Object.assign(Wave(804, 112, 3.2, .42, 'primary', 'outline-variant', { n: 'big-wave', bar: 4, gap: 3 }), { x: 0, y: 48 }),
      F({ x: 0, y: 150, w: 804, h: 28, n: 'markers' }, [[60, 'c10'], [150, 'c04'], [326, 'c15'], [470, 'c06'], [522, 'c13'], [660, 'c02'], [760, 'c17']].map(m => Object.assign(Sh('circle', 24, 24, art(m[1]), { n: 'marker' }), { x: m[0], y: 2 })))),
    H({ x: 848, y: 268, w: 232, jc: 'sb', n: 'stats' }, [['281 тыс.', 'слуш.'], ['12 тыс.', 'лайков'], ['642', 'комм.']].map(s => Vt({ gap: 0 }, Tx(s[0], 'Numeric/M'), Tx(s[1], 'Label/M', 'on-surface-variant')))),
    H({ x: 28, y: 344, gap: 8, n: 'actions' }, Btn('12 тыс.', 'filled', 'M', 'heart-filled'), Btn('Радио', 'tonal', 'M', 'radio'), Btn('Играть следующим', 'tonal', 'M', 'next'), Btn('В очередь', 'tonal', 'M', 'queue'), IB('open', 'tonal', 'M')));
};
const Tags = () => H({ w: 'fill', wrap: 1, gap: 8, gapY: 8, n: 'tags' }, ['#ambient', '#tape', '#sea', '#lofi', '#kaliningrad'].map(t => U('Chip', { state: 'off' }, { txt: { label: t } })));
const CM = [['sasha_nights', '1:24', '2 дня назад', 'Вот этот переход на минуте двадцать — просто космос.', 'c10'], ['tanya.wav', '0:42', 'неделю назад', 'Слушаю на репите третий день, плёночный шум просто лечит.', 'c04'], ['dom12', '', 'месяц назад', 'Когда альбом?', 'c17'], ['low_end_theory', '2:51', 'месяц назад', 'Бас в конце! Кто-нибудь, найдите мне такой же синтезатор, пожалуйста.', 'c13']];
const Comments = () => Vt({ w: 'fill', gap: 16, n: 'comments' }, H({ gap: 12, ai: 'c' }, Tx('Комментарии', 'Display/XS'), Badge('642', 2)), CM.map(m => U('Comment', {}, Object.assign({ txt: { name: m[0], time: m[1], ago: m[2], body: m[3] }, art: { avatar: m[4] } }, m[1] ? {} : { hide: ['stamp'] }), { w: 'fill' })), Btn('Показать ещё', 'tonal', 'M'));
const TrackMain = () => Vt({ w: 'fill', gap: 16, n: 'details' }, Tx('Описание', 'Display/XS'), Tx('Записано на кассетную деку у открытого окна. Прибой настоящий, чайки тоже. Спасибо всем, кто слушает на хороших наушниках.', 'Body/M', 'on-surface', { w: 'fill' }), Btn('Показать полностью', 'text', 'S'), Tags(), Comments());
const Likers = () => H({ gap: 6, wrap: 1, gapY: 6, w: 'fill', n: 'likers' }, ['c10', 'c04', 'c17', 'c13', 'c06', 'c02', 'c15', 'c19', 'c08', 'c11', 'c16', 'c14'].map(a => Sh('circle', 40, 40, art(a))));
const TrackSide = () => Vt({ w: 320, gap: 14, n: 'sidebar' },
  Vt({ w: 'fill', p: 16, gap: 12, r: 28, fill: 'surface-low', n: 'artist-card' }, H({ gap: 12, ai: 'c', w: 'fill' }, Sh('cookie12', 56, 56, art('c15')), Vt({ w: 'fill', gap: 0 }, Tx('Мира Соль', 'Title/M', 'on-surface', { w: 'fill' }), Tx('48 тыс. подписчиков', 'Body/S', 'on-surface-variant', { w: 'fill' }))), Btn('Профиль', 'tonal', 'S', 'person')),
  Tx('Похожие треки', 'Display/XS'), Mini([6, 2, 8, 11]), Tx('В плейлистах', 'Display/XS'), Mini([1, 5]), Tx('Нравится', 'Display/XS'), Likers());
const Track = () => Shell({ name: 'Трек — вся страница', tab: 'none', back: 1, H: 1420, gap: 20, body: [TrackHero(), H({ w: 'fill', gap: 32, n: 'columns' }, TrackMain(), TrackSide())] });
const TrackView = () => Shell({ name: 'Трек — экран', tab: 'none', back: 1, gap: 16, body: [TrackHero(), H({ w: 'fill', gap: 32, n: 'columns' }, TrackMain(), TrackSide())] });
const TrackCommentsFail = () => Shell({ name: 'Трек — комментарии с ошибкой', tab: 'none', back: 1, H: 1040, gap: 20, dock: 'paused', body: [TrackHero({ noLive: 1 }), Vt({ w: 'fill', gap: 12 }, H({ gap: 12, ai: 'c' }, Tx('Комментарии', 'Display/XS')), ErrorBox('Не удалось загрузить комментарии.', 'Повторить')), H({ gap: 12, ai: 'c', h: 40 }, Loader(28), Tx('Загружаем похожие треки…', 'Title/M', 'on-surface-variant'))] });

// ─── Queue ──────────────────────────────────────────────────────────────────
function QueuePanel(empty) {
  return Vt({ w: 368, r: 32, fill: 'surface-low', p: 16, gap: 12, clip: 1, n: 'queue-panel' },
    H({ w: 'fill', h: 44, ai: 'c', jc: 'sb' }, Tx('Очередь', 'Display/S'), H({ ai: 'c' }, IB('close', 'std', 'M'))),
    !empty && F({ w: 'fill', h: 136, r: 28, fill: 'primary', clip: 1, n: 'now-card' },
      Sh('cookie12', 148, 148, art('c01'), { x: 216, y: -6 }),
      Tx('СЕЙЧАС ИГРАЕТ', 'Label/S', 'on-primary', { x: 16, y: 14 }), Tx('Тихий\nприлив', 'Display/XS', 'on-primary', { x: 16, y: 34 }), Tx('Мира Соль', 'Body/M', 'on-primary', { x: 16, y: 92 })),
    H({ w: 'fill', h: 56, p: [0, 14, 0, 16], ai: 'c', gap: 12, r: 20, fill: 'surface-container', n: 'autoplay' }, Vt({ w: 'fill', gap: 0 }, Tx('Автовоспроизведение', 'Title/S'), Tx('В конце — похожие треки', 'Body/S', 'on-surface-variant')), U('Switch', { on: '1' })),
    empty
      ? Empty('cookie6', 'surface-high', 'queue', 'on-surface-variant', 'Очередь пуста', 'Включите любой трек.', null, { size: 112 })
      : [Tx('Далее', 'Title/M'), Vt({ w: 'fill', grow: 1, clip: 1 }, Mini([1, 2, 3, 4, 5, 6]))]);
}
const Queue = () => Shell({ name: 'Очередь', tab: 'home', queue: QueuePanel(), gap: 16, body: [Tx('Лоу-фай', 'Display/M'), Rows([0, 1, 2, 3, 4, 5], { cur: 0 })], top: U('Caption', {}, {}, { x: W0 - 132 - 372, y: 14 }) });
const QueueEmpty = () => Shell({ name: 'Очередь — пусто', tab: 'home', dock: 'idle', queue: QueuePanel(true), gap: 16, body: [Empty('flower', 'tertiary', 'tune', 'on-tertiary', 'Подборок пока нет', 'Выберите жанры, и здесь появятся популярные треки.', Btn('Выбрать жанры', 'filled', 'L', 'tune'))], top: U('Caption', {}, {}, { x: W0 - 132 - 372, y: 14 }) });

// ─── Full-window player ─────────────────────────────────────────────────────
const LYR = ['Я оставила окно открытым', 'и море вошло в комнату,', 'лёгкое, как плёночный шум,', 'тихий прилив у самой кровати.', 'Кто-то зовёт меня с берега,', 'но я не слышу слов —', 'только волна и волна.'];
function lyricsSynced(active) {
  return Vt({ w: 'fill', gap: 16, n: 'lyrics' }, LYR.map((l, i) => Tx(l, i === active ? 'Lyric/Active' : 'Lyric/Line', i === active ? 'on-surface' : 'on-surface-variant', { w: 'fill', op: i === active ? 1 : i < active ? .3 : .6 })));
}
function NowPlaying(o) {
  const W = o.W || W0, Ht = o.H || H0;
  return F({ n: o.name, W, H: Ht, w: W, h: Ht, fill: 'surface', clip: 1, theme: o.theme },
    F({ x: -80, y: -80, w: W + 160, h: Ht + 160, fill: art(o.bg || o.art), blur: o.bg ? 8 : 90, op: o.bg ? .9 : .55, n: 'backdrop' }),
    F({ x: 0, y: 0, w: W, h: Ht, fill: o.bg ? c('surface', .72) : { g: [['surface', .55, 0], ['surface', .92, .75]], a: 90 }, n: 'scrim' }),
    H({ x: 16, y: 12, w: W - 28, h: 44, ai: 'c', gap: 8, n: 'top' }, IB('chevron-down', 'tonal', 'M'), Tx('Сейчас играет', 'Title/M', 'on-surface', { w: 'fill' }), IB('expand', 'std', 'M'), U('Caption', {})),
    Vt({ x: 56, y: 64, w: 500, ai: 'c', gap: 10, n: 'player' },
      F({ w: 344, h: 344, n: 'cover-block' }, Object.assign(WavyRing(344, .42, 'primary', c('on-surface', .16)), { x: 0, y: 0 }), Sh('cookie12', 296, 296, art(o.art), { x: 24, y: 24, n: 'cover' })),
      Vt({ w: 'fill', ai: 'c', gap: 0 }, Tx(o.title, 'Display/S', 'on-surface', { w: 'fill', align: 'c', maxLines: 1 }), Tx(o.artist, 'Title/M', 'primary-text', { w: 'fill', align: 'c' })),
      H({ w: 'fill', ai: 'c', gap: 10, n: 'seek' }, Tx('1:24', 'Label/M Em', 'on-surface-variant'), Wave(420, 44, o.seed || 3.2, .42, 'primary', c('on-surface', .24), { n: 'wave' }), Tx('3:42', 'Label/M Em', 'on-surface-variant')),
      H({ w: 'fill', ai: 'c', jc: 'c', gap: 8, n: 'controls' },
        IB('shuffle', 'accent', 'M'),
        H({ w: 84, h: 64, ai: 'c', jc: 'c', r: [32, 12, 12, 32], fill: 'secondary-container', n: 'prev' }, Ic('previous', 30, 'on-secondary-container')),
        U('PlayToggle', { state: 'pause', size: 'L', tone: 'primary' }, {}, { n: 'play' }),
        H({ w: 84, h: 64, ai: 'c', jc: 'c', r: [12, 32, 32, 12], fill: 'secondary-container', n: 'next' }, Ic('next', 30, 'on-secondary-container')),
        IB('repeat', 'std', 'M')),
      H({ ai: 'c', gap: 8, n: 'footer' }, IB('heart-filled', 'accent', 'M'), Ic('volume', 20, 'on-surface-variant'), H({ w: 148, h: 20, ai: 'c', gap: 3 }, F({ w: 96, h: 8, r: [4, 2, 2, 4], fill: 'primary' }), F({ w: 3, h: 20, r: 2, fill: 'primary' }), F({ w: 'fill', h: 8, r: [2, 4, 4, 2], fill: c('on-surface', .2) })), Gap(8), Tx('Далее', 'Label/M Em', 'on-surface-variant'), Tx(o.next || 'Неоновый дождь', 'Label/L', 'on-surface'))),
    Vt({ x: 612, y: 72, w: W - 612 - 40, h: Ht - 72, gap: 20, clip: 1, n: 'lyrics-column' },
      H({ gap: 10, ai: 'c' }, Tx('Текст песни', 'Display/XS'), o.source && U('SourceChip', {}, { txt: { label: o.source } })),
      o.lyrics));
}
const NPSynced = () => NowPlaying({ name: 'Плеер — синхронный текст', art: 'c01', title: 'Тихий прилив', artist: 'Мира Соль', source: 'LRCLIB', lyrics: lyricsSynced(3) });
const NPPlain = () => NowPlaying({ name: 'Плеер — Ultraviolet, обычный текст', theme: 'Dyn Ultraviolet', art: 'c02', title: 'Неоновый дождь', artist: 'Ночной рейс', source: 'Описание трека', seed: 5.1, next: 'Soft Static', lyrics: Tx(['Неон стекает по стеклу,', 'и город дышит в такт дождю.', 'Я ухожу в ночной маршрут,', 'где станции не назовут.', '', 'Припев', 'Гори, гори, неоновый дождь,', 'ты всё равно меня найдёшь.'].join('\n'), 'Headline/S', 'on-surface', { w: 'fill' }) });
const NPMissing = () => NowPlaying({ name: 'Плеер — Acid, текст не найден', theme: 'Dyn Acid', art: 'c05', title: 'Кислород', artist: 'VANTA', seed: 1.7, next: 'Ghost Signal', lyrics: Vt({ w: 'fill', h: 520, ai: 'c', jc: 'c', gap: 16 }, F({ w: 180, h: 180 }, Sh('boom', 180, 180, 'primary', { x: 0, y: 0 }), Ic('lyrics', 64, 'on-primary', { x: 58, y: 58 })), Tx('Текст не найден', 'Display/S', 'on-surface', { w: 'fill', align: 'c' }), Tx('Его нет ни в открытой базе LRCLIB, ни в описании трека.', 'Body/L', 'on-surface-variant', { w: 'fill', align: 'c' }), H({ gap: 8 }, Btn('Вставить текст', 'filled', 'M', 'lyrics'), Btn('Загрузить .lrc', 'tonal', 'M', 'upload'))) });
const NPLoading = () => NowPlaying({ name: 'Плеер — текст загружается', art: 'c12', title: 'Ржавый закат', artist: 'Обочина', seed: 4.4, next: 'Сон в электричке', lyrics: Vt({ w: 'fill', gap: 22 }, H({ gap: 12, ai: 'c' }, Loader(32), Tx('Ищем текст песни…', 'Title/M', 'on-surface-variant')), [520, 440, 560, 360, 480].map(w => Skel(w, 32, 16, { fill: c('on-surface', .08) }))) });
const NPImmersive = () => {
  const W = 1600, Ht = 900;
  return F({ n: 'Плеер — полный экран', W, H: Ht, w: W, h: Ht, fill: 'surface', clip: 1 },
    F({ x: -80, y: -80, w: W + 160, h: Ht + 160, fill: art('c01'), blur: 110, op: .7, n: 'backdrop' }),
    F({ x: 0, y: 0, w: W, h: Ht, fill: { g: [['surface', .45, 0], ['surface', .9, 1]], a: 180 }, n: 'scrim' }),
    Sh('cookie12', 680, 680, c('primary', .1), { x: 1090, y: -180 }),
    Vt({ x: 96, y: 150, w: 1300, gap: 26, n: 'lyrics' },
      Tx('лёгкое, как плёночный шум,', 'Lyric/Line', 'on-surface-variant', { op: .35 }),
      Tx('тихий прилив\nу самой кровати.', 'Display/XL', 'on-surface', { w: 'fill' }),
      Tx('Кто-то зовёт меня с берега,', 'Lyric/Line', 'on-surface-variant', { op: .6 })),
    H({ x: 96, y: 730, w: 1408, ai: 'c', gap: 20, n: 'bottom' },
      Sh('cookie9', 96, 96, art('c01')),
      Vt({ w: 240, gap: 0 }, Tx('Тихий прилив', 'Title/L', 'on-surface', { w: 'fill' }), Tx('Мира Соль', 'Body/L', 'primary-text', { w: 'fill' })),
      U('PlayToggle', { state: 'pause', size: 'L', tone: 'primary' }),
      Tx('1:24', 'Label/L Em', 'on-surface-variant'), Wave(820, 72, 3.2, .42, 'primary', c('on-surface', .25), { n: 'wave', bar: 4, gap: 3 }), Tx('3:42', 'Label/L Em', 'on-surface-variant'),
      IB('shrink', 'tonal', 'L')),
    Tx('Esc — выйти', 'Label/L', 'on-surface-variant', { x: 96, y: 40 }));
};

// ─── Overlays ───────────────────────────────────────────────────────────────
const SH = [{ y: 12, b: 36, c: '#000000', o: .45 }];
const MenuGroup = (items, r) => Vt({ w: 'fill', p: 6, gap: 2, r: r || 8, fill: 'surface-high', n: 'menu-group' }, items.map((it, i) => U('MenuItem', { state: it[2] || 'default' }, { txt: { label: it[0] }, ic: { icon: it[1] } }, { w: 'fill' })));
const Menu = (x, y) => Vt({ x, y, w: 272, gap: 3, n: 'context-menu', shadow: SH, r: 24 },
  MenuGroup([['Играть следующим', 'next', 'hover'], ['Добавить в очередь', 'queue'], ['Радио по треку', 'radio']], [20, 20, 6, 6]),
  MenuGroup([['Перейти к артисту', 'person'], ['В избранное', 'heart']], 6),
  MenuGroup([['В «Ночная смена»', 'playlist-add'], ['В «Берег»', 'playlist-add'], ['В новый плейлист', 'library']], [6, 6, 20, 20]));
const MenuScreen = () => add(SearchTracks(), Menu(778, 232));
const MenuInList = () => { const s = Playlist(); s.n = 'Меню — в своём плейлисте'; return add(s, Vt({ x: 760, y: 300, w: 272, gap: 3, shadow: SH, r: 24, n: 'context-menu' }, MenuGroup([['Играть следующим', 'next'], ['Добавить в очередь', 'queue'], ['Радио по треку', 'radio']]), MenuGroup([['Убрать из плейлиста', 'playlist-remove', 'danger']]))); };
const Scrim = (W, Ht) => F({ x: 0, y: 0, w: W || W0, h: Ht || H0, fill: c('scrim', .6), n: 'scrim' });
const DialogCard = (o) => Vt({ x: (W0 - 440) / 2, y: o.y || 230, w: 440, p: 28, gap: 18, r: 40, fill: 'surface-high', n: 'dialog', shadow: SH, ai: o.center ? 'c' : null }, o.hero, Tx(o.title, 'Display/S', 'on-surface', { w: 'fill', align: o.center ? 'c' : 'l' }), o.content, H({ w: 'fill', jc: 'e', gap: 8, n: 'actions' }, o.actions));
const DlgCreate = () => { const s = Lists(); s.n = 'Диалог — новый плейлист'; return add(s, Scrim(), DialogCard({ title: 'Новый плейлист', hero: F({ w: 96, h: 112 }, Sh('arch', 96, 112, 'tertiary', { x: 0, y: 0 }), Ic('add', 40, 'on-tertiary', { x: 28, y: 40 })), content: U('TextField', { state: 'focus' }, { txt: { value: 'Ночная смена' } }, { w: 'fill' }), actions: [Btn('Отмена', 'text', 'M'), Btn('Создать', 'filled', 'M')] })); };
const DlgRename = () => { const s = LocalList(); s.n = 'Диалог — переименование'; return add(s, Scrim(), DialogCard({ title: 'Название плейлиста', content: U('TextField', { state: 'focus' }, { txt: { value: 'Берег' } }, { w: 'fill' }), actions: [Btn('Отмена', 'text', 'M'), Btn('Сохранить', 'filled', 'M')] })); };
const DlgRenameError = () => { const s = LocalList(); s.n = 'Диалог — пустое название'; return add(s, Scrim(), DialogCard({ title: 'Название плейлиста', content: Vt({ w: 'fill', gap: 6 }, U('TextField', { state: 'error' }, { txt: { value: ' ' } }, { w: 'fill' }), Tx('Название не может быть пустым', 'Body/S', 'error')), actions: [Btn('Отмена', 'text', 'M'), Btn('Сохранить', 'filled', 'M')] })); };
const DlgDelete = () => { const s = LocalList(); s.n = 'Диалог — удаление'; return add(s, Scrim(), DialogCard({ center: 1, title: 'Удалить плейлист?', hero: F({ w: 96, h: 96 }, Sh('boom', 96, 96, 'error', { x: 0, y: 0 }), Ic('delete', 36, 'on-error', { x: 30, y: 30 })), content: Tx('«Берег» и его 12 треков исчезнут с этого компьютера. Сами треки на SoundCloud останутся.', 'Body/M', 'on-surface-variant', { w: 'fill', align: 'c' }), actions: [Btn('Отмена', 'text', 'M'), Btn('Удалить', 'danger', 'M', 'delete')] })); };
const Sparks = (cx, cy) => [[-70, -46, 22, 'pink', 1], [44, -62, 30, 'primary', 1], [96, 6, 14, 'lime', 0], [-34, -90, 14, 'tertiary', 0], [4, -112, 20, 'on-primary-container', 1], [-104, 10, 12, 'primary', 0], [84, -104, 12, 'pink', 0], [-92, -84, 12, 'lime', 0], [118, -50, 18, 'tertiary', 1], [-128, -30, 16, 'lime', 1]].map(s => s[4] ? Sh('heart', s[2], s[2] * .9, s[3], { x: cx + s[0], y: cy + s[1], n: 'spark-heart' }) : F({ x: cx + s[0], y: cy + s[1], w: s[2], h: s[2], r: s[2] / 2, fill: s[3], n: 'spark' }));
const LikeBurst = () => { const s = SearchTracks([0, 2, 4]); s.n = 'Снэкбар и взрыв сердечек'; return add(s, Sparks(1030, 344), U('Snackbar', {}, { txt: { label: 'Добавлено в избранное', 'action-label': 'Отменить' } }, { x: 440, y: 636 })); };
const ToastAdd = () => { const s = Home(); s.n = 'Снэкбар — добавлено'; return add(s, U('Snackbar', {}, {}, { x: 460, y: 636 })); };
const TopPill = () => { const s = Shell({ name: 'Длинная страница — «Наверх»', tab: 'likes', gap: 2, padT: 0, body: [Rows([3, 5, 7, 9, 10, 11, 1, 2], {})] }); return add(s, H({ x: 620, y: 88, h: 40, p: [0, 16, 0, 12], gap: 8, ai: 'c', r: 20, fill: 'primary', shadow: SH, n: 'to-top' }, Ic('arrow-up', 18, 'on-primary'), Tx('Наверх', 'Label/L Em', 'on-primary'))); };
const Tooltip = () => { const s = Home(); s.n = 'Подсказки на панели'; return add(s, Vt({ x: 300, y: 650, h: 32, p: [6, 12], r: 8, fill: 'inverse-surface', n: 'tooltip' }, Tx('Пробел', 'Label/M', 'inverse-on-surface')), Vt({ x: 930, y: 650, h: 32, p: [6, 12], r: 8, fill: 'inverse-surface', n: 'tooltip' }, Tx('1:12 — 42 %', 'Label/M', 'inverse-on-surface'))); };

// ─── Global failure & proposals ─────────────────────────────────────────────
const Offline = () => Shell({ name: 'Нет соединения', tab: 'home', dock: 'error', body: [Empty('clover4', 'error-container', 'offline', 'on-error-container', 'Нет соединения', 'SoundCloud недоступен. Лайки и история лежат на этом компьютере, а стриминг вернётся вместе с сетью.', H({ gap: 8 }, Btn('Повторить', 'filled', 'L', 'refresh'), Btn('Открыть лайки', 'tonal', 'L', 'heart')), { size: 200 })] });

const key = t => H({ h: 32, p: [0, 10], r: 10, ai: 'c', jc: 'c', fill: 'surface-highest', n: 'key' }, Tx(t, 'Label/L Em'));
const shortcut = (l, ...ks) => H({ w: 'fill', h: 44, ai: 'c', jc: 'sb', n: 'shortcut' }, Tx(l, 'Body/L'), H({ gap: 4, ai: 'c' }, ks.map(key)));
const Shortcuts = () => { const s = Home(); s.n = 'Горячие клавиши (новый)'; return add(s, Scrim(), Vt({ x: (W0 - 520) / 2, y: 110, w: 520, p: 28, gap: 8, r: 40, fill: 'surface-high', n: 'dialog', shadow: SH }, H({ w: 'fill', ai: 'c', jc: 'sb', h: 48 }, Tx('Горячие клавиши', 'Display/S'), IB('close', 'std', 'M')), shortcut('Пауза и воспроизведение', 'Пробел'), shortcut('Закрыть плеер или диалог', 'Esc'), shortcut('Назад', 'Боковая кнопка мыши'), shortcut('Поиск', 'Ctrl', 'K'), shortcut('Следующий трек', 'Ctrl', '→'), shortcut('Предыдущий трек', 'Ctrl', '←'), shortcut('Лайк', 'L'), shortcut('Очередь', 'Q'))); };
const MiniPlayer = () => F({ n: 'Мини-плеер (новый)', W: 420, H: 168, w: 420, h: 168, fill: 'primary', clip: 1, r: 36 },
  Sh('cookie12', 190, 190, art('c01'), { x: 268, y: -22 }),
  Tx('Тихий прилив', 'Display/XS', 'on-primary', { x: 22, y: 18 }), Tx('Мира Соль', 'Body/M', 'on-primary', { x: 22, y: 46 }),
  H({ x: 18, y: 88, gap: 4, ai: 'c' }, U('IconButton', { style: 'ink', size: 'S' }, { ic: { icon: 'previous' } }), U('PlayToggle', { state: 'pause', size: 'M', tone: 'ink' }), U('IconButton', { style: 'ink', size: 'S' }, { ic: { icon: 'next' } })),
  Object.assign(Wave(120, 40, 3.2, .42, 'on-primary', c('on-primary', .3), { n: 'wave' }), { x: 188, y: 100 }));

// Narrow window (the app's 900×600 minimum): rail stays, sidebars collapse, dock drops the wave.
const DockCompact = (Wd) => H({ x: 8, y: 600 - 80, w: Wd - 16, h: 72, r: 36, fill: 'surface-high', p: [0, 12, 0, 8], gap: 10, ai: 'c', n: 'dock-compact' },
  Sh('cookie9', 56, 56, art('c01')), Vt({ w: 'fill', gap: 0 }, Tx('Тихий прилив', 'Title/M', 'on-surface', { w: 'fill', maxLines: 1 }), Tx('Мира Соль', 'Body/M', 'on-surface-variant', { w: 'fill', maxLines: 1 })),
  Wave(180, 32, 3.2, .42, 'primary', 'outline-variant', { n: 'wave', bar: 2, gap: 2 }),
  IB('previous', 'std', 'S'), U('PlayToggle', { state: 'pause', size: 'S', tone: 'primary' }), IB('next', 'std', 'S'), IB('queue', 'std', 'S'), IB('expand', 'std', 'S'));
const Compact = () => {
  const Wd = 900, Ht = 600, pW = Wd - 88 - 8, pH = Ht - 8 - 88;
  return F({ n: 'Узкое окно 900×600', W: Wd, H: Ht, w: Wd, h: Ht, fill: 'surface-lowest', clip: 1 },
    U('Rail', { tab: 'home' }, {}, { x: 0, y: 8, h: pH, n: 'rail' }),
    Vt({ x: 88, y: 8, w: pW, h: pH, r: 32, fill: 'surface', clip: 1, n: 'pane' },
      H({ w: 'fill', h: 64, p: [12, 12, 0, 24], gap: 12, ai: 'c' }, U('SearchBar', { state: 'empty' }, {}, { w: 'fill' }), U('Caption', {})),
      Vt({ w: 'fill', grow: 1, p: [8, 24, 0, 24], gap: 12 },
        F({ w: 'fill', h: 180, r: 32, fill: 'primary', clip: 1 }, Sh('cookie12', 240, 240, art('c01'), { x: 600, y: -30 }), Tx('ПРОДОЛЖИТЬ СЛУШАТЬ', 'Label/M Em', 'on-primary', { x: 24, y: 20 }), Tx('Тихий прилив', 'Display/S', 'on-primary', { x: 24, y: 40 }), Tx('Мира Соль', 'Title/M', 'on-primary', { x: 24, y: 80 }), H({ x: 24, y: 112, gap: 12, ai: 'c' }, U('PlayToggle', { state: 'pause', size: 'S', tone: 'ink' }), Wave(320, 44, 3.2, .42, 'on-primary', c('on-primary', .28), { n: 'wave' }))),
        SecHead('Лоу-фай', 'Показать всё'),
        H({ w: 'fill', gap: 12, clip: 1 }, Card(1, 'large'), Card(2, 'small'), Card(3, 'small')))),
    DockCompact(Wd));
};
const CompactPlayer = () => {
  const Wd = 900, Ht = 600;
  return F({ n: 'Узкое окно — плеер', W: Wd, H: Ht, w: Wd, h: Ht, fill: 'surface', clip: 1 },
    F({ x: -60, y: -60, w: Wd + 120, h: Ht + 120, fill: art('c01'), blur: 70, op: .5, n: 'backdrop' }), F({ x: 0, y: 0, w: Wd, h: Ht, fill: c('surface', .75), n: 'scrim' }),
    H({ x: 12, y: 8, w: Wd - 20, h: 44, ai: 'c', gap: 8 }, IB('chevron-down', 'tonal', 'M'), Tx('Сейчас играет', 'Title/M', 'on-surface', { w: 'fill' }), U('Caption', {})),
    Vt({ x: 40, y: 60, w: 340, ai: 'c', gap: 8 }, F({ w: 256, h: 256 }, Object.assign(WavyRing(256, .42, 'primary', c('on-surface', .16), { weight: 5, amp: 3, n: 20 }), { x: 0, y: 0 }), Sh('cookie12', 216, 216, art('c01'), { x: 20, y: 20 })), Tx('Тихий прилив', 'Display/XS', 'on-surface'), Tx('Мира Соль', 'Title/S', 'primary-text'), Wave(320, 36, 3.2, .42, 'primary', c('on-surface', .24), { n: 'wave', bar: 2, gap: 2 }), H({ ai: 'c', gap: 6 }, IB('shuffle', 'accent', 'S'), IB('previous', 'tonal', 'M'), U('PlayToggle', { state: 'pause', size: 'M', tone: 'primary' }), IB('next', 'tonal', 'M'), IB('repeat', 'std', 'S'))),
    Vt({ x: 420, y: 72, w: 440, h: 520, gap: 12, clip: 1 }, Tx('Текст песни', 'Display/XS'), Tx(LYR[2], 'Title/L', 'on-surface-variant', { w: 'fill', op: .4 }), Tx(LYR[3], 'Headline/L', 'on-surface', { w: 'fill' }), Tx(LYR[4], 'Title/L', 'on-surface-variant', { w: 'fill', op: .7 }), Tx(LYR[5], 'Title/L', 'on-surface-variant', { w: 'fill', op: .7 }), Tx(LYR[6], 'Title/L', 'on-surface-variant', { w: 'fill', op: .7 })));
};
const light = (s, n) => { s.theme = 'M3E Light'; s.n = n; return s; };

const FLOWS = () => [
  FIRST_RUN_FLOW(),
  ['Главная', [Home(), HomeFull(), HomeLoading(), HomeNoGenres(), HomeShelfError(), Offline()]],
  ['Поиск', [SearchIdle(), SearchTracks(), SearchArtists(), SearchLists(), SearchLoading(), SearchEmpty(), SearchError()]],
  ['Лайки и недавнее', [Likes(), LikesEmpty(), History(), HistoryEmpty(), TopPill()]],
  ['Плейлисты', [Lists(), ListsEmpty(), ListsImport('empty', 'Импорт — форма'), ListsImport('busy', 'Импорт — загрузка'), ListsImport('error', 'Импорт — ошибка'), Playlist(), Radio(), LocalList(), LocalEmpty()]],
  ['Артист', [ArtistView(), Artist(), ArtistAlbums(), ArtistFollowers(), ArtistLoading()]],
  ['Трек', [TrackView(), Track(), TrackCommentsFail()]],
  ['Очередь и плеер', [Queue(), QueueEmpty(), NPSynced(), NPPlain(), NPMissing(), NPLoading(), NPImmersive()]],
  ['Оверлеи', [MenuScreen(), MenuInList(), DlgCreate(), DlgRename(), DlgRenameError(), DlgDelete(), LikeBurst(), ToastAdd(), Tooltip()]],
  SETTINGS_FLOW(),
  CUSTOM_FLOW(),
  SCENARIO_FLOW(),
  ['Предложения и адаптив', [Shortcuts(), MiniPlayer(), Compact(), CompactPlayer(), light(Home(), 'Светлая тема — главная'), light(SearchTracks(), 'Светлая тема — поиск'), light(LocalList(), 'Светлая тема — плейлист')]],
];
