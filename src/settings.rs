//! Settings: the schema of every category screen (from design/src/07-settings.js) and
//! the chosen values, saved to settings.json next to the library. A value that was never
//! changed is not stored, so new defaults reach old files.

use std::fs;
use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use serde_json::{Map, Value};

use sc_desktop::client_id;

/// How a slider value reads.
#[derive(Clone, Copy)]
pub enum Fmt {
    Percent,
    Px,
    Seconds,
    Times,
    Count,
}

/// Tile previews the interface knows how to draw (see TilePreview in settings.slint).
pub mod tiles {
    pub const LOOKS: i32 = 1;
    pub const SCHEMES: i32 = 2;
    pub const DENSITY: i32 = 5;
    pub const FONTS: i32 = 6;
    pub const WAVES: i32 = 8;
    pub const DOCK_POS: i32 = 9;
    pub const PLAY_SHAPES: i32 = 10;
    pub const BACKDROPS: i32 = 11;
    pub const BURSTS: i32 = 13;
}

pub enum Control {
    Switch(bool),
    /// Connected button group.
    Group(&'static [&'static str], usize),
    Slider { min: f32, max: f32, step: f32, default: f32, fmt: Fmt },
    /// Dropdown.
    Choice(&'static [&'static str], usize),
    /// A button running an app command; `style`: 0 tonal, 1 outlined, 2 filled, 3 danger.
    Button { label: &'static str, style: i32, command: &'static str },
    Tiles(i32, &'static [&'static str], usize),
    /// Accent seed shapes (index into the seeds in settings.slint).
    Seeds(usize),
    /// Waveform color swatches.
    Swatches(usize),
    /// A key combination, shown as keycaps.
    Keys(&'static [&'static str]),
    /// The genre chips of the home page (the library's genres).
    Genres,
    /// Plain text on the right.
    Info(&'static str),
    /// The version card of "О приложении".
    About,
}

pub struct Item {
    pub key: &'static str,
    pub title: &'static str,
    pub sub: &'static str,
    /// Icon name for list-like rows (dock buttons, rail sections); see settings.slint.
    pub icon: &'static str,
    pub control: Control,
}

pub struct Section {
    pub title: &'static str,
    pub items: Vec<Item>,
}

fn item(key: &'static str, title: &'static str, control: Control) -> Item {
    Item { key, title, sub: "", icon: "", control }
}

fn switch(key: &'static str, title: &'static str, on: bool) -> Item {
    item(key, title, Control::Switch(on))
}

fn group(key: &'static str, title: &'static str, options: &'static [&'static str], default: usize) -> Item {
    item(key, title, Control::Group(options, default))
}

fn choice(key: &'static str, title: &'static str, options: &'static [&'static str], default: usize) -> Item {
    item(key, title, Control::Choice(options, default))
}

fn slider(key: &'static str, title: &'static str, min: f32, max: f32, step: f32, default: f32, fmt: Fmt) -> Item {
    item(key, title, Control::Slider { min, max, step, default, fmt })
}

fn button(title: &'static str, label: &'static str, style: i32, command: &'static str) -> Item {
    item("", title, Control::Button { label, style, command })
}

