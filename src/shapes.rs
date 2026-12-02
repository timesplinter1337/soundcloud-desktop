//! Outlines for the expressive shapes, as SVG path commands for Slint `Path`s: the
//! cookie and squircle artwork masks, the morphing loading indicator, the wavy
//! progress line and waveform bars.

use std::cell::RefCell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;
use std::rc::Rc;

use slint::SharedString;

/// (lobes, depth) pairs the loading indicator morphs through.
const LOADING_SHAPES: [(f32, f32); 4] = [(9.0, 0.18), (4.0, 0.3), (5.0, 0.12), (8.0, 0.22)];
const STEPS: usize = 96;

/// Waveform samples of track pages by key.
pub type Waveforms = Rc<RefCell<HashMap<i32, Vec<f32>>>>;

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Corner radius of artwork at rest, as a share of its half-size (M3 rounded corners:
/// 24 px on a 160 px cover).
const REST_CORNER: f32 = 0.3;

/// Radius at angle `a` of a square with half-size 1 and corners rounded by `corner`.
fn rounded_square(a: f32, corner: f32) -> f32 {
    let (u, v) = (a.cos().abs().max(1e-6), a.sin().abs().max(1e-6));
    let straight = 1.0 - corner;
    // The ray leaves through a flat edge…
    let to_side = (1.0 / u).min(1.0 / v);
    if (to_side * u).min(to_side * v) <= straight {
        return to_side;
    }
    // …or through the corner arc around (straight, straight).
    let along = straight * (u + v);
    along + (along * along - 2.0 * straight * straight + corner * corner).max(0.0).sqrt()
}

/// Radius of a scalloped "cookie": 1 at the lobe tips, `1 - depth` between them.
fn cookie_radius(a: f32, lobes: f32, depth: f32) -> f32 {
    1.0 - depth * (0.5 - 0.5 * (lobes * a).cos())
}

fn cubic_in_out(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Closed outline around (`center`, `center`) with radius `radius(angle)`, clockwise on
/// screen.
fn radial(out: &mut String, center: f32, radius: impl Fn(f32) -> f32) {
    radial_steps(out, center, radius, false);
}

/// `reverse` walks the outline counter-clockwise, so inside a clockwise outline it cuts
/// a hole whatever the fill rule.
fn radial_steps(out: &mut String, center: f32, radius: impl Fn(f32) -> f32, reverse: bool) {
    for i in 0..STEPS {
        let step = if reverse { STEPS - i } else { i };
        let a = step as f32 / STEPS as f32 * TAU;
        let r = radius(a);
        let command = if i == 0 { 'M' } else { 'L' };
        let _ = write!(out, "{command}{:.2} {:.2} ", center + r * a.cos(), center + r * a.sin());
    }
    out.push('Z');
}

pub fn cookie(size: f32, lobes: f32, depth: f32, rotation: f32) -> SharedString {
    let mut out = String::with_capacity(STEPS * 14);
    let half = size / 2.0;
    radial(&mut out, half, |a| half * cookie_radius(a - rotation, lobes, depth));
    out.into()
}

/// The square around the artwork with a rounded-square (morph 0) or rotating cookie
/// (morph 1) hole; filled in the backdrop color it masks the image to that shape. The
/// square reaches a pixel past the art so the image clip's soft edge stays covered.
pub fn mask(size: f32, morph: f32, rotation: f32, lobes: f32) -> SharedString {
    let mut out = String::with_capacity(STEPS * 14 + 32);
    let _ = write!(out, "M-1 -1 L{0:.1} -1 L{0:.1} {0:.1} L-1 {0:.1} Z ", size + 1.0);
    let half = size / 2.0;
    // The design's cookie-9 is 0.12 deep, cookie-12 0.1.
    let depth = if lobes >= 12.0 { 0.1 } else { 0.12 };
    let radius = |a: f32| half * mix(rounded_square(a, REST_CORNER), cookie_radius(a - rotation, lobes, depth), morph);
    radial_steps(&mut out, half, radius, true);
    out.into()
}

/// The square around a picture with a cookie hole (depth 0: a circle); painted in the
/// backdrop color it masks the picture to that shape.
pub fn cutout(size: f32, lobes: f32, depth: f32, rotation: f32) -> SharedString {
    let mut out = String::with_capacity(STEPS * 14 + 32);
    let _ = write!(out, "M-1 -1 L{0:.1} -1 L{0:.1} {0:.1} L-1 {0:.1} Z ", size + 1.0);
    let half = size / 2.0;
    radial_steps(&mut out, half, |a| half * cookie_radius(a - rotation, lobes, depth), true);
    out.into()
}

/// Filled outline between a rounded square (morph 0) and a cookie (morph 1).
pub fn blob(size: f32, morph: f32, rotation: f32, lobes: f32) -> SharedString {
    let mut out = String::with_capacity(STEPS * 14);
    let half = size / 2.0;
    // Past 1 the morph deepens the lobes instead: 2 is a 0.2-deep cookie (the sun).
    let depth = 0.1 * morph.max(1.0);
    let morph = morph.min(1.0);
    radial(&mut out, half, |a| {
        let r = mix(rounded_square(a, REST_CORNER), cookie_radius(a - rotation, lobes, depth), morph);
        half * r.clamp(0.0, 1.0)
    });
    out.into()
}

pub fn loader(size: f32, seconds: f32) -> SharedString {
    let step = seconds * 1.4;
    let index = step.floor().max(0.0) as usize;
    let t = cubic_in_out(step.fract());
    let (lobes_a, depth_a) = LOADING_SHAPES[index % LOADING_SHAPES.len()];
    let (lobes_b, depth_b) = LOADING_SHAPES[(index + 1) % LOADING_SHAPES.len()];
    let rotation = seconds * 2.2 + t * PI / 2.0;
    let half = size / 2.0;
    let mut out = String::with_capacity(STEPS * 14);
    radial(&mut out, half, |a| {
        let a = a - rotation;
        half * mix(cookie_radius(a, lobes_a, depth_a), cookie_radius(a, lobes_b, depth_b), t)
    });
    out.into()
}

pub fn wave(length: f32, height: f32, amplitude: f32, phase: f32) -> SharedString {
    const WAVELENGTH: f32 = 36.0;
    let y = height / 2.0;
    let steps = (length / 2.0).ceil().max(1.0) as usize;
    let mut out = String::with_capacity(steps * 14);
    for i in 0..=steps {
        let x = length * i as f32 / steps as f32;
        let offset = amplitude * (x / WAVELENGTH * TAU - phase).sin();
        let command = if i == 0 { 'M' } else { 'L' };
        // The round caps stick out by half the stroke; keep the start inside.
        let _ = write!(out, "{command}{:.2} {:.2} ", x.max(2.0), y + offset);
    }
    out.into()
}

/// Circular wavy progress (the full-window player's ring), clockwise from 12 o'clock:
/// the played arc waves `lobes` times around the circle, the rest is a plain arc after a
/// small gap. `rest` picks which part to draw. Coordinates span `size`; the stroke
/// (`weight`) and the wave (`amp`) stay inside.
pub fn ring(size: f32, frac: f32, weight: f32, amp: f32, lobes: f32, phase: f32, rest: bool) -> SharedString {
    let radius = size / 2.0 - weight - amp;
    let center = size / 2.0;
    let top = -PI / 2.0;
    let end = top + frac.clamp(0.0, 1.0) * TAU;
    let (from, to, wave) = if rest { (end + 0.1, top + TAU - 0.1, false) } else { (top, end, true) };
    let mut out = String::new();
    if to <= from {
        return out.into();
    }
    let steps = (((to - from) / TAU) * 240.0).round().max(8.0) as usize;
    for i in 0..=steps {
        let a = from + (to - from) * i as f32 / steps as f32;
        let r = radius + if wave { amp * (lobes * a - phase).sin() } else { 0.0 };
        let command = if i == 0 { 'M' } else { 'L' };
        let _ = write!(out, "{command}{:.2} {:.2} ", center + a.cos() * r, center + a.sin() * r);
    }
    out.into()
}

/// The waveform for strokes `bar` wide, `gap` apart, in a style of the settings: 0 bars
/// around the middle (thin lines are the same at a smaller width), 2 bars from the
/// baseline, 3 dots at the peaks, 4 an outline through the peaks, 5 the M3E wave. Unknown
/// samples draw a flat placeholder so the layout doesn't jump while loading.
pub fn waveform(samples: Option<&Vec<f32>>, width: f32, height: f32, bar: f32, gap: f32, style: i32) -> SharedString {
    let (bar, gap) = (bar.max(1.0), gap.max(0.0));
    let count = ((width + gap) / (bar + gap)).floor().max(1.0) as usize;
    let mut out = String::with_capacity(count * 24);
    let center = height / 2.0;
    let peak = |i: usize| match samples {
        Some(samples) if !samples.is_empty() => {
            let from = i * samples.len() / count;
            let to = ((i + 1) * samples.len() / count).max(from + 1).min(samples.len());
            // The mean, not the peak: the loudest sample of every bucket flattens the wave.
            let bucket = &samples[from..to];
            (bucket.iter().sum::<f32>() / bucket.len() as f32).max(0.05)
        }
        _ => 0.12,
    };
    match style {
        4 => {
            for i in 0..count {
                let x = i as f32 * (bar + gap) + bar / 2.0;
                let y = center - (peak(i) * height / 2.0 - bar / 2.0).max(0.0);
                let command = if i == 0 { 'M' } else { 'L' };
                let _ = write!(out, "{command}{x:.1} {y:.1} ");
            }
        }
        5 => {
            let amplitude = height * 0.2;
            let steps = (width / 2.0).ceil().max(1.0) as usize;
            for i in 0..=steps {
                let x = width * i as f32 / steps as f32;
                let y = center + amplitude * (x / 28.0 * TAU).sin();
                let command = if i == 0 { 'M' } else { 'L' };
                let _ = write!(out, "{command}{:.1} {y:.1} ", x.max(bar / 2.0));
            }
        }
        _ => {
            for i in 0..count {
                let x = i as f32 * (bar + gap) + bar / 2.0;
                // Shortened by the cap radius at both ends.
                let half = (peak(i) * height / 2.0 - bar / 2.0).max(0.1);
                let (top, bottom) = match style {
                    2 => (height - bar / 2.0 - half * 2.0, height - bar / 2.0),
                    3 => (center - half, center - half + 0.01),
                    _ => (center - half, center + half),
                };
                let _ = write!(out, "M{x:.1} {top:.1} L{x:.1} {bottom:.1} ");
            }
        }
    }
    out.into()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_has_outer_square_and_hole() {
        let path = mask(48.0, 0.0, 0.0, 9.0);
        assert_eq!(path.matches('Z').count(), 2);
        assert!(path.starts_with("M-1 -1"));
    }

    #[test]
    fn rounded_square_reaches_sides_and_rounds_corners() {
        assert!((rounded_square(0.0, 0.3) - 1.0).abs() < 1e-4);
        assert!((rounded_square(PI / 2.0, 0.3) - 1.0).abs() < 1e-4);
        // Diagonal: corner center at 0.7 · √2 plus the corner radius.
        let diagonal = 0.7 * 2.0_f32.sqrt() + 0.3;
        assert!((rounded_square(PI / 4.0, 0.3) - diagonal).abs() < 1e-3);
    }

    #[test]
    fn waveform_fills_the_width() {
        let samples = vec![0.5; 100];
        let path = waveform(Some(&samples), 100.0, 72.0, 3.0, 2.0, 0);
        assert_eq!(path.matches('M').count(), 20);
    }
}
