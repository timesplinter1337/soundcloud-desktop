//! Color schemes pushed into the Slint `Theme` global. Ember, Paper (light), Ultraviolet
//! and Acid are the hand-tuned schemes of the design (design/src/01-core.js); Mono,
//! Rose, Deep Sea and Ice are built from their preview colors (07-settings.js, LOOKS).
//! On top of a look go the theme mode (dark, light, AMOLED) and an accent color.

use slint::{Color, ComponentHandle};

use crate::{AppWindow, Theme};

fn hex(rgb: u32) -> Color {
    Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color::from_rgb_u8(channel(a.red(), b.red()), channel(a.green(), b.green()), channel(a.blue(), b.blue()))
}

fn luminance(c: Color) -> f32 {
    (0.299 * c.red() as f32 + 0.587 * c.green() as f32 + 0.114 * c.blue() as f32) / 255.0
}

/// One scheme, in token order.
#[derive(Clone, Copy)]
struct Palette {
    primary: Color,
    on_primary: Color,
    primary_container: Color,
    on_primary_container: Color,
    primary_text: Color,
    secondary: Color,
    on_secondary: Color,
    secondary_container: Color,
    on_secondary_container: Color,
    tertiary: Color,
    on_tertiary: Color,
    tertiary_container: Color,
    on_tertiary_container: Color,
    surface: Color,
    surface_dim: Color,
    surface_bright: Color,
    lowest: Color,
    low: Color,
    container: Color,
    high: Color,
    highest: Color,
    on_surface: Color,
    on_surface_variant: Color,
    outline: Color,
    outline_variant: Color,
    inverse_surface: Color,
    inverse_on_surface: Color,
    inverse_primary: Color,
    light: bool,
}

fn palette(c: [u32; 28], light: bool) -> Palette {
    let h = c.map(hex);
    Palette {
        primary: h[0],
        on_primary: h[1],
        primary_container: h[2],
        on_primary_container: h[3],
        primary_text: h[4],
        secondary: h[5],
        on_secondary: h[6],
        secondary_container: h[7],
        on_secondary_container: h[8],
        tertiary: h[9],
        on_tertiary: h[10],
        tertiary_container: h[11],
        on_tertiary_container: h[12],
        surface: h[13],
        surface_dim: h[14],
        surface_bright: h[15],
        lowest: h[16],
        low: h[17],
        container: h[18],
        high: h[19],
        highest: h[20],
        on_surface: h[21],
        on_surface_variant: h[22],
        outline: h[23],
        outline_variant: h[24],
        inverse_surface: h[25],
        inverse_on_surface: h[26],
        inverse_primary: h[27],
        light,
    }
}

fn ember() -> Palette {
    palette(
        [
            0xFF6A2A, 0x1F0800, 0x7C2B00, 0xFFDBCF, 0xFFB59B, 0xFFB59B, 0x4A1B08, 0x452A20, 0xFFDBCF, 0xC4B5FF,
            0x25156B, 0x43359A, 0xE6DEFF, 0x14100E, 0x0E0B09, 0x3D3531, 0x0B0807, 0x1A1512, 0x211B18, 0x2B2421,
            0x362E2A, 0xF6EBE5, 0xCFC0B8, 0x978A83, 0x4A403B, 0xF6EBE5, 0x2F2825, 0xA83A00,
        ],
        false,
    )
}

fn paper() -> Palette {
    palette(
        [
            0xE2500F, 0xFFFFFF, 0xFFB59B, 0x3A0E00, 0xA83A00, 0x8C4E36, 0xFFFFFF, 0xFFDBCF, 0x3A0E00, 0x5B4BC4,
            0xFFFFFF, 0xE6DEFF, 0x1A0F5C, 0xFFF8F5, 0xE8D7CF, 0xFFF8F5, 0xEFE3DC, 0xFFF1EB, 0xFCEAE3, 0xF6E4DC,
            0xF0DED6, 0x231A16, 0x53433D, 0x85736C, 0xD8C2BA, 0x382E2A, 0xFFEDE7, 0xFFB59B,
        ],
        true,
    )
}

fn violet() -> Palette {
    palette(
        [
            0xB8A4FF, 0x1E0F66, 0x43359A, 0xE6DEFF, 0xD6CBFF, 0xFF8FC7, 0x4A0029, 0x3A2C63, 0xE6DEFF, 0xFF8FC7,
            0x4A0029, 0x6E1248, 0xFFD8EA, 0x120E20, 0x0D0A18, 0x3A3454, 0x0A0714, 0x191428, 0x201A33, 0x2A2340,
            0x352D4F, 0xEFEAFF, 0xC5BEDB, 0x8F88A6, 0x453E5E, 0xEFEAFF, 0x2A2340, 0x5B4BC4,
        ],
        false,
    )
}