fn tiles(key: &'static str, kind: i32, labels: &'static [&'static str], default: usize) -> Item {
    item(key, "", Control::Tiles(kind, labels, default))
}

fn keys(title: &'static str, combo: &'static [&'static str]) -> Item {
    item("", title, Control::Keys(combo))
}

fn listed(key: &'static str, icon: &'static str, title: &'static str, on: bool) -> Item {
    Item { key, title, sub: "", icon, control: Control::Switch(on) }
}

fn section(title: &'static str, items: Vec<Item>) -> Section {
    Section { title, items }
}

pub const LOOKS: &[&str] = &["Ember", "Ultraviolet", "Acid", "Mono", "Rose", "Deep Sea", "Ice", "Paper"];
pub const START_PAGES: &[&str] = &["Главная", "Поиск", "Лайки", "Плейлисты", "Недавнее"];

/// Number of categories (the hub tiles, in order).
pub const CATEGORIES: usize = 15;

/// Category names, as on the hub tiles (settings.slint, Cats).
pub const CATEGORY_NAMES: [&str; CATEGORIES] = [
    "Образы",
    "Цвет и тема",
    "Форма и плотность",
    "Типографика",
    "Волна",
    "Панель плеера",
    "Плеер на весь экран",
    "Движение",
    "Звук",
    "Воспроизведение",
    "Главная и контент",
    "Навигация и окно",
    "Горячие клавиши",
    "Данные и ключ",
    "О приложении",
];

/// Search results: (category, section, item) of every item whose title, description or
/// section title contains `query` (case-insensitive).
pub fn search(query: &str) -> Vec<(usize, usize, usize)> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for (ci, sections) in schema().iter().enumerate() {
        for (si, section) in sections.iter().enumerate() {
            for (ri, item) in section.items.iter().enumerate() {
                let found = [item.title, item.sub, section.title]
                    .iter()
                    .any(|text| text.to_lowercase().contains(&query));
                if found {
                    hits.push((ci, si, ri));
                }
            }
        }
    }
    hits
}

/// The sections of category `index` (looks, color, shape, type, wave, dock, full, motion,
/// sound, play, content, window, keys, data, about). Only what the client applies is
/// listed; more comes with the features behind it.
pub fn category(index: usize) -> Vec<Section> {
    match index {
        0 => vec![
            section("", vec![tiles("look", tiles::LOOKS, LOOKS, 0)]),
            section(
                "Автоматически",
                vec![
                    switch("look.by-time", "Менять по времени суток", false),
                    choice("look.day", "Днём (7:00–20:00)", LOOKS, 7),
                    choice("look.night", "Ночью", LOOKS, 0),
                    switch("look.random", "Случайный при запуске", false),
                ],
            ),
        ],
        1 => vec![
            section(
                "Тема",
                vec![
                    group("theme.mode", "Режим", &["Тёмная", "Светлая", "AMOLED"], 0),
                    group("theme.contrast", "Контраст", &["Обычный", "Средний", "Высокий"], 0),
                ],
            ),
            section("Акцент", vec![item("accent", "", Control::Seeds(0))]),
            section(
                "Схема",
                vec![tiles("scheme", tiles::SCHEMES, &["Вибрантная", "Tonal Spot", "Expressive", "Fidelity", "Mono"], 0)],
            ),
            section(
                "Поверхности",
                vec![
                    slider("surface.warmth", "Тёплый оттенок фона", 0.0, 100.0, 5.0, 35.0, Fmt::Percent),
                    slider("surface.contrast", "Разница между панелями", 0.0, 100.0, 5.0, 50.0, Fmt::Percent),
                    switch("surface.posters", "Плоскости-плакаты", true),
                ],
            ),
        ],
        2 => vec![
            section(
                "Морфинг",
                vec![
                    switch("morph", "Морфинг форм", true),
                    switch("spin", "Вращать играющую обложку", true),
                    slider("spin.period", "Один оборот за", 5.0, 60.0, 1.0, 20.0, Fmt::Seconds),
                ],
            ),
            section(
                "Плотность",
                vec![
                    tiles("density", tiles::DENSITY, &["Компактно", "Стандартно", "Просторно"], 1),
                    slider("carousel-size", "Размер обложек в карусели", 160.0, 240.0, 8.0, 192.0, Fmt::Px),
                    switch("wide-first", "Широкая первая карточка", true),
                    group("scrollbar", "Полоса прокрутки", &["Скрыта", "Авто", "Всегда"], 1),
                ],
            ),
        ],
        3 => vec![
            section("Заголовки", vec![tiles("font.display", tiles::FONTS, &["Unbounded", "Google Sans"], 0)]),
            section(
                "Размер",
                vec![
                    slider("text-size", "Размер текста", 85.0, 130.0, 5.0, 100.0, Fmt::Percent),
                    slider("head-size", "Размер заголовков", 44.0, 80.0, 2.0, 64.0, Fmt::Px),
                    choice("head-weight", "Насыщенность заголовков", &["SemiBold", "Bold", "ExtraBold", "Black"], 3),
                ],
            ),
        ],
        4 => vec![
            section(
                "Стиль",
                vec![tiles(
                    "wave.style",
                    tiles::WAVES,
                    &["Столбики", "Тонкие линии", "От основания", "Точки", "Контур", "Волна M3E"],
                    0,
                )],
            ),
            section(
                "Размер",
                vec![
                    slider("wave.bar", "Ширина столбика", 1.0, 6.0, 1.0, 3.0, Fmt::Px),
                    slider("wave.gap", "Промежуток", 1.0, 5.0, 1.0, 2.0, Fmt::Px),
                    slider("wave.dock-h", "Высота в панели плеера", 24.0, 56.0, 4.0, 44.0, Fmt::Px),
                    slider("wave.page-h", "Высота на странице трека", 72.0, 160.0, 8.0, 112.0, Fmt::Px),
                    group("wave.caps", "Концы", &["Прямые", "Скруглённые"], 1),
                ],
            ),
            section(
                "Цвет",
                vec![
                    item("wave.color", "Сыгранная часть", Control::Swatches(0)),
                    slider("wave.rest", "Яркость несыгранной части", 10.0, 60.0, 5.0, 30.0, Fmt::Percent),
                ],
            ),
            section(
                "Показывать",
                vec![
                    switch("wave.avatars", "Аватары комментаторов", true),
                    switch("wave.live", "Живой комментарий над волной", true),
                    switch("wave.hover", "Подсветка при наведении", true),
                ],
            ),
        ],
        5 => vec![
            section(
                "Расположение",
                vec![
                    tiles("dock.pos", tiles::DOCK_POS, &["Снизу", "Сверху", "Плавающая"], 0),
                    switch("dock.idle", "Показывать, когда ничего не играет", true),
                ],
            ),
            section(
                "Вид",
                vec![
                    group("dock.shape", "Форма", &["Пилюля", "Скруглённая", "Плоская"], 0),
                    group("dock.color", "Цвет", &["Поверхность", "Тональный"], 0),
                    slider("dock.height", "Высота", 72.0, 96.0, 4.0, 84.0, Fmt::Px),
                ],
            ),
            section(
                "Кнопка воспроизведения",
                vec![tiles("play.shape", tiles::PLAY_SHAPES, &["Cookie 12", "Цветок", "Солнце", "Сквиркл", "Круг"], 0)],
            ),
            section(
                "Кнопки",
                vec![
                    listed("dock.like", "heart", "Лайк", true),
                    listed("dock.shuffle", "shuffle", "Перемешать", true),
                    listed("dock.repeat", "repeat", "Повтор", true),
                    listed("dock.time", "clock", "Время трека", true),
                    listed("dock.volume", "volume", "Громкость", true),
                    listed("dock.queue", "queue", "Очередь", true),
                    listed("dock.expand", "expand", "На весь экран", true),
                ],
            ),
            section("Громкость", vec![switch("volume.wheel", "Колесо мыши меняет громкость", true)]),
        ],
        6 => vec![
            section(
                "Фон",
                vec![
                    tiles("full.bg", tiles::BACKDROPS, &["Размытая обложка", "Тональный", "Градиент", "Чистый"], 0),
                    slider("full.dim", "Затемнение", 20.0, 100.0, 5.0, 60.0, Fmt::Percent),
                ],
            ),
            section(
                "Обложка",
                vec![
                    switch("full.ring", "Кольцо прогресса", true),
                    group("full.spin", "Вращение", &["Выкл.", "Медленно", "Быстро"], 1),
                    group("full.layout", "Раскладка", &["Обе части", "Обложка", "Текст"], 0),
                ],
            ),
            section(
                "Текст песни",
                vec![
                    group("lyrics.align", "Выравнивание", &["Слева", "По центру"], 0),
                    slider("lyrics.size", "Размер", 28.0, 64.0, 2.0, 44.0, Fmt::Px),
                    slider("lyrics.other", "Размер других строк", 20.0, 44.0, 2.0, 32.0, Fmt::Px),
                    slider("lyrics.past", "Яркость прошедших строк", 10.0, 80.0, 5.0, 30.0, Fmt::Percent),
                    switch("lyrics.scroll", "Автопрокрутка", true),
                    switch("lyrics.seek", "Клик по строке перематывает", true),
                    switch("lyrics.dots", "Точки в проигрышах", true),
                ],
            ),
            section("Ещё", vec![switch("full.next", "Показывать следующий трек", true)]),
        ],
        7 => vec![
            section(
                "Переходы",
                vec![
                    group("motion.page", "Смена страниц", &["Сдвиг", "Проявление", "Нет"], 1),
                    switch("motion.row-hover", "Подсветка строк при наведении", true),
                    slider("motion.amp", "Амплитуда волны прогресса", 0.0, 6.0, 1.0, 3.0, Fmt::Px),
                ],
            ),
            section(
                "Взрыв лайка",
                vec![
                    tiles("burst", tiles::BURSTS, &["Сердца", "Искры", "Конфетти", "Ничего"], 0),
                    slider("burst.count", "Количество частиц", 4.0, 30.0, 1.0, 12.0, Fmt::Count),
                ],
            ),
        ],
        8 => vec![section(
            "Скорость",
            vec![Item {
                key: "speed",
                title: "Скорость воспроизведения",
                sub: "Меняет и высоту звука, как на пластинке",
                icon: "",
                control: Control::Slider { min: 0.5, max: 2.0, step: 0.05, default: 1.0, fmt: Fmt::Times },
            }],
        )],
        9 => vec![
            section(
                "Очередь",
                vec![
                    switch("autoplay", "Автовоспроизведение похожих в конце", true),
                    choice("click", "Клик по треку", &["Играть весь список", "Только этот трек"], 0),
                ],
            ),
            section(
                "Перемотка",
                vec![
                    slider("seek.step", "Шаг перемотки стрелками", 1.0, 30.0, 1.0, 5.0, Fmt::Seconds),
                    slider("back.restart", "«Назад» начинает трек сначала после", 0.0, 10.0, 1.0, 3.0, Fmt::Seconds),
                    slider("volume.step", "Шаг громкости", 1.0, 20.0, 1.0, 5.0, Fmt::Percent),
                ],
            ),
            section(
                "Запуск и загрузка",
                vec![
                    switch("remember-volume", "Запоминать громкость", true),
                    switch("prefetch", "Предзагрузка следующего трека", true),
                    switch("history", "Записывать в историю", true),
                ],
            ),
        ],
        10 => vec![
            section("Жанры", vec![item("genres", "", Control::Genres)]),
            section(
                "Главная",
                vec![
                    group("home.top", "Блок вверху", &["Плакат", "Скрыть"], 0),
                    switch("home.tiles", "Плитки радио и лайков", true),
                ],
            ),
            section(
                "Страница трека",
                vec![
                    group("track.comments", "Комментарии", &["Показывать", "Скрыть"], 0),
                    switch("track.related", "Похожие треки", true),
                    switch("track.likers", "Кто лайкнул", true),
                ],
            ),
        ],
        11 => vec![
            section("Старт", vec![choice("start.page", "Открывать при запуске", START_PAGES, 0)]),
            section(
                "Уведомления",
                vec![
                    switch("snackbars", "Снэкбары", true),
                    slider("snack.time", "Длительность снэкбара", 1.0, 8.0, 0.2, 2.6, Fmt::Seconds),
                ],
            ),
            section("Мышь", vec![switch("mouse.back", "Боковая кнопка мыши «назад»", true)]),
        ],
        12 => vec![
            section(
                "Плеер",
                vec![
                    keys("Пауза и воспроизведение", &["Пробел"]),
                    keys("Следующий трек", &["Ctrl", "→"]),
                    keys("Предыдущий трек", &["Ctrl", "←"]),
                    keys("Вперёд на шаг перемотки", &["→"]),
                    keys("Назад на шаг перемотки", &["←"]),
                    keys("Громче", &["↑"]),
                    keys("Тише", &["↓"]),
                    keys("Перемешать", &["S"]),
                    keys("Повтор", &["R"]),
                ],
            ),
            section(
                "Интерфейс",
                vec![
                    keys("Лайк", &["L"]),
                    keys("Очередь", &["Q"]),
                    keys("Поиск", &["Ctrl", "K"]),
                    keys("Плеер на весь экран", &["F"]),
                    keys("Закрыть плеер или диалог", &["Esc"]),
                ],
            ),
        ],
        13 => vec![
            section(
                "Аккаунт SoundCloud (OAuth / Go+)",
                vec![
                    Item {
                        key: "oauth-account",
                        title: "Вход в аккаунт",
                        sub: "Вход без API-ключа приложения для треков Go+ и лайков",
                        icon: "",
                        control: Control::Button {
                            label: "Войти из браузера",
                            style: 2,
                            command: "oauth-import-browser",
                        },
                    },
                    Item {
                        key: "oauth-paste",
                        title: "Вставить OAuth токен",
                        sub: "Вставить токен из буфера обмена или консоли браузера",
                        icon: "",
                        control: Control::Button {
                            label: "Вставить",
                            style: 1,
                            command: "oauth-paste",
                        },
                    },
                    Item {
                        key: "oauth-open",
                        title: "Сайт SoundCloud",
                        sub: "Открыть страницу входа soundcloud.com в браузере",
                        icon: "",
                        control: Control::Button {
                            label: "Открыть",
                            style: 0,
                            command: "oauth-open",
                        },
                    },
                    Item {
                        key: "oauth-import-likes",
                        title: "Импорт избранного (Лайки)",
                        sub: "Загрузить все лайкнутые треки из аккаунта SoundCloud в локальную библиотеку",
                        icon: "",
                        control: Control::Button {
                            label: "Импортировать",
                            style: 2,
                            command: "oauth-import-likes",
                        },
                    },
                    Item {
                        key: "oauth-test-impersonate",
                        title: "Проверка создания плейлиста",
                        sub: "Проверка создания плейлиста в облаке без использования браузерного движка",
                        icon: "",
                        control: Control::Button {
                            label: "Проверить плейлист",
                            style: 1,
                            command: "oauth-test-impersonate",
                        },
                    },
                ],
            ),
            section(
                "Ключ доступа",
                vec![Item {
                    key: "",
                    title: "Ключ доступа",
                    sub: "Нужен для поиска и стриминга, берётся из веб-версии",
                    icon: "",
                    control: Control::Button { label: "Обновить", style: 0, command: "refresh-key" },
                }],
            ),
            section("Кэш", vec![button("Обложки и аватары в памяти", "Очистить", 1, "clear-images")]),
            section(
                "Библиотека",
                vec![
                    button("Папка с данными", "Открыть", 1, "open-data"),
                    button("История прослушивания", "Очистить", 1, "clear-history"),
                    button("Выбор места для лайков", "Сбросить", 1, "reset-like-target"),
                ],
            ),
        ],
        _ => vec![
            section("", vec![item("", "", Control::About)]),
            section(
                "Библиотеки",
                vec![
                    item("", "Slint", Control::Info("1.18")),
                    item("", "Symphonia", Control::Info("0.6")),
                    item("", "rodio", Control::Info("0.19")),
                    item("", "material-colors", Control::Info("0.5")),
                ],
            ),
            section("Сброс", vec![button("Вернуть настройки по умолчанию", "Сбросить всё", 1, "reset")]),
        ],
    }
}

/// Every category's sections, built once.
pub fn schema() -> &'static [Vec<Section>] {
    static SCHEMA: std::sync::OnceLock<Vec<Vec<Section>>> = std::sync::OnceLock::new();
    SCHEMA.get_or_init(|| (0..CATEGORIES).map(category).collect())
}

