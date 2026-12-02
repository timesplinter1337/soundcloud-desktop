//! Remote images for the interface: downloaded and scaled ahead of time (Lanczos3) to
//! the size they are shown at, on a few worker threads, then cached for the session.

use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

const WORKERS: usize = 6;
/// Images bigger than this are not worth keeping.
const MAX_BYTES: u64 = 8 * 1024 * 1024;
/// A failed image is asked for again after this long (a network hiccup, a timeout).
const RETRY_AFTER: Duration = Duration::from_secs(5);

enum Slot {
    Loading,
    Ready(Image),
    Failed(Instant),
}

struct Job {
    url: String,
    width: u32,
    shape: Shape,
}

/// Outline an image is cut to: as is, or a square with everything outside a cookie
/// (`lobes` bumps `depth` deep, the design's cookie-9 / cookie-12) made transparent, so
/// the shape works over any background and can turn as a whole.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape {
    Plain,
    Cookie(u8),
    /// Rounded square, corners 0.3 of the half-size (the design's squircle).
    Squircle,
}

/// Pending downloads. Workers take the newest first: what was asked for last is what
/// the open page shows, not the hundreds of avatars a page before it queued.
#[derive(Default)]
struct Queue {
    jobs: Mutex<Vec<Job>>,
    ready: Condvar,
}

pub struct Images {
    // shortcut: never evicted; a few hundred covers per session is a few dozen MB.
    cache: HashMap<(String, u32, Shape), Slot>,
    queue: Arc<Queue>,
}

impl Images {
    pub fn new(agent: ureq::Agent) -> Self {
        let queue = Arc::new(Queue::default());
        for _ in 0..WORKERS {
            let queue = Arc::clone(&queue);
            let agent = agent.clone();
            std::thread::spawn(move || worker(&agent, &queue));
        }
        Self {
            cache: HashMap::new(),
            queue,
        }
    }

    /// The image at `url` scaled to `width` physical pixels; empty until it has loaded
    /// (the caller syncs again once it arrives).
    pub fn get(&mut self, url: Option<&str>, width: u32) -> Image {
        self.get_shaped(url, width, Shape::Plain)
    }

    /// Like `get`, cut to `shape`.
    pub fn get_shaped(&mut self, url: Option<&str>, width: u32, shape: Shape) -> Image {
        let Some(url) = url.filter(|url| !url.is_empty()) else {
            return Image::default();
        };
        // Sizes are bucketed so small layout changes reuse the same copy.
        let width = width.clamp(16, 1600).div_ceil(32) * 32;
        let key = (url.to_string(), width, shape);
        match self.cache.get(&key) {
            Some(Slot::Ready(image)) => return image.clone(),
            Some(Slot::Loading) => return Image::default(),
            Some(Slot::Failed(when)) if when.elapsed() < RETRY_AFTER => return Image::default(),
            Some(Slot::Failed(_)) | None => {}
        }
        self.cache.insert(key, Slot::Loading);
        if let Ok(mut jobs) = self.queue.jobs.lock() {
            jobs.push(Job {
                url: url.to_string(),
                width,
                shape,
            });
            self.queue.ready.notify_one();
        }
        Image::default()
    }

    /// Forgets loaded images (they load again when shown); downloads in flight stay.
    pub fn clear(&mut self) {
        self.cache.retain(|_, slot| matches!(slot, Slot::Loading));
    }

    fn finish(&mut self, url: String, width: u32, shape: Shape, pixels: Option<SharedPixelBuffer<Rgba8Pixel>>) {
        let slot = match pixels {
            Some(pixels) => Slot::Ready(Image::from_rgba8(pixels)),
            None => Slot::Failed(Instant::now()),
        };
        self.cache.insert((url, width, shape), slot);
    }
}

fn worker(agent: &ureq::Agent, queue: &Queue) {
    loop {
        let job = {
            let Ok(mut jobs) = queue.jobs.lock() else {
                return;
            };
            loop {
                if let Some(job) = jobs.pop() {
                    break job;
                }
                jobs = match queue.ready.wait(jobs) {
                    Ok(jobs) => jobs,
                    Err(_) => return,
                };
            }
        };
        let pixels = load(agent, &job.url, job.width, job.shape);
        let Job { url, width, shape } = job;
        let _ = slint::invoke_from_event_loop(move || {
            crate::with_app_lazy(move |app| app.images.finish(url, width, shape, pixels));
        });
    }
}

fn load(agent: &ureq::Agent, url: &str, width: u32, shape: Shape) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let response = agent.get(url).call().ok()?;
    let mut bytes = Vec::new();
    response.into_reader().take(MAX_BYTES).read_to_end(&mut bytes).ok()?;
    let decoded = image::load_from_memory(&bytes).ok()?.to_rgba8();
    if shape != Shape::Plain {
        // Center square, scaled to the asked width, then cut.
        let (w, h) = decoded.dimensions();
        let side = w.min(h).max(1);
        let square = image::imageops::crop_imm(&decoded, (w - side) / 2, (h - side) / 2, side, side).to_image();
        let mut out = image::imageops::resize(&square, width, width, image::imageops::FilterType::Lanczos3);
        match shape {
            Shape::Cookie(lobes) => cut_cookie(&mut out, lobes),
            _ => cut_squircle(&mut out),
        }
        return Some(SharedPixelBuffer::clone_from_slice(out.as_raw(), width, width));
    }
    let (w, h) = decoded.dimensions();
    let scaled = if w > width {
        let height = ((h as u64 * width as u64) / w.max(1) as u64).max(1) as u32;
        image::imageops::resize(&decoded, width, height, image::imageops::FilterType::Lanczos3)
    } else {
        decoded
    };
    let (w, h) = scaled.dimensions();
    Some(SharedPixelBuffer::clone_from_slice(scaled.as_raw(), w, h))
}

/// Makes everything outside a centered cookie transparent, with a one-pixel soft edge.
fn cut_cookie(image: &mut image::RgbaImage, lobes: u8) {
    let depth = if lobes >= 12 { 0.1 } else { 0.12 };
    let half = image.width() as f32 / 2.0;
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let dx = x as f32 + 0.5 - half;
        let dy = y as f32 + 0.5 - half;
        let distance = (dx * dx + dy * dy).sqrt();
        let angle = dy.atan2(dx);
        let edge = half * (1.0 - depth * (0.5 - 0.5 * (lobes as f32 * angle).cos()));
        let coverage = (edge - distance + 0.5).clamp(0.0, 1.0);
        pixel[3] = (pixel[3] as f32 * coverage).round() as u8;
    }
}
/// Makes the corners outside a rounded square (corner radius 0.3 of the half-size)
/// transparent, with a one-pixel soft edge.
fn cut_squircle(image: &mut image::RgbaImage) {
    let half = image.width() as f32 / 2.0;
    let corner = half * 0.3;
    let inner = half - corner;
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let dx = (x as f32 + 0.5 - half).abs() - inner;
        let dy = (y as f32 + 0.5 - half).abs() - inner;
        let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() - corner;
        let coverage = (0.5 - outside).clamp(0.0, 1.0);
        pixel[3] = (pixel[3] as f32 * coverage).round() as u8;
    }
}