fn acid() -> Palette {
    palette(
        [
            0xD4F54A, 0x1B2300, 0x3A4700, 0xE4FF8A, 0xE4FF8A, 0x31E0A0, 0x00382A, 0x22402F, 0xC8F5D8, 0x31E0A0,
            0x00382A, 0x005139, 0x9CF7D2, 0x0D120A, 0x090D07, 0x33392C, 0x070A05, 0x141A10, 0x1A2115, 0x232B1D,
            0x2D3526, 0xEDF3E2, 0xC2CAB4, 0x8B947F, 0x3F4737, 0xEDF3E2, 0x232B1D, 0x4E6300,
        ],
        false,
    )
}

/// A dark scheme from a look's preview colors: background, surface, raised surface,
/// accent, ink on the accent, text and divider.
fn derived(low: u32, surface: u32, high: u32, accent: u32, on: u32, text: u32, divider: u32) -> Palette {
    let (low, surface, high, accent, on, text, divider) =
        (hex(low), hex(surface), hex(high), hex(accent), hex(on), hex(text), hex(divider));
    let white = hex(0xFFFFFF);
    let mut p = ember();
    p.primary = accent;
    p.on_primary = on;
    p.primary_container = mix(accent, surface, 0.62);
    p.on_primary_container = mix(accent, white, 0.75);
    p.primary_text = mix(accent, white, 0.35);
    p.secondary = mix(accent, white, 0.35);
    p.on_secondary = mix(accent, low, 0.8);
    p.secondary_container = mix(accent, high, 0.78);
    p.on_secondary_container = mix(accent, white, 0.75);
    p.surface = surface;
    p.surface_dim = mix(surface, low, 0.5);
    p.surface_bright = mix(high, text, 0.12);
    p.lowest = low;
    p.low = mix(surface, high, 0.25);
    p.container = mix(surface, high, 0.5);
    p.high = high;
    p.highest = mix(high, text, 0.06);
    p.on_surface = text;
    p.on_surface_variant = mix(text, surface, 0.2);
    p.outline = mix(divider, text, 0.4);
    p.outline_variant = divider;
    p.inverse_surface = text;
    p.inverse_on_surface = mix(surface, high, 0.5);
    p.inverse_primary = mix(accent, low, 0.4);
    p
}

fn look(index: usize) -> Palette {
    match index {
        1 => violet(),
        2 => acid(),
        3 => derived(0x000000, 0x0C0C0C, 0x262626, 0xF2F2F2, 0x0C0C0C, 0xF2F2F2, 0x404040),
        4 => derived(0x12060D, 0x1C0B15, 0x3A1B2C, 0xFF8FC7, 0x4A0029, 0xFFE8F2, 0x5C3448),
        5 => derived(0x03100F, 0x081A18, 0x17302D, 0x31E0A0, 0x00382A, 0xE2F7F0, 0x2D4A45),
        6 => derived(0x050B1A, 0x0B1430, 0x1E2A50, 0x7FD8F5, 0x00303F, 0xE8F4FF, 0x35426B),
        7 => paper(),
        _ => ember(),
    }
}

/// Accent seeds of the color screen; 0 keeps the look's own accent.
pub const SEEDS: [u32; 8] = [0, 0xFF8FC7, 0xC4B5FF, 0x7FD8F5, 0xD4F54A, 0x31E0A0, 0xFFD166, 0xE8E8E8];

fn with_accent(mut p: Palette, seed: u32) -> Palette {
    let accent = hex(seed);
    let (white, black) = (hex(0xFFFFFF), hex(0x000000));
    if p.light {
        // Light surfaces need a deeper accent to keep contrast.
        let deep = if luminance(accent) > 0.45 { mix(accent, black, 0.45) } else { accent };
        p.primary = deep;
        p.on_primary = white;
        p.primary_container = mix(accent, white, 0.6);
        p.on_primary_container = mix(accent, black, 0.75);
        p.primary_text = mix(accent, black, 0.5);
        p.inverse_primary = mix(accent, white, 0.4);
    } else {
        p.primary = accent;
        p.on_primary = mix(accent, black, 0.85);
        p.primary_container = mix(accent, p.surface, 0.62);
        p.on_primary_container = mix(accent, white, 0.75);
        p.primary_text = mix(accent, white, 0.35);
        p.inverse_primary = mix(accent, black, 0.45);
    }
    p
}