/// The item behind `key` (in any category), for its default and limits.
pub fn find(key: &str) -> Option<&'static Item> {
    schema().iter().flatten().flat_map(|section| &section.items).find(|item| item.key == key)
}

pub fn format(value: f32, fmt: Fmt) -> String {
    let trim = |v: f32| {
        let text = format!("{v:.1}");
        text.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
    };
    match fmt {
        Fmt::Percent => format!("{} %", value.round()),
        Fmt::Px => format!("{} px", value.round()),
        Fmt::Seconds => format!("{} с", trim(value)),
        Fmt::Times => format!("{}×", trim((value * 100.0).round() / 100.0)),
        Fmt::Count => format!("{}", value.round()),
    }
}

#[derive(Default)]
pub struct Settings {
    values: Map<String, Value>,
}

impl Settings {
    pub fn load() -> Self {
        let values = path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str::<Map<String, Value>>(&text).ok())
            .unwrap_or_default();
        Self { values }
    }

    pub fn save(&self) -> Result<()> {
        let path = path().ok_or_else(|| anyhow!("не удалось определить папку данных"))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).context("создание папки данных")?;
        }
        let temp = path.with_extension("json.tmp");
        fs::write(&temp, serde_json::to_string_pretty(&self.values)?).context("запись настроек")?;
        fs::rename(&temp, &path).context("сохранение настроек")?;
        Ok(())
    }

    pub fn reset(&mut self) {
        self.values.clear();
    }

    pub fn flag(&self, key: &str) -> bool {
        self.values.get(key).and_then(Value::as_bool).unwrap_or_else(|| match find(key).map(|item| &item.control) {
            Some(Control::Switch(on)) => *on,
            _ => false,
        })
    }

    pub fn index(&self, key: &str) -> usize {
        self.values.get(key).and_then(Value::as_u64).map(|v| v as usize).unwrap_or_else(|| {
            match find(key).map(|item| &item.control) {
                Some(Control::Group(_, d) | Control::Choice(_, d) | Control::Tiles(_, _, d)) => *d,
                Some(Control::Seeds(d) | Control::Swatches(d)) => *d,
                _ => 0,
            }
        })
    }

    pub fn number(&self, key: &str) -> f32 {
        self.values.get(key).and_then(Value::as_f64).map(|v| v as f32).unwrap_or_else(|| {
            match find(key).map(|item| &item.control) {
                Some(Control::Slider { default, .. }) => *default,
                _ => 0.0,
            }
        })
    }

    pub fn set(&mut self, key: &str, value: Value) {
        self.values.insert(key.to_string(), value);
    }

    pub fn toggle(&mut self, key: &str) -> bool {
        let on = !self.flag(key);
        self.set(key, Value::Bool(on));
        on
    }

    /// Sets a slider from a 0..1 position, snapped to its step.
    pub fn slide(&mut self, key: &str, fraction: f32) {
        if let Some(&Control::Slider { min, max, step, default, .. }) = find(key).map(|item| &item.control) {
            let raw = min + (max - min) * fraction.clamp(0.0, 1.0);
            let mut snapped = ((raw - min) / step).round() * step + min;
            if (snapped - default).abs() < step * 0.75 {
                snapped = default;
            }
            let value = (snapped.clamp(min, max) * 1000.0).round() / 1000.0;
            self.set(key, Value::from(value as f64));
        }
    }

}

fn path() -> Option<PathBuf> {
    Some(client_id::app_dir()?.join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_come_from_the_schema() {
        let settings = Settings::default();
        assert!(settings.flag("autoplay"));
        assert_eq!(settings.index("density"), 1);
        assert_eq!(settings.number("wave.bar"), 3.0);
    }

    #[test]
    fn sliders_snap_to_their_step() {
        let mut settings = Settings::default();
        settings.slide("wave.bar", 0.52);
        assert_eq!(settings.number("wave.bar"), 4.0);
        settings.slide("speed", 0.0);
        assert_eq!(settings.number("speed"), 0.5);
    }

    #[test]
    fn every_key_is_unique() {
        let mut seen = std::collections::HashSet::new();
        for item in schema().iter().flatten().flat_map(|section| &section.items) {
            if !item.key.is_empty() {
                assert!(seen.insert(item.key), "duplicate key {}", item.key);
            }
        }
    }

    #[test]
    fn formats_read_naturally() {
        assert_eq!(format(2.6, Fmt::Seconds), "2,6 с");
        assert_eq!(format(1.0, Fmt::Times), "1×");
        assert_eq!(format(30.0, Fmt::Percent), "30 %");
    }
}