/// Light surfaces under a dark look's accent.
fn lighten(p: Palette) -> Palette {
    let mut light = paper();
    light.tertiary = p.tertiary;
    light.tertiary_container = mix(p.tertiary, hex(0xFFFFFF), 0.6);
    light.on_tertiary_container = mix(p.tertiary, hex(0x000000), 0.75);
    with_accent(light, {
        let c = p.primary;
        ((c.red() as u32) << 16) | ((c.green() as u32) << 8) | c.blue() as u32
    })
}

/// Pitch-black surfaces for OLED screens.
fn amoled(mut p: Palette) -> Palette {
    let black = hex(0x000000);
    p.lowest = black;
    p.surface = black;
    p.surface_dim = black;
    p.low = mix(p.low, black, 0.6);
    p.container = mix(p.container, black, 0.5);
    p.high = mix(p.high, black, 0.4);
    p.highest = mix(p.highest, black, 0.3);
    p
}

/// What the color settings ask for.
pub struct Options {
    pub look: usize,
    /// 0 dark, 1 light, 2 AMOLED.
    pub mode: usize,
    /// Index into SEEDS; 0 keeps the look's accent.
    pub accent: usize,
    /// 0 vibrant, 1 tonal spot, 2 expressive, 3 fidelity, 4 mono.
    pub scheme: usize,
    /// 0 normal, 1 medium, 2 high.
    pub contrast: usize,
    /// Warm tint of the surfaces, 0..100 (35 is the look as designed).
    pub warmth: f32,
    /// Spread between the surface levels, 0..100 (50 is the look as designed).
    pub spread: f32,
    /// Lime, pink and sky planes; off turns them into tonal surfaces.
    pub posters: bool,
}

fn gray(c: Color) -> Color {
    let l = (luminance(c) * 255.0).round() as u8;
    Color::from_rgb_u8(l, l, l)
}

fn with_scheme(mut p: Palette, scheme: usize) -> Palette {
    let (white, black) = (hex(0xFFFFFF), hex(0x000000));
    match scheme {
        // Tonal spot: a calmer, less saturated accent.
        1 => {
            p.primary = mix(p.primary, gray(p.primary), 0.45);
            p.primary_container = mix(p.primary_container, gray(p.primary_container), 0.45);
            p.primary_text = mix(p.primary_text, gray(p.primary_text), 0.45);
            p.secondary_container = mix(p.secondary_container, gray(p.secondary_container), 0.5);
            p.tertiary = mix(p.tertiary, gray(p.tertiary), 0.45);
            p.tertiary_container = mix(p.tertiary_container, gray(p.tertiary_container), 0.45);
        }
        // Expressive: sky as the third color, tonal surfaces tinted with it.
        2 => {
            let sky = hex(if p.light { 0x0B6A8A } else { 0x7FD8F5 });
            p.tertiary = sky;
            p.on_tertiary = if p.light { white } else { hex(0x00303F) };
            p.tertiary_container = mix(sky, p.surface, 0.62);
            p.on_tertiary_container = mix(sky, if p.light { black } else { white }, 0.7);
            p.secondary_container = mix(sky, p.high, 0.75);
        }
        // Fidelity: containers keep the accent's full color.
        3 => {
            p.primary_container = mix(p.primary, black, 0.25);
            p.on_primary_container = p.on_primary;
            p.secondary_container = mix(p.primary, p.high, 0.55);
            p.on_secondary_container = if p.light { black } else { white };
        }
        // Mono: grays only.
        4 => {
            let ink = p.on_surface;
            p.primary = ink;
            p.on_primary = p.surface;
            p.primary_text = ink;
            p.primary_container = mix(ink, p.surface, 0.7);
            p.on_primary_container = ink;
            p.secondary = gray(p.secondary);
            p.secondary_container = gray(p.secondary_container);
            p.on_secondary_container = ink;
            p.tertiary = gray(p.tertiary);
            p.tertiary_container = gray(p.tertiary_container);
            p.on_tertiary_container = ink;
            p.inverse_primary = gray(p.inverse_primary);
        }
        _ => {}
    }
    p
}

fn with_contrast(mut p: Palette, contrast: usize) -> Palette {
    let t = match contrast {
        1 => 0.45,
        2 => 0.85,
        _ => return p,
    };
    p.on_surface_variant = mix(p.on_surface_variant, p.on_surface, t);
    p.outline = mix(p.outline, p.on_surface, t * 0.6);
    p.outline_variant = mix(p.outline_variant, p.on_surface, t * 0.3);
    p
}

fn with_surfaces(mut p: Palette, warmth: f32, spread: f32) -> Palette {
    // Below 35 the surfaces drain toward neutral gray, above it they take on the accent.
    let tint = |c: Color| {
        if warmth < 35.0 {
            mix(c, gray(c), (35.0 - warmth) / 35.0)
        } else {
            mix(c, p.primary, (warmth - 35.0) / 65.0 * 0.1)
        }
    };
    let base = tint(p.surface);
    let k = spread / 50.0;
    let level = |c: Color| mix(base, tint(c), k);
    p.lowest = level(p.lowest);
    p.low = level(p.low);
    p.container = level(p.container);
    p.high = level(p.high);
    p.highest = level(p.highest);
    p.surface_dim = level(p.surface_dim);
    p.surface_bright = level(p.surface_bright);
    p.surface = base;
    p
}

/// Applies the color settings.
pub fn apply(ui: &AppWindow, o: &Options) {
    let mut p = look(o.look);
    if o.accent > 0 && o.accent < SEEDS.len() {
        p = with_accent(p, SEEDS[o.accent]);
    }
    if !p.light {
        p = match o.mode {
            1 => lighten(p),
            2 => amoled(p),
            _ => p,
        };
    }
    p = with_scheme(p, o.scheme);
    p = with_surfaces(p, o.warmth, o.spread);
    p = with_contrast(p, o.contrast);
    let t = ui.global::<Theme>();
    t.set_primary(p.primary);
    t.set_on_primary(p.on_primary);
    t.set_primary_container(p.primary_container);
    t.set_on_primary_container(p.on_primary_container);
    t.set_primary_text(p.primary_text);
    t.set_secondary(p.secondary);
    t.set_on_secondary(p.on_secondary);
    t.set_secondary_container(p.secondary_container);
    t.set_on_secondary_container(p.on_secondary_container);
    t.set_tertiary(p.tertiary);
    t.set_on_tertiary(p.on_tertiary);
    t.set_tertiary_container(p.tertiary_container);
    t.set_on_tertiary_container(p.on_tertiary_container);
    t.set_surface(p.surface);
    t.set_surface_dim(p.surface_dim);
    t.set_surface_bright(p.surface_bright);
    t.set_surface_container_lowest(p.lowest);
    t.set_surface_container_low(p.low);
    t.set_surface_container(p.container);
    t.set_surface_container_high(p.high);
    t.set_surface_container_highest(p.highest);
    t.set_on_surface(p.on_surface);
    t.set_on_surface_variant(p.on_surface_variant);
    t.set_outline(p.outline);
    t.set_outline_variant(p.outline_variant);
    t.set_inverse_surface(p.inverse_surface);
    t.set_inverse_on_surface(p.inverse_on_surface);
    t.set_inverse_primary(p.inverse_primary);
    t.set_scrim(hex(0x000000));
    if p.light {
        t.set_error(hex(0xBA1A1A));
        t.set_on_error(hex(0xFFFFFF));
        t.set_error_container(hex(0xFFDAD6));
        t.set_on_error_container(hex(0x410002));
        t.set_lime(hex(0xC4E83A));
        t.set_lime_container(hex(0xD4F54A));
        t.set_pink(hex(0xF06BAE));
        t.set_on_pink(hex(0x3D0024));
        t.set_pink_container(hex(0xFFD8EA));
        t.set_sky(hex(0x55C2E8));
        t.set_sky_container(hex(0xBDE9FF));
    } else {
        t.set_error(hex(0xFFB4AB));
        t.set_on_error(hex(0x690005));
        t.set_error_container(hex(0x93000A));
        t.set_on_error_container(hex(0xFFDAD6));
        t.set_lime(hex(0xD4F54A));
        t.set_lime_container(hex(0x3A4700));
        t.set_pink(hex(0xFF8FC7));
        t.set_on_pink(hex(0x4A0029));
        t.set_pink_container(hex(0x6E1248));
        t.set_sky(hex(0x7FD8F5));
        t.set_sky_container(hex(0x0B4A60));
    }
    t.set_on_lime(hex(0x1B2300));
    t.set_on_sky(hex(0x00303F));
    if !o.posters {
        // Poster planes become tonal surfaces in the scheme's own colors.
        t.set_lime(p.secondary_container);
        t.set_on_lime(p.on_secondary_container);
        t.set_pink(p.tertiary_container);
        t.set_on_pink(p.on_tertiary_container);
        t.set_pink_container(mix(p.tertiary_container, p.surface, 0.4));
        t.set_sky(p.primary_container);
        t.set_on_sky(p.on_primary_container);
    }
}

/// Colors of the heart burst, from the same scheme.
pub fn burst_colors(ui: &AppWindow) -> [Color; 4] {
    let theme = ui.global::<Theme>();
    [theme.get_primary(), theme.get_pink(), theme.get_lime(), theme.get_tertiary()]
}
