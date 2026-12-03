slint::include_modules!();

mod images;
mod icons;
mod settings;
mod shapes;
mod theme;

use std::any::Any;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rodio::buffer::SamplesBuffer;
use rodio::{OutputStream, OutputStreamHandle, Sink};
use sc_desktop::api::{
    self, Activity, Comment, Playlist, SearchResponse, StreamSource, Track, TrackSection, User,
    UserSection,
};
use sc_desktop::audio::{self, DecodedAudio};
use sc_desktop::client_id::{self, ResolvedClientId};
use sc_desktop::hls;
use sc_desktop::library::{Library, Repeat, GENRES};
use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
use slint::{Color, ComponentHandle, Image, Model, ModelRc, SharedString, VecModel};

use images::Images;
use settings::{Control, Settings};
use shapes::Waveforms;

const SEARCH_LIMIT: u32 = 30;
const GENRE_LIMIT: u32 = 12;
const SECTION_LIMIT: u32 = 30;
const COMMENTS_LIMIT: u32 = 30;
/// Waveform avatars: up to MARKER_PAGES × MARKER_PAGE_SIZE timestamped comments.
const MARKER_PAGES: usize = 5;
const MARKER_PAGE_SIZE: u32 = 200;
/// Avatars actually drawn on the waveform strip.
const MARKERS_SHOWN: usize = 300;
const SIDE_LIMIT: u32 = 8;
const RADIO_LIMIT: u32 = 20;
/// Tracks shown on a radio page.
const RADIO_PAGE_LIMIT: u32 = 50;
const SHELF_LIMIT: usize = 12;
const PARTICLE_LIFE: f32 = 0.9;
/// Pixels per second² pulling particles down.
const GRAVITY: f32 = 520.0;

fn main() {
    #[cfg(target_os = "windows")]
    unsafe {
        #[link(name = "winmm")]
        extern "system" {
            fn timeBeginPeriod(uPeriod: u32) -> u32;
        }
        timeBeginPeriod(1);
    }

    slint::BackendSelector::new()
        .backend_name("winit".into())
        .select()
        .expect("winit backend");

    let ui = AppWindow::new().expect("window");
    icons::install(&ui);
    let waveforms: Waveforms = Rc::default();
    install_shapes(&ui, waveforms.clone());
    install_actions(&ui);

    let app = App::new(ui.clone_strong(), waveforms);
    APP.with(|cell| *cell.borrow_mut() = Some(app));
    with_app(|app| {
        app.apply_settings();
        app.rebuild_home();
        sc_desktop::auth::init_auth(&app.agent, &app.client_id);
        app.auto_sync_soundcloud_likes();
        if app.client_source == "резервный" {
            app.start_client_refresh();
        }
    });

    #[allow(non_snake_case, dead_code)]
    fn detect_max_refresh_rate(win: &slint::Window) -> u32 {
        let mut max_hz = 60u32;
        win.with_winit_window(|window| {
            if let Some(monitor) = window.current_monitor() {
                if let Some(mhz) = monitor.refresh_rate_millihertz() {
                    let hz = (mhz as f32 / 1000.0).round() as u32;
                    if hz > max_hz {
                        max_hz = hz;
                    }
                }
                for mode in monitor.video_modes() {
                    let mhz = mode.refresh_rate_millihertz();
                    let hz = (mhz as f32 / 1000.0).round() as u32;
                    if hz > max_hz {
                        max_hz = hz;
                    }
                }
            }
        });

        #[cfg(target_os = "windows")]
        unsafe {
            #[repr(C)]
            #[allow(non_snake_case)]
            struct DevModeW {
                dmDeviceName: [u16; 32],
                dmSpecVersion: u16,
                dmDriverVersion: u16,
                dmSize: u16,
                dmDriverExtra: u16,
                dmFields: u32,
                dmPositionX: i32,
                dmPositionY: i32,
                dmDisplayOrientation: u32,
                dmDisplayFixedOutput: u32,
                dmColor: i16,
                dmDuplex: i16,
                dmYResolution: i16,
                dmTTOption: i16,
                dmCollate: i16,
                dmFormName: [u16; 32],
                dmLogPixels: u16,
                dmBitsPerPel: u32,
                dmPelsWidth: u32,
                dmPelsHeight: u32,
                dmDisplayFlags: u32,
                dmDisplayFrequency: u32,
                dmICMMethod: u32,
                dmICMIntent: u32,
                dmMediaType: u32,
                dmDitherType: u32,
                dmReserved1: u32,
                dmReserved2: u32,
                dmPanningWidth: u32,
                dmPanningHeight: u32,
            }
            #[link(name = "user32")]
            extern "system" {
                fn EnumDisplaySettingsW(lpszDeviceName: *const u16, iModeNum: u32, lpDevMode: *mut DevModeW) -> i32;
            }
            let mut dm: DevModeW = std::mem::zeroed();
            dm.dmSize = std::mem::size_of::<DevModeW>() as u16;
            if EnumDisplaySettingsW(std::ptr::null(), 0xFFFF_FFFF, &mut dm) != 0 {
                if dm.dmDisplayFrequency > max_hz {
                    max_hz = dm.dmDisplayFrequency;
                }
            }
            let mut idx = 0u32;
            while EnumDisplaySettingsW(std::ptr::null(), idx, &mut dm) != 0 {
                if dm.dmDisplayFrequency > max_hz {
                    max_hz = dm.dmDisplayFrequency;
                }
                idx += 1;
                if idx > 300 {
                    break;
                }
            }
        }

        max_hz.clamp(60, 500)
    }

    // Autoscroll engine:
    // Press or hold middle mouse button (wheel) and move cursor up/down to scroll continuously.
    // Moving cursor up scrolls up, moving down scrolls down, speed proportional to distance.
    #[derive(Default)]
    struct AutoScroll {
        active: bool,
        origin_x: f32,
        origin_y: f32,
        current_x: f32,
        current_y: f32,
        start_time: Option<Instant>,
        last_step: Option<Instant>,
        refresh_rate: u32,
    }
    let autoscroll = Rc::new(RefCell::new(AutoScroll::default()));
    let cursor_pos = Rc::new(RefCell::new((0.0f32, 0.0f32)));
    let scroll_timer = Rc::new(RefCell::new(slint::Timer::default()));

    // Background app ticker (audio progress, state sync at ~60 FPS)
    let app_ticker = slint::Timer::default();
    app_ticker.start(slint::TimerMode::Repeated, Duration::from_millis(16), move || {
        APP.with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                if let Some(app) = slot.as_mut() {
                    if app.tick() {
                        app.sync();
                    }
                }
            }
        });
    });

    // Window event listener for middle mouse button, cursor tracking, release, and cancel
    let weak = ui.as_weak();
    let scroll_ref = autoscroll.clone();
    let scroll_timer_ref = scroll_timer.clone();
    let cursor_ref = cursor_pos.clone();
    fn set_win_cursor(win: &slint::Window, icon: winit::window::CursorIcon) {
        win.with_winit_window(|w| {
            w.set_cursor(icon);
        });
    }

    fn stop_autoscroll(win: &slint::Window,
                       auto: &mut AutoScroll,
                       timer: &RefCell<slint::Timer>,
                       ui_opt: Option<&AppWindow>) {
        if auto.active {
            auto.active = false;
            timer.borrow_mut().stop();
            set_win_cursor(win, winit::window::CursorIcon::Default);
            if let Some(ui) = ui_opt {
                ui.set_autoscroll_active(false);
            }
        }
    }

    slint::Timer::single_shot(Duration::ZERO, move || {
        if let Some(ui) = weak.upgrade() {
            ui.window().with_winit_window(|window| {
                window.set_min_inner_size(Some(winit::dpi::LogicalSize::new(MIN_WIDTH, MIN_HEIGHT)));
            });
            let ui_weak = weak.clone();

            ui.window().on_winit_window_event(move |window, event| {
                match event {
                    winit::event::WindowEvent::CursorMoved { position, .. } => {
                        let scale = window.scale_factor() as f32;
                        let logical_x = position.x as f32 / scale;
                        let logical_y = position.y as f32 / scale;
                        *cursor_ref.borrow_mut() = (logical_x, logical_y);

                        let mut auto = scroll_ref.borrow_mut();
                        if auto.active {
                            auto.current_x = logical_x;
                            auto.current_y = logical_y;
                            let dy = logical_y - auto.origin_y;
                            if let Some(ui) = ui_weak.upgrade() {
                                ui.set_autoscroll_delta_y(dy);
                            }
                            let cursor = if dy < -12.0 {
                                winit::window::CursorIcon::NResize
                            } else if dy > 12.0 {
                                winit::window::CursorIcon::SResize
                            } else {
                                winit::window::CursorIcon::AllScroll
                            };
                            set_win_cursor(window, cursor);
                        }
                    }
                    winit::event::WindowEvent::MouseInput { state, button, .. } => {
                        if *button == winit::event::MouseButton::Middle {
                            let (cur_x, cur_y) = *cursor_ref.borrow();
                            let mut auto = scroll_ref.borrow_mut();
                            if *state == winit::event::ElementState::Pressed {
                                if auto.active {
                                    // Second middle click cancels autoscroll
                                    stop_autoscroll(window, &mut auto, &scroll_timer_ref, ui_weak.upgrade().as_ref());
                                } else {
                                    // Activate autoscroll at monitor's maximum supported frequency
                                    let max_hz = detect_max_refresh_rate(window);
                                    auto.active = true;
                                    auto.origin_x = cur_x;
                                    auto.origin_y = cur_y;
                                    auto.current_x = cur_x;
                                    auto.current_y = cur_y;
                                    auto.start_time = Some(Instant::now());
                                    auto.last_step = Some(Instant::now());
                                    auto.refresh_rate = max_hz;

                                    set_win_cursor(window, winit::window::CursorIcon::AllScroll);
                                    if let Some(ui) = ui_weak.upgrade() {
                                        ui.set_autoscroll_active(true);
                                        ui.set_autoscroll_x(cur_x);
                                        ui.set_autoscroll_y(cur_y);
                                        ui.set_autoscroll_delta_y(0.0);
                                    }

                                    let interval = Duration::from_secs_f64(1.0 / (max_hz as f64));
                                    let timer_ui = ui_weak.clone();
                                    let timer_scroll = scroll_ref.clone();
                                    scroll_timer_ref.borrow_mut().start(slint::TimerMode::Repeated, interval, move || {
                                        if let Some(ui) = timer_ui.upgrade() {
                                            let mut auto = timer_scroll.borrow_mut();
                                            if auto.active {
                                                let dy = auto.current_y - auto.origin_y;
                                                let deadzone = 12.0f32;
                                                if dy.abs() > deadzone {
                                                    let now = Instant::now();
                                                    let dt = if let Some(last) = auto.last_step {
                                                        now.duration_since(last).as_secs_f32().clamp(0.0005, 0.05)
                                                    } else {
                                                        1.0 / (auto.refresh_rate as f32)
                                                    };
                                                    auto.last_step = Some(now);

                                                    let delta = if dy > 0.0 { dy - deadzone } else { dy + deadzone };
                                                    let sign = delta.signum();
                                                    let mag = delta.abs();

                                                    // Smooth progressive speed scaled by delta time:
                                                    let speed_60fps = sign * (mag * 0.10 + (mag / 20.0).powi(2) * 0.35);
                                                    let speed_60fps = speed_60fps.clamp(-60.0, 60.0);
                                                    let step = speed_60fps * 60.0 * dt;

                                                    ui.invoke_autoscroll_step(step);
                                                } else {
                                                    auto.last_step = Some(Instant::now());
                                                }
                                            }
                                        }
                                    });
                                }
                            } else if *state == winit::event::ElementState::Released {
                                if auto.active {
                                    let elapsed = auto.start_time.map(|t| t.elapsed()).unwrap_or_default();
                                    let dy = (auto.current_y - auto.origin_y).abs();
                                    let dx = (auto.current_x - auto.origin_x).abs();
                                    let dist = (dx * dx + dy * dy).sqrt();
                                    // If held down and dragged, release stops autoscroll immediately!
                                    if elapsed > Duration::from_millis(200) || dist > 8.0 {
                                        stop_autoscroll(window, &mut auto, &scroll_timer_ref, ui_weak.upgrade().as_ref());
                                    }
                                }
                            }
                            return EventResult::PreventDefault;
                        } else if *state == winit::event::ElementState::Pressed {
                            // Any other mouse button cancels autoscroll
                            let mut auto = scroll_ref.borrow_mut();
                            if auto.active {
                                stop_autoscroll(window, &mut auto, &scroll_timer_ref, ui_weak.upgrade().as_ref());
                                return EventResult::PreventDefault;
                            }
                            if *button == winit::event::MouseButton::Back {
                                with_app(|app| {
                                    if app.settings.flag("mouse.back") {
                                        app.apply(Action::Back);
                                    }
                                });
                            }
                        }
                    }
                    winit::event::WindowEvent::MouseWheel { .. } => {
                        let mut auto = scroll_ref.borrow_mut();
                        stop_autoscroll(window, &mut auto, &scroll_timer_ref, ui_weak.upgrade().as_ref());
                    }
                    winit::event::WindowEvent::KeyboardInput { event: key_event, .. } => {
                        if key_event.state == winit::event::ElementState::Pressed {
                            if let winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape) = key_event.logical_key {
                                let mut auto = scroll_ref.borrow_mut();
                                if auto.active {
                                    stop_autoscroll(window, &mut auto, &scroll_timer_ref, ui_weak.upgrade().as_ref());
                                    return EventResult::PreventDefault;
                                }
                            }
                        }
                    }
                    winit::event::WindowEvent::Focused(false) => {
                        let mut auto = scroll_ref.borrow_mut();
                        stop_autoscroll(window, &mut auto, &scroll_timer_ref, ui_weak.upgrade().as_ref());
                    }
                    _ => {}
                }
                EventResult::Propagate
            });
        }
    });

    ui.run().expect("event loop");
    APP.with(|cell| {
        if let Some(app) = cell.borrow_mut().as_mut() {
            // Volume changes are saved here rather than on every slider drag.
            let _ = app.library.save();
        }
    });
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Runs `f` on the app and pushes the result into the interface. A call made while the
/// app is busy (a callback fired from inside an update) runs right after.
pub(crate) fn with_app(f: impl FnOnce(&mut App) + 'static) {
    run_on_app(f, true);
}

/// Like [`with_app`], but the interface catches up a moment later: for bursts of small
/// updates such as images arriving.
pub(crate) fn with_app_lazy(f: impl FnOnce(&mut App) + 'static) {
    run_on_app(f, false);
}

fn run_on_app<F: FnOnce(&mut App) + 'static>(f: F, sync_now: bool) {
    let mut job = Some(f);
    APP.with(|cell| {
        if let Ok(mut slot) = cell.try_borrow_mut() {
            if let Some(app) = slot.as_mut() {
                if let Some(f) = job.take() {
                    f(app);
                }
                if sync_now {
                    app.sync();
                } else {
                    app.schedule_sync();
                }
            }
        }
    });
    if let Some(f) = job {
        slint::Timer::single_shot(Duration::ZERO, move || run_on_app(f, sync_now));
    }
}

fn install_shapes(ui: &AppWindow, waveforms: Waveforms) {
    let shapes = ui.global::<Shapes>();
    shapes.on_cookie(shapes::cookie);
    shapes.on_mask(shapes::mask);
    shapes.on_cutout(shapes::cutout);
    shapes.on_ring(shapes::ring);
    shapes.on_loader(shapes::loader);
    shapes.on_blob(shapes::blob);
    shapes.on_wave(shapes::wave);
    shapes.on_waveform(move |key, width, height, bar, gap, style| {
        shapes::waveform(waveforms.borrow().get(&key), width, height, bar, gap, style)
    });
}

/// Wires every interface callback to an [`Action`] or an app method.
fn install_actions(ui: &AppWindow) {
    let actions = ui.global::<Actions>();
    let act = |action: fn() -> Action| move || with_app(move |app| app.apply(action()));

    actions.on_navigate(|tab| with_app(move |app| app.apply(Action::Navigate(TABS[tab.clamp(0, 4) as usize]))));
    actions.on_back(act(|| Action::Back));
    actions.on_submit_search(|query| {
        with_app(move |app| {
            app.query = query.to_string();
            app.start_search();
        })
    });
    actions.on_search_kind(|index| {
        with_app(move |app| app.apply(Action::SearchKind(SEARCH_KINDS[index.clamp(0, 2) as usize])))
    });

    actions.on_row_activate(|list, index| with_app(move |app| app.row_activate(list, index)));
    actions.on_row_open(|list, index| with_app(move |app| app.row_open(list, index)));
    actions.on_row_like(|list, index| {
        with_app(move |app| {
            if let Some(track) = app.entry_track(list, index) {
                app.apply(Action::ToggleLike(track));
            }
        })
    });
    actions.on_row_menu(|list, index, x, y| with_app(move |app| app.open_menu(list, index, x, y)));
    actions.on_row_action(|list, index, which| with_app(move |app| app.row_action(list, index, which)));
    actions.on_play_list(|list| {
        with_app(move |app| {
            let tracks = app.list_tracks(list);
            app.apply(Action::Play(tracks, 0));
        })
    });
    actions.on_shuffle_list(|list| {
        with_app(move |app| {
            let tracks = app.list_tracks(list);
            app.apply(Action::Shuffle(tracks));
        })
    });
    actions.on_menu_choose(|index| {
        with_app(move |app| {
            if let Some(action) = app.menu_actions.get(index as usize).cloned() {
                app.menu_actions.clear();
                app.apply(action);
            }
        })
    });

    actions.on_hero_play(|| with_app(|app| app.hero_play()));
    actions.on_hero_open(|| {
        with_app(|app| {
            if let Some((track, _)) = app.hero.clone() {
                app.apply(Action::OpenTrack(track));
            }
        })
    });
    // Rename (1), delete (2), or export to SoundCloud (3) the local playlist whose page is open.
    actions.on_local_action(|which| {
        with_app(move |app| {
            if let Page::LocalPlaylist(id) = app.page {
                match which {
                    1 => app.apply(Action::StartRename(id)),
                    2 => app.apply(Action::DeletePlaylist(id)),
                    3 => app.export_local_playlist_to_soundcloud(id),
                    _ => {}
                }
            }
        })
    });
    actions.on_hero_radio(|| {
        with_app(|app| {
            if let Some((track, _)) = app.hero.clone() {
                app.apply(Action::Radio(track));
            }
        })
    });
    actions.on_shelf_action(|_| with_app(|app| app.apply(Action::EditGenres)));

    actions.on_toggle_playback(act(|| Action::TogglePlayback));
    actions.on_next(|| with_app(|app| app.play_next(false)));
    actions.on_previous(|| with_app(|app| app.play_previous()));
    actions.on_stop(|| with_app(|app| app.stop_playback()));
    actions.on_toggle_shuffle(|| with_app(|app| app.toggle_shuffle()));
    actions.on_cycle_repeat(|| with_app(|app| app.cycle_repeat()));
    actions.on_seek(|fraction| with_app(move |app| app.seek_fraction(fraction)));
    actions.on_set_volume(|volume| {
        with_app(move |app| {
            app.library.volume = volume.clamp(0.0, 1.0);
            if let Some(sink) = &app.sink {
                sink.set_volume(volume_gain(app.library.volume));
            }
        })
    });
    actions.on_like_current(|| {
        with_app(|app| {
            if let Some(current) = app.current.clone() {
                app.apply(Action::ToggleLike(current.track));
            }
        })
    });
    actions.on_open_current_track(|| {
        with_app(|app| {
            if let Some(current) = app.current.clone() {
                app.apply(Action::OpenTrack(current.track));
            }
        })
    });
    actions.on_open_current_artist(|| {
        with_app(|app| {
            if let Some(current) = app.current.clone() {
                app.close_now_playing();
                app.apply(Action::OpenArtist(current.track.user));
            }
        })
    });
    actions.on_toggle_queue(|| with_app(|app| app.show_queue = !app.show_queue));
    actions.on_queue_jump(|index| with_app(move |app| app.apply(Action::JumpTo(index.max(0) as usize))));
    actions.on_toggle_autoplay(|| {
        with_app(|app| {
            app.library.autoplay = !app.library.autoplay;
            app.save_library();
        })
    });
    actions.on_open_player(|open| {
        with_app(move |app| {
            if open {
                app.now_playing = true;
            } else {
                app.close_now_playing();
            }
        })
    });
    actions.on_toggle_fullscreen(|| {
        with_app(|app| {
            let window = app.ui.window();
            window.set_fullscreen(!window.is_fullscreen());
        })
    });
    actions.on_lyric_seek(|index| with_app(move |app| app.lyric_seek(index)));

    actions.on_artist_tab(|index| {
        with_app(move |app| app.apply(Action::ArtistTab(PROFILE_TABS[index.clamp(0, 7) as usize])))
    });
    actions.on_load_more(act(|| Action::LoadMore));

    actions.on_track_toggle(|| with_app(|app| app.track_toggle()));
    actions.on_track_seek(|fraction| with_app(move |app| app.track_seek(fraction)));
    actions.on_track_action(|which| with_app(move |app| app.track_action(which)));
    actions.on_track_artist(|| {
        with_app(|app| {
            if let Page::Track(page) = &app.page {
                let user = page.track.user.clone();
                app.apply(Action::OpenArtist(user));
            }
        })
    });
    actions.on_expand_description(act(|| Action::ExpandDescription));
    actions.on_tag(|index| {
        with_app(move |app| {
            if let Page::Track(page) = &app.page {
                if let Some(tag) = track_tags(&page.track).into_iter().nth(index.max(0) as usize) {
                    app.apply(Action::SearchFor(tag));
                }
            }
        })
    });
    actions.on_more_comments(act(|| Action::MoreComments));
    actions.on_comment_profile(|index| {
        with_app(move |app| {
            if let Some(comment) = app.track_comment(index) {
                app.apply(Action::OpenArtist(comment.user));
            }
        })
    });
    actions.on_comment_seek(|index| {
        with_app(move |app| {
            if let Some(at) = app.track_comment(index).and_then(|comment| comment.timestamp) {
                app.seek_track_page(Duration::from_millis(at));
            }
        })
    });
    actions.on_marker_seek(|index| {
        with_app(move |app| {
            if let Some(at) = app.marker_times.get(index.max(0) as usize).copied() {
                app.seek_track_page(Duration::from_millis(at));
            }
        })
    });
    actions.on_liker(|index| {
        with_app(move |app| {
            if let Page::Track(page) = &app.page {
                if let Loadable::Ready(Results::Users(users)) = &page.likers {
                    if let Some(user) = users.get(index.max(0) as usize).cloned() {
                        app.apply(Action::OpenArtist(user));
                    }
                }
            }
        })
    });
    actions.on_playlist_author(|| {
        with_app(|app| {
            let user = match &app.page {
                Page::Playlist(page) => Some(page.playlist.user.clone()),
                Page::Radio(page) => Some(page.seed.user.clone()),
                _ => None,
            };
            if let Some(user) = user {
                app.apply(Action::OpenArtist(user));
            }
        })
    });

    actions.on_open_create(act(|| Action::OpenCreate));
    actions.on_dialog_submit(|| with_app(|app| app.dialog_submit()));
    actions.on_dialog_cancel(act(|| Action::CloseDialog));
    actions.on_dialog_like_choice(|choice| with_app(move |app| app.handle_like_choice(choice)));
    actions.on_toggle_import(act(|| Action::ToggleImport));
    actions.on_import_submit(act(|| Action::StartImport));

    actions.on_genre_toggle(|index| {
        with_app(move |app| {
            let Some(genre) = GENRES.get(index.max(0) as usize) else {
                return;
            };
            if app.genre_draft.iter().any(|chosen| chosen == genre) {
                app.genre_draft.retain(|chosen| chosen != genre);
            } else {
                app.genre_draft.push(genre.to_string());
            }
        })
    });
    actions.on_finish_onboarding(|keep| with_app(move |app| app.finish_onboarding(keep)));
    actions.on_edit_genres(act(|| Action::EditGenres));
    actions.on_retry_key(|| with_app(|app| app.start_client_refresh()));
    actions.on_onboarding_step(|step| with_app(move |app| app.onboarding_go(step)));
    actions.on_retry(|what| with_app(move |app| app.retry(&what)));
    actions.on_open_web(|| with_app(|app| app.open_web()));
    actions.on_lyrics_paste(|| with_app(|app| app.lyrics_paste()));
    actions.on_lyrics_file(|| with_app(|app| app.lyrics_file()));
    actions.on_toast_action(|| {
        with_app(|app| {
            // The button goes away once used; the snackbar fades out as usual.
            if let Some((_, action)) = app.toast_action.take() {
                app.apply(action);
            }
        })
    });

    actions.on_window_drag(|| {
        with_app(|app| {
            app.ui.window().with_winit_window(|window| {
                let _ = window.drag_window();
            });
        })
    });
    actions.on_window_minimize(|| with_app(|app| app.ui.window().set_minimized(true)));
    actions.on_window_maximize(|| {
        with_app(|app| {
            let window = app.ui.window();
            window.set_maximized(!window.is_maximized());
        })
    });
    actions.on_window_close(|| {
        let _ = slint::quit_event_loop();
    });
    actions.on_window_resize(|edge| {
        use winit::window::ResizeDirection;
        let direction = match edge {
            0 => ResizeDirection::North,
            1 => ResizeDirection::South,
            2 => ResizeDirection::East,
            3 => ResizeDirection::West,
            4 => ResizeDirection::NorthEast,
            5 => ResizeDirection::NorthWest,
            6 => ResizeDirection::SouthEast,
            _ => ResizeDirection::SouthWest,
        };
        with_app(move |app| {
            app.ui.window().with_winit_window(|window| {
                let _ = window.drag_resize_window(direction);
            });
        })
    });
    actions.on_open_settings(|category| with_app(move |app| app.open_settings(category)));
    actions.on_setting_toggle(|key| with_app(move |app| app.setting_toggle(&key)));
    actions.on_setting_pick(|key, index| with_app(move |app| app.setting_pick(&key, index)));
    actions.on_setting_slide(|key, fraction| {
        with_app(move |app| {
            app.settings.slide(&key, fraction);
            app.setting_changed();
        })
    });
    actions.on_setting_menu(|key, x, y| with_app(move |app| app.setting_menu(&key, x, y)));
    actions.on_setting_command(|command| with_app(move |app| app.setting_command(&command)));
    actions.on_settings_genre(|index| {
        with_app(move |app| {
            let Some(genre) = GENRES.get(index.max(0) as usize) else {
                return;
            };
            if app.library.genres.iter().any(|chosen| chosen == genre) {
                app.library.genres.retain(|chosen| chosen != genre);
            } else {
                app.library.genres.push(genre.to_string());
            }
            app.genre_draft = app.library.genres.clone();
            app.save_library();
            app.rebuild_home();
        })
    });
    actions.on_seek_by(|seconds| with_app(move |app| app.seek_by(seconds)));
    actions.on_volume_by(|delta| {
        with_app(move |app| {
            app.library.volume = (app.library.volume + delta).clamp(0.0, 1.0);
            if let Some(sink) = &app.sink {
                sink.set_volume(volume_gain(app.library.volume));
            }
        })
    });    actions.on_space_pressed(act(|| Action::TogglePlayback));
    actions.on_escape_pressed(|| {
        with_app(|app| {
            if app.dialog.is_some() {
                app.apply(Action::CloseDialog);
            } else if app.now_playing {
                app.close_now_playing();
            }
        })
    });
    actions.on_heart_at(|x, y| with_app_lazy(move |app| app.heart_at = Some(((x, y), Instant::now()))));
}

enum ClientIdEvent {
    Resolved(ResolvedClientId),
}

enum Loadable<T> {
    Idle,
    Loading,
    Ready(T),
    Failed(String),
}

impl<T> Default for Loadable<T> {
    fn default() -> Self {
        Self::Idle
    }
}

enum Results {
    Tracks(Vec<Track>),
    Users(Vec<User>),
    Playlists(Vec<Playlist>),
    /// Likes and reposts: tracks and playlists mixed.
    Activities(Vec<Activity>),
    Profile(Box<User>),
    Track(Box<Track>),
    Waveform(Vec<f32>),
    Comments(Vec<Comment>),
    Lyrics(Option<(api::Lyrics, api::LyricsSource)>),
}

impl Results {
    /// Appends the next page of the same kind.
    fn extend(&mut self, more: Results) {
        match (self, more) {
            (Results::Tracks(items), Results::Tracks(more)) => items.extend(more),
            (Results::Users(items), Results::Users(more)) => items.extend(more),
            (Results::Playlists(items), Results::Playlists(more)) => items.extend(more),
            (Results::Activities(items), Results::Activities(more)) => items.extend(more),
            (Results::Comments(items), Results::Comments(more)) => items.extend(more),
            _ => {}
        }
    }
}

/// One API response: results plus the total count and the next-page cursor.
struct Chunk {
    results: Results,
    total: Option<u64>,
    next: Option<String>,
}

impl Chunk {
    fn new(results: Results) -> Self {
        Self {
            results,
            total: None,
            next: None,
        }
    }
}

type Fetched = Result<Chunk, String>;

/// What a background API response is for; stale responses are dropped.
enum Target {
    Search(u64),
    Genre(String),
    Page(u64),
    Profile(u64),
    /// A profile section page; `true` appends to what is already loaded.
    Section(u64, UserSection, bool),
    Track(u64, TrackPart),
    /// Song text for this track id.
    Lyrics(u64),
    /// Waveform of the track that is playing, by track id.
    CurrentWave(u64),
    /// A SoundCloud playlist imported by link.
    Import,
    /// Related tracks for autoplay; `true` starts the first one right away.
    Radio(u64, bool),
}

enum PlaybackEvent {
    Stage { seq: u64, text: String },
    Ready { seq: u64, track: Box<Track>, audio: DecodedAudio },
    Error { seq: u64, message: String },
    Prefetched { seq: u64, track_id: u64, audio: DecodedAudio },
}

#[derive(Clone)]
struct CurrentTrack {
    track: Track,
    duration: Duration,
}

/// Waveform map key of the track that is playing (track pages use their page seq).
const CURRENT_WAVE_KEY: i32 = -2;

/// Smallest window, in logical pixels: the home bento and the dock need this much.
const MIN_WIDTH: f64 = 1274.0;
const MIN_HEIGHT: f64 = 797.0;

#[derive(Clone, Copy, PartialEq)]
enum SearchKind {
    Tracks,
    Artists,
    Playlists,
}

const SEARCH_KINDS: [SearchKind; 3] = [SearchKind::Tracks, SearchKind::Artists, SearchKind::Playlists];

struct SearchState {
    kind: SearchKind,
    submitted: String,
    seq: u64,
    results: Loadable<Results>,
    total: Option<u64>,
}

struct ArtistPage {
    user: User,
    seq: u64,
    tab: UserSection,
    sections: HashMap<UserSection, Paged>,
}

/// A paginated list.
#[derive(Default)]
struct Paged {
    results: Loadable<Results>,
    next: Option<String>,
    loading_more: bool,
    /// Error from loading a further page; what is already loaded stays visible.
    error: Option<String>,
}

const PROFILE_TABS: [UserSection; 8] = [
    UserSection::TopTracks,
    UserSection::Tracks,
    UserSection::Albums,
    UserSection::Playlists,
    UserSection::Reposts,
    UserSection::Likes,
    UserSection::Followings,
    UserSection::Followers,
];

struct TrackPage {
    track: Track,
    seq: u64,
    waveform: Loadable<Vec<f32>>,
    /// All timestamped comments (beyond the paginated list), for the waveform avatars.
    markers: Loadable<Vec<Comment>>,
    comments: Paged,
    related: Loadable<Results>,
    playlists: Loadable<Results>,
    likers: Loadable<Results>,
    expanded: bool,
    /// Index of the first comment from the last "Показать ещё", for the reveal.
    revealed: Option<usize>,
}

/// Pieces of a track page, loaded in parallel.
#[derive(Clone, Copy)]
enum TrackPart {
    Details,
    Waveform,
    Markers,
    /// `true` appends the next page of comments.
    Comments(bool),
    Related,
    Playlists,
    Likers,
}

struct PlaylistPage {
    playlist: Playlist,
    seq: u64,
    tracks: Loadable<Vec<Track>>,
}

/// "Radio by track": the seed track followed by related ones.
struct RadioPage {
    seed: Track,
    seq: u64,
    tracks: Loadable<Vec<Track>>,
}

enum Page {
    Onboarding,
    Home,
    Search,
    Likes,
    History,
    Artist(ArtistPage),
    Playlist(PlaylistPage),
    Track(TrackPage),
    /// The local playlists tab.
    Playlists,
    LocalPlaylist(u64),
    Radio(RadioPage),
    /// Settings: the hub (-1) or a category screen.
    Settings(i32),
}

enum Dialog {
    Rename(u64),
    Delete(u64),
    /// New local playlist.
    Create,
    /// Resetting the settings.
    Reset,
    /// Choosing where to store the like (local or soundcloud).
    LikeTarget(Track),
}

#[derive(Default)]
struct ImportForm {
    busy: bool,
    error: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Home,
    Search,
    Likes,
    Playlists,
    History,
}

/// Rail destinations, in rail order.
const TABS: [Tab; 5] = [Tab::Home, Tab::Search, Tab::Likes, Tab::Playlists, Tab::History];

/// User intents, applied by [`App::apply`].
#[derive(Clone)]
enum Action {
    /// A dropdown choice of the settings.
    SetSetting(String, usize),
    Play(Vec<Track>, usize),
    Shuffle(Vec<Track>),
    PlayNext(Track),
    Enqueue(Track),
    ToggleLike(Track),
    Radio(Track),
    OpenArtist(User),
    OpenPlaylist(Playlist),
    OpenTrack(Track),
    /// Plays the queue from its first track, starting at the given position.
    PlayAt(Vec<Track>, Duration),
    TogglePlayback,
    SearchFor(String),
    ExpandDescription,
    MoreComments,
    /// New local playlist starting with this track.
    CreatePlaylist(Track),
    /// The "new playlist" dialog.
    OpenCreate,
    AddToPlaylist(u64, Track),
    RemoveFromPlaylist(u64, u64),
    OpenLocalPlaylist(u64),
    StartRename(u64),
    CloseDialog,
    /// Asks for confirmation in a dialog.
    DeletePlaylist(u64),
    /// Opens or closes the import form.
    ToggleImport,
    StartImport,
    Navigate(Tab),
    Back,
    SearchKind(SearchKind),
    ArtistTab(UserSection),
    LoadMore,
    JumpTo(usize),
    EditGenres,
}

/// What a row in an interface list stands for; lists are rebuilt on every sync.
#[derive(Clone)]
enum Entry {
    /// A track and the list it plays with.
    Track { queue: Rc<Vec<Track>>, index: usize },
    User(User),
    Playlist(Playlist),
    Local(u64),
    /// A row of the play queue.
    Queued(usize),
    Header,
}

/// A heart or spark of the like burst.
struct Spark {
    from: (f32, f32),
    velocity: (f32, f32),
    born: Instant,
    size: f32,
    color: Color,
    heart: bool,
}

/// Interface models kept between syncs: rows are updated in place, so the list
/// elements (and their animations) survive a refresh.
#[derive(Default)]
struct Models {
    map: HashMap<String, Rc<dyn Any>>,
}

impl Models {
    fn rows<T: Clone + PartialEq + 'static>(&mut self, key: &str, rows: Vec<T>) -> ModelRc<T> {
        let model = self
            .map
            .entry(key.to_string())
            .or_insert_with(|| Rc::new(VecModel::<T>::default()) as Rc<dyn Any>)
            .clone()
            .downcast::<VecModel<T>>()
            .expect("one row type per model key");
        let old = model.row_count();
        for (index, row) in rows.iter().enumerate() {
            if index < old {
                if model.row_data(index).as_ref() != Some(row) {
                    model.set_row_data(index, row.clone());
                }
            } else {
                model.push(row.clone());
            }
        }
        for index in (rows.len()..old).rev() {
            model.remove(index);
        }
        ModelRc::from(model)
    }
}

pub(crate) struct App {
    ui: AppWindow,
    agent: ureq::Agent,
    pub(crate) images: Images,
    waveforms: Waveforms,
    models: Models,
    lists: Vec<Vec<Entry>>,
    sync_scheduled: bool,

    client_id: String,
    client_source: String,
    client_warning: Option<String>,
    client_refreshing: bool,

    library: Library,
    settings: Settings,
    /// The random look picked at start ("Случайный при запуске").
    startup_look: Option<usize>,
    /// Hour the by-time look was last chosen for.
    look_hour: u16,
    page: Page,
    back: Vec<Page>,
    page_seq: u64,
    genre_draft: Vec<String>,
    home: Vec<(String, Loadable<Vec<Track>>)>,

    query: String,
    search: SearchState,

    playback_seq: u64,
    loading_track: Option<u64>,
    status: String,
    playback_error: Option<String>,
    current: Option<CurrentTrack>,
    sink: Option<Sink>,
    audio_out: Option<(OutputStream, OutputStreamHandle)>,

    queue: Vec<Track>,
    queue_index: Option<usize>,
    show_queue: bool,
    prefetch: Option<(u64, DecodedAudio)>,
    prefetch_seq: u64,
    radio_seq: u64,
    /// Position to jump to once this track has loaded.
    pending_seek: Option<(u64, Duration)>,
    pending_cloud_likes: HashSet<u64>,
    /// Full-window "now playing" view with lyrics, and when it opened.
    now_playing: bool,
    /// Lyrics of the track they were looked up for.
    lyrics: Option<(u64, Loadable<Option<(api::Lyrics, api::LyricsSource)>>)>,
    /// Line and count of started words last shown, so the karaoke strings are rebuilt
    /// only when a word starts.
    karaoke_shown: (i32, usize),
    /// Track whose waveform the player bar shows, and whether it arrived.
    current_wave: Option<(u64, bool)>,
    /// Modal dialog over the app, and when it opened.
    dialog: Option<Dialog>,
    /// The "import from SoundCloud" form on the playlists tab, while open.
    import: Option<ImportForm>,
    /// The page shown last, a counter bumped on every change (replays the entrance
    /// animations) and when it changed.
    shown_page: (u8, u64),
    page_serial: i32,
    /// Side the next page comes from: 1 = right, -1 = left.
    nav_direction: f32,
    /// Snackbar message.
    toast: String,
    /// Bumped per snackbar: the interface shows it again even if the text repeats.
    toast_serial: i32,
    rng: u64,
    sparks: Vec<Spark>,
    /// Where the last like button was pressed, for the heart burst.
    heart_at: Option<((f32, f32), Instant)>,
    /// What the open track menu's items do.
    menu_actions: Vec<Action>,
    /// "Продолжить слушать": its track and what plays with it.
    hero: Option<(Track, Vec<Track>)>,
    /// Timestamps of the avatars on the waveform strip.
    marker_times: Vec<u64>,
    /// First-run step (see AppState.onboarding-step) and the playlists imported on it.
    onboarding_step: i32,
    onboarding_imports: Vec<(String, usize)>,
    /// What the settings were searched for.
    settings_query: String,
    /// The snackbar's action: its label and what it does.
    toast_action: Option<(String, Action)>,
    /// The track that failed to start, for "retry" in the player bar.
    failed_track: Option<Track>,
    /// Why the dialog's value was refused.
    dialog_error: String,
    /// Search again once the access key has been renewed.
    search_after_key: bool,
}

impl App {
    fn new(ui: AppWindow, waveforms: Waveforms) -> Self {
        let initial = client_id::quick_client_id();
        let mut library = Library::load();
        let settings = Settings::load();
        if !settings.flag("remember-volume") {
            library.volume = 0.8;
        }
        let startup_look = settings
            .flag("look.random")
            .then(|| (SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0) as usize) % settings::LOOKS.len());
        let page = match (library.onboarded, settings.index("start.page")) {
            (false, _) => Page::Onboarding,
            (true, 1) => Page::Search,
            (true, 2) => Page::Likes,
            (true, 3) => Page::Playlists,
            (true, 4) => Page::History,
            _ => Page::Home,
        };
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|time| time.as_nanos() as u64)
            .unwrap_or(1);
        let agent = client_id::http_agent();

        Self {
            ui,
            images: Images::new(agent.clone()),
            agent,
            waveforms,
            models: Models::default(),
            lists: Vec::new(),
            sync_scheduled: false,
            client_id: initial.id,
            client_source: initial.source,
            client_warning: initial.warning,
            client_refreshing: false,
            genre_draft: library.genres.clone(),
            home: Vec::new(),
            startup_look,
            look_hour: local_hour(),
            library,
            settings,
            page,
            back: Vec::new(),
            page_seq: 0,
            query: String::new(),
            search: SearchState {
                kind: SearchKind::Tracks,
                submitted: String::new(),
                seq: 0,
                results: Loadable::Idle,
                total: None,
            },
            playback_seq: 0,
            loading_track: None,
            status: "Готово".to_string(),
            playback_error: None,
            current: None,
            sink: None,
            audio_out: None,
            queue: Vec::new(),
            queue_index: None,
            show_queue: false,
            prefetch: None,
            prefetch_seq: 0,
            radio_seq: 0,
            pending_seek: None,
            pending_cloud_likes: HashSet::new(),
            now_playing: false,
            lyrics: None,
            karaoke_shown: (-1, usize::MAX),
            current_wave: None,
            dialog: None,
            import: None,
            shown_page: (u8::MAX, 0),
            page_serial: 0,
            nav_direction: 1.0,
            toast: String::new(),
            toast_serial: 0,
            rng: seed | 1,
            sparks: Vec::new(),
            heart_at: None,
            menu_actions: Vec::new(),
            hero: None,
            marker_times: Vec::new(),
            onboarding_step: 0,
            onboarding_imports: Vec::new(),
            settings_query: String::new(),
            toast_action: None,
            failed_track: None,
            dialog_error: String::new(),
            search_after_key: false,
        }
    }

    fn schedule_sync(&mut self) {
        if self.sync_scheduled {
            return;
        }
        self.sync_scheduled = true;
        slint::Timer::single_shot(Duration::from_millis(40), || {
            with_app(|app| app.sync_scheduled = false);
        });
    }

    fn start_client_refresh(&mut self) {
        if self.client_refreshing {
            return;
        }
        self.client_refreshing = true;
        self.client_warning = None;
        std::thread::spawn(move || {
            let resolved = client_id::resolve_client_id(true);
            let _ = slint::invoke_from_event_loop(move || {
                with_app(move |app| app.handle_client(ClientIdEvent::Resolved(resolved)));
            });
        });
    }

    fn handle_client(&mut self, event: ClientIdEvent) {
        match event {
            ClientIdEvent::Resolved(resolved) => {
                self.client_id = resolved.id;
                self.client_source = resolved.source;
                self.client_warning = resolved.warning;
                self.client_refreshing = false;
                if std::mem::take(&mut self.search_after_key) {
                    self.run_search();
                }
            }
        }
    }

    /// Runs an API request on a worker thread; the result comes back to [`Self::handle_api`].
    fn fetch<F>(&self, target: Target, request: F)
    where
        F: Fn(&ureq::Agent, &str) -> anyhow::Result<Chunk> + Send + 'static,
    {
        let agent = self.agent.clone();
        let current_client_id = self.client_id.clone();
        std::thread::spawn(move || {
            let (result, new_client_id) = with_auth_retry(&agent, current_client_id, request);
            let result = result.map_err(|error| format!("{error:#}"));
            let _ = slint::invoke_from_event_loop(move || {
                with_app(move |app| {
                    if let Some(client_id) = new_client_id {
                        app.client_id = client_id;
                        app.client_source = "обновлён".to_string();
                        app.client_warning = None;
                    }
                    app.handle_api(target, result);
                });
            });
        });
    }

    /// Short confirmation shown as a snackbar above the player.
    fn notify(&mut self, message: impl Into<String>) {
        self.toast = message.into();
        self.toast_serial = self.toast_serial.wrapping_add(1);
        self.toast_action = None;
    }

    /// A snackbar with an action button ("Отменить", "Открыть"…).
    fn notify_with(&mut self, message: impl Into<String>, label: &str, action: Action) {
        self.notify(message);
        self.toast_action = Some((label.to_string(), action));
    }

    fn save_library(&mut self) {
        if let Err(error) = self.library.save() {
            self.playback_error = Some(format!("Не удалось сохранить библиотеку: {error:#}"));
        }
    }

    fn save_settings(&mut self) {
        if let Err(error) = self.settings.save() {
            self.notify(format!("Не удалось сохранить настройки: {error:#}"));
        }
    }

    /// The look in use: the chosen one, by time of day, or the random pick of this run.
    fn current_look(&self) -> usize {
        let s = &self.settings;
        if s.flag("look.by-time") {
            let hour = local_hour();
            return if (7..20).contains(&hour) { s.index("look.day") } else { s.index("look.night") };
        }
        self.startup_look.unwrap_or_else(|| s.index("look"))
    }

    /// Pushes the settings the interface reads into the `Theme`, `Type` and `Prefs`
    /// globals, and into the player.
    fn apply_settings(&mut self) {
        let look = self.current_look();
        let s = &self.settings;
        theme::apply(
            &self.ui,
            &theme::Options {
                look,
                mode: s.index("theme.mode"),
                accent: s.index("accent"),
                scheme: s.index("scheme"),
                contrast: s.index("theme.contrast"),
                warmth: s.number("surface.warmth"),
                spread: s.number("surface.contrast"),
                posters: s.flag("surface.posters"),
            },
        );
        self.ui
            .global::<Type>()
            .set_display_font(if s.index("font.display") == 1 { "Google Sans App" } else { "Unbounded" }.into());
        let p = self.ui.global::<Prefs>();
        p.set_look(look as i32);
        p.set_morph(s.flag("morph"));
        p.set_spin(s.flag("spin"));
        p.set_spin_period(s.number("spin.period"));
        p.set_row_height(match s.index("density") {
            0 => 60.0,
            2 => 84.0,
            _ => 72.0,
        });
        p.set_carousel_height(s.number("carousel-size"));
        p.set_wide_first(s.flag("wide-first"));
        p.set_scrollbar(s.index("scrollbar") as i32);
        p.set_text_scale(s.number("text-size") / 100.0);
        p.set_head_size(s.number("head-size"));
        p.set_head_weight(match s.index("head-weight") {
            0 => 600,
            1 => 700,
            2 => 800,
            _ => 900,
        });
        p.set_wave_style(s.index("wave.style") as i32);
        p.set_wave_bar(s.number("wave.bar"));
        p.set_wave_gap(s.number("wave.gap"));
        p.set_wave_dock_height(s.number("wave.dock-h"));
        p.set_wave_page_height(s.number("wave.page-h"));
        p.set_wave_round(s.index("wave.caps") == 1);
        p.set_wave_color(s.index("wave.color") as i32);
        p.set_wave_rest(s.number("wave.rest") / 100.0);
        p.set_wave_hover(s.flag("wave.hover"));
        p.set_live_comment(s.flag("wave.live"));
        p.set_comment_avatars(s.flag("wave.avatars"));
        p.set_dock_position(s.index("dock.pos") as i32);
        p.set_dock_tonal(s.index("dock.color") == 1);
        p.set_dock_height(s.number("dock.height"));
        p.set_dock_like(s.flag("dock.like"));
        p.set_dock_shuffle(s.flag("dock.shuffle"));
        p.set_dock_repeat(s.flag("dock.repeat"));
        p.set_dock_time(s.flag("dock.time"));
        p.set_dock_volume(s.flag("dock.volume"));
        p.set_dock_queue(s.flag("dock.queue"));
        p.set_dock_expand(s.flag("dock.expand"));
        p.set_dock_radius(match s.index("dock.shape") {
            1 => 24.0,
            2 => 0.0,
            _ => -1.0,
        });
        p.set_play_shape(s.index("play.shape") as i32);
        p.set_volume_wheel(s.flag("volume.wheel"));
        p.set_volume_step(s.number("volume.step") / 100.0);
        p.set_seek_step(s.number("seek.step"));
        p.set_full_backdrop(s.index("full.bg") as i32);
        p.set_full_dim(s.number("full.dim") / 100.0);
        p.set_full_ring(s.flag("full.ring"));
        p.set_full_spin(match s.index("full.spin") {
            0 => 0.0,
            2 => 0.4,
            _ => 0.12,
        });
        p.set_full_layout(s.index("full.layout") as i32);
        p.set_full_next(s.flag("full.next"));
        p.set_lyrics_size(s.number("lyrics.size"));
        p.set_lyrics_other(s.number("lyrics.other"));
        p.set_lyrics_past(s.number("lyrics.past") / 100.0);
        p.set_lyrics_center(s.index("lyrics.align") == 1);
        p.set_lyrics_scroll(s.flag("lyrics.scroll"));
        p.set_lyrics_seek(s.flag("lyrics.seek"));
        p.set_lyrics_dots(s.flag("lyrics.dots"));
        p.set_page_motion(s.index("motion.page") as i32);
        p.set_row_hover(s.flag("motion.row-hover"));
        p.set_wave_amplitude(s.number("motion.amp"));
        p.set_home_top(s.index("home.top") == 0);
        p.set_home_tiles(s.flag("home.tiles"));
        p.set_track_comments(s.index("track.comments") == 0);
        p.set_track_related(s.flag("track.related"));
        p.set_track_likers(s.flag("track.likers"));
        p.set_snackbars(s.flag("snackbars"));
        p.set_snack_time(s.number("snack.time"));
        if let Some(sink) = &self.sink {
            sink.set_speed(s.number("speed"));
        }
    }
    fn setting_changed(&mut self) {
        self.save_settings();
        self.apply_settings();
    }

    fn setting_toggle(&mut self, key: &str) {
        if key == "autoplay" {
            self.library.autoplay = !self.library.autoplay;
            self.save_library();
            return;
        }
        self.settings.toggle(key);
        self.setting_changed();
    }

    fn setting_pick(&mut self, key: &str, index: i32) {
        let index = index.max(0) as usize;
        let previous = self.settings.index(key);
        if key == "look" {
            self.startup_look = None;
        }
        self.settings.set(key, serde_json::Value::from(index));
        self.setting_changed();
        // A new look on the settings screen can be taken back from the snackbar.
        if key == "look" && previous != index && matches!(self.page, Page::Settings(_)) {
            let name = settings::LOOKS.get(index).copied().unwrap_or_default();
            self.notify_with(format!("Образ «{name}» применён"), "Вернуть", Action::SetSetting(key.to_string(), previous));
        }
    }

    /// A dropdown's options as a menu at (x, y).
    fn setting_menu(&mut self, key: &str, x: f32, y: f32) {
        let Some(Control::Choice(options, _)) = settings::find(key).map(|item| &item.control) else {
            return;
        };
        let current = self.settings.index(key);
        let check = self.ui.global::<Icons>().get_check();
        let entries: Vec<MenuEntry> = options
            .iter()
            .enumerate()
            .map(|(i, label)| MenuEntry {
                icon: if i == current { check.clone() } else { SharedString::new() },
                label: (*label).into(),
                group: 0,
                danger: false,
            })
            .collect();
        self.menu_actions = (0..options.len()).map(|i| Action::SetSetting(key.to_string(), i)).collect();
        let model = self.models.rows("menu", entries);
        self.ui.global::<AppState>().set_menu(model);
        self.ui.invoke_show_menu(x, y);
    }

    fn setting_command(&mut self, command: &str) {
        match command {
            "oauth-import-browser" => {
                self.notify("Ищем вход в браузере (Firefox)…");
                let agent = self.agent.clone();
                let client_id = self.client_id.clone();
                std::thread::spawn(move || {
                    let result = sc_desktop::auth::import_from_browser(&agent, &client_id);
                    let _ = slint::invoke_from_event_loop(move || {
                        with_app(move |app| match result {
                            Ok(session) => {
                                let name = session.username.unwrap_or_else(|| "пользователь".to_string());
                                let go = if session.has_go_plus { " (Go+ активен!)" } else { "" };
                                app.notify(&format!("Вход выполнен: {name}{go}"));
                                app.sync();
                            }
                            Err(err) => {
                                app.notify(&format!("{err:#}"));
                            }
                        });
                    });
                });
            }
            "oauth-paste" => {
                match sc_desktop::auth::read_clipboard_text() {
                    Some(text) if !text.trim().is_empty() => {
                        self.notify("Проверяем OAuth токен…");
                        let agent = self.agent.clone();
                        let client_id = self.client_id.clone();
                        std::thread::spawn(move || {
                            let result = sc_desktop::auth::login_with_raw_token(&agent, &client_id, &text);
                            let _ = slint::invoke_from_event_loop(move || {
                                with_app(move |app| match result {
                                    Ok(session) => {
                                        let name = session.username.unwrap_or_else(|| "пользователь".to_string());
                                        let go = if session.has_go_plus { " (Go+ активен!)" } else { "" };
                                        app.notify(&format!("Вход выполнен: {name}{go}"));
                                        app.sync();
                                    }
                                    Err(err) => {
                                        app.notify(&format!("{err:#}"));
                                    }
                                });
                            });
                        });
                    }
                    _ => self.notify("Буфер обмена пуст или не содержит текста"),
                }
            }
            "oauth-open" => {
                let _ = std::process::Command::new("cmd")
                    .args(["/C", "start", "https://soundcloud.com/signin"])
                    .spawn();
                self.notify("Открываем soundcloud.com/signin в браузере…");
            }
            "oauth-logout" => {
                let _ = sc_desktop::auth::logout();
                self.notify("Вы вышли из аккаунта");
                self.sync();
            }
            "oauth-import-likes" => {
                self.import_likes_from_soundcloud();
            }
            "reset-like-target" => {
                self.library.like_target = 0;
                self.save_library();
                self.notify("Выбор места для лайков сброшен — приложение снова будет спрашивать");
            }
            "oauth-test-impersonate" => {
                if sc_desktop::auth::get_token().is_none() {
                    self.notify("Сначала выполните вход в аккаунт SoundCloud");
                    return;
                }
                self.notify("Проверяем создание тестового плейлиста в SoundCloud…");
                let client_id = self.client_id.clone();
                std::thread::spawn(move || {
                    let title = "SC Desktop DataDome Test";
                    let result = sc_desktop::impersonate::create_remote_playlist(&client_id, title, "private", &[]);
                    let _ = slint::invoke_from_event_loop(move || {
                        with_app(move |app| match result {
                            Ok(val) => {
                                let id = val.get("id").and_then(|v| v.as_u64());
                                app.notify(&format!("Запись работает. Тестовый плейлист создан (ID: {:?})", id));
                                if let Some(pl_id) = id {
                                    let cid = client_id.clone();
                                    std::thread::spawn(move || {
                                        let del_url = format!("https://api-v2.soundcloud.com/playlists/{pl_id}?client_id={cid}");
                                        let _ = sc_desktop::impersonate::execute_impersonated_request("DELETE", &del_url, None);
                                    });
                                }
                            }
                            Err(err) => {
                                app.notify(&format!("Ошибка DataDome: {err:#}"));
                            }
                        });
                    });
                });
            }
            "refresh-key" => {
                self.start_client_refresh();
                self.notify("Получаем свежий ключ доступа…");
            }
            "clear-images" => {
                self.images.clear();
                self.notify("Обложки загрузятся заново");
            }
            "open-data" => {
                if let Some(dir) = client_id::app_dir() {
                    let _ = std::process::Command::new("explorer").arg(dir).spawn();
                }
            }
            "clear-history" => {
                self.library.history.clear();
                self.save_library();
                self.notify("История очищена");
            }
            "soon" => self.notify("Появится в следующих обновлениях"),
            "reset" => {
                self.dialog = Some(Dialog::Reset);
                self.ui.global::<AppState>().set_dialog_message(
                    "Цвет, формы, шрифты, звук и поведение вернутся к исходным. Лайки, история и плейлисты останутся.".into(),
                );
            }
            _ => {}
        }
    }

    fn open_settings(&mut self, category: i32) {
        let category = category.clamp(-1, settings::CATEGORIES as i32 - 1);
        if !matches!(self.page, Page::Settings(_)) {
            self.back.clear();
        }
        self.nav_direction = 1.0;
        self.page = Page::Settings(category);
    }
    fn rebuild_home(&mut self) {
        self.home = self
            .library
            .genres
            .iter()
            .map(|genre| (genre.clone(), Loadable::Idle))
            .collect();
    }

    fn ensure_home_loaded(&mut self) {
        if !matches!(self.page, Page::Home) {
            return;
        }
        let mut idle = Vec::new();
        for (genre, state) in &mut self.home {
            if matches!(state, Loadable::Idle) {
                *state = Loadable::Loading;
                idle.push(genre.clone());
            }
        }
        for genre in idle {
            let tag = genre.clone();
            self.fetch(Target::Genre(genre), move |agent, client_id| {
                api::genre_tracks(agent, client_id, &tag, GENRE_LIMIT).map(tracks)
            });
        }
    }

    /// Looks up the lyrics of the current track (answers are cached on disk).
    fn ensure_lyrics(&mut self) {
        let Some(current) = &self.current else {
            return;
        };
        if self.lyrics.as_ref().is_some_and(|(id, _)| *id == current.track.id) {
            return;
        }
        // A text the user added wins over every source (the source enum only tags it;
        // sync_lyrics labels it as the user's own).
        if let Some(text) = self.library.user_lyrics.get(&current.track.id) {
            let lines = sc_desktop::lyrics::parse_lrc_lines(text);
            let lyrics = if lines.is_empty() { api::Lyrics::Plain(text.clone()) } else { api::Lyrics::Synced(lines) };
            self.lyrics = Some((current.track.id, Loadable::Ready(Some((lyrics, api::LyricsSource::Lrclib)))));
            return;
        }
        let track = current.track.clone();
        self.lyrics = Some((track.id, Loadable::Loading));
        self.fetch(Target::Lyrics(track.id), move |agent, _| {
            let found = api::lyrics(agent, &track.title, track.artist(), track.duration)?;
            Ok(Chunk::new(Results::Lyrics(found)))
        });
    }

    /// Loads the waveform of the track that is playing, for the player bar.
    fn ensure_current_wave(&mut self) {
        let Some(current) = &self.current else {
            return;
        };
        if self.current_wave.is_some_and(|(id, _)| id == current.track.id) {
            return;
        }
        let track_id = current.track.id;
        let waveform_url = current.track.waveform_url.clone();
        self.current_wave = Some((track_id, false));
        self.waveforms.borrow_mut().remove(&CURRENT_WAVE_KEY);
        self.fetch(Target::CurrentWave(track_id), move |agent, client_id| {
            let url = match &waveform_url {
                Some(url) => url.clone(),
                None => api::track(agent, client_id, track_id)?
                    .waveform_url
                    .ok_or_else(|| anyhow::anyhow!("у трека нет волны"))?,
            };
            Ok(Chunk::new(Results::Waveform(api::waveform(agent, &url)?)))
        });
    }

    fn finish_onboarding(&mut self, keep_selection: bool) {
        if keep_selection && self.genre_draft != self.library.genres {
            self.library.genres = self.genre_draft.clone();
            self.rebuild_home();
        }
        self.library.onboarded = true;
        self.save_library();
        self.page = Page::Home;
        self.back.clear();
        self.onboarding_step = 0;
        self.onboarding_imports.clear();
        self.import = None;
    }

    /// "Retry" on an error: loads again what failed.
    fn retry(&mut self, what: &str) {
        match what {
            "home" => {
                for (_, state) in &mut self.home {
                    if matches!(state, Loadable::Failed(_)) {
                        *state = Loadable::Idle;
                    }
                }
            }
            "search" => self.run_search(),
            "key" => {
                if !self.search.submitted.is_empty() {
                    self.search.results = Loadable::Loading;
                }
                self.search_after_key = true;
                self.start_client_refresh();
            }
            "comments" => {
                if let Page::Track(page) = &mut self.page {
                    page.comments = Paged::default();
                }
                self.load_track_comments(false);
            }
            "page" => match &mut self.page {
                Page::Artist(page) => {
                    page.sections.remove(&page.tab);
                    self.load_artist_section(false);
                }
                Page::Playlist(PlaylistPage { tracks, .. }) | Page::Radio(RadioPage { tracks, .. }) => {
                    *tracks = Loadable::Idle;
                    self.load_page();
                }
                _ => {}
            },
            "playback" => {
                if let Some(track) = self.failed_track.clone() {
                    self.start_play(track);
                }
            }
            _ => {}
        }
    }

    /// Opens the open track or profile on soundcloud.com in the browser.
    fn open_web(&mut self) {
        let url = match &self.page {
            Page::Track(page) => page.track.permalink_url.clone(),
            Page::Artist(page) => page.user.permalink_url.clone(),
            _ => None,
        };
        match url {
            Some(url) if url.starts_with("https://") => {
                let _ = std::process::Command::new("explorer").arg(url).spawn();
            }
            _ => self.notify("Ссылка на SoundCloud ещё не загрузилась"),
        }
    }

    /// Keeps `text` (LRC or plain) as the current track's lyrics.
    fn set_user_lyrics(&mut self, text: String) {
        let Some(current) = &self.current else {
            return;
        };
        let text = text.trim().to_string();
        if text.is_empty() {
            self.notify("Текст пустой");
            return;
        }
        self.library.user_lyrics.insert(current.track.id, text);
        self.save_library();
        // Picked up by ensure_lyrics on the next sync.
        self.lyrics = None;
        self.notify("Текст сохранён для этого трека");
    }

    fn lyrics_paste(&mut self) {
        match sc_desktop::auth::read_clipboard_text() {
            Some(text) if !text.trim().is_empty() => self.set_user_lyrics(text),
            _ => self.notify("Скопируйте текст песни, затем нажмите «Вставить текст»"),
        }
    }

    fn lyrics_file(&mut self) {
        if self.current.is_none() {
            return;
        }
        let Some(path) = pick_file("Текст песни (*.lrc, *.txt)", "*.lrc;*.txt") else {
            return;
        };
        match std::fs::read(&path) {
            Ok(bytes) => {
                let text = String::from_utf8(bytes)
                    .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned());
                self.set_user_lyrics(text.trim_start_matches('\u{feff}').to_string());
            }
            Err(error) => self.notify(format!("Не удалось прочитать файл: {error}")),
        }
    }

    /// Moves between the first-run steps; the import step brings its link form.
    fn onboarding_go(&mut self, step: i32) {
        if self.library.onboarded {
            return;
        }
        self.onboarding_step = step.clamp(0, 4);
        if self.onboarding_step == 3 && self.import.is_none() {
            self.ui.global::<AppState>().set_import_link(SharedString::new());
            self.import = Some(ImportForm::default());
        }
    }

    fn start_search(&mut self) {
        let query = self.query.trim().to_string();
        // On the settings screens the field searches the settings.
        if matches!(self.page, Page::Settings(_)) {
            self.settings_query = query;
            self.page = Page::Settings(if self.settings_query.is_empty() { -1 } else { -2 });
            self.reset_focus();
            return;
        }
        if query.is_empty() {
            return;
        }
        self.library.push_search(&query);
        self.save_library();
        self.search.submitted = query;
        if !matches!(self.page, Page::Search) {
            self.navigate(Tab::Search);
        }
        self.run_search();
        self.reset_focus();
    }

    fn run_search(&mut self) {
        if self.search.submitted.is_empty() {
            return;
        }
        self.search.seq = self.search.seq.wrapping_add(1);
        self.search.results = Loadable::Loading;
        self.search.total = None;

        let query = self.search.submitted.clone();
        let target = Target::Search(self.search.seq);
        match self.search.kind {
            SearchKind::Tracks => self.fetch(target, move |agent, client_id| {
                api::search(agent, client_id, &query, SEARCH_LIMIT).map(tracks)
            }),
            SearchKind::Artists => self.fetch(target, move |agent, client_id| {
                api::search_users(agent, client_id, &query, SEARCH_LIMIT)
                    .map(|response| chunk(response, Results::Users))
            }),
            SearchKind::Playlists => self.fetch(target, move |agent, client_id| {
                api::search_playlists(agent, client_id, &query, SEARCH_LIMIT)
                    .map(|response| chunk(response, Results::Playlists))
            }),
        }
    }

    fn navigate(&mut self, tab: Tab) {
        // Tabs further down the rail come in from the right, those above from the left.
        let position = |tab: Option<Tab>| TABS.iter().position(|item| Some(*item) == tab);
        self.nav_direction = match (position(self.current_tab()), position(Some(tab))) {
            (Some(from), Some(to)) if to < from => -1.0,
            _ => 1.0,
        };
        self.page = match tab {
            Tab::Home => Page::Home,
            Tab::Search => Page::Search,
            Tab::Likes => {
                self.auto_sync_soundcloud_likes();
                Page::Likes
            }
            Tab::Playlists => Page::Playlists,
            Tab::History => Page::History,
        };
        self.back.clear();
        if tab == Tab::Search {
            let weak = self.ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(30), move || {
                if let Some(ui) = weak.upgrade() {
                    ui.invoke_focus_search();
                }
            });
        }
    }

    /// Identity of the open page, so a change of page (not just of tab) is noticed.
    fn page_key(&self) -> (u8, u64) {
        match &self.page {
            Page::Onboarding => (0, 0),
            Page::Home => (1, 0),
            Page::Search => (2, 0),
            Page::Likes => (3, 0),
            Page::History => (4, 0),
            Page::Artist(page) => (5, page.user.id),
            Page::Playlist(page) => (6, page.playlist.id),
            Page::Track(page) => (7, page.track.id),
            Page::Playlists => (8, 0),
            Page::LocalPlaylist(id) => (9, *id),
            Page::Radio(page) => (10, page.seed.id),
            Page::Settings(category) => (11, *category as u64),
        }
    }

    fn current_tab(&self) -> Option<Tab> {
        match self.page {
            Page::Home => Some(Tab::Home),
            Page::Search => Some(Tab::Search),
            Page::Likes => Some(Tab::Likes),
            Page::Playlists | Page::LocalPlaylist(_) => Some(Tab::Playlists),
            Page::History => Some(Tab::History),
            _ => None,
        }
    }

    fn open_page(&mut self, page: Page) {
        self.nav_direction = 1.0;
        let previous = std::mem::replace(&mut self.page, page);
        self.back.push(previous);
        self.load_page();
    }

    fn go_back(&mut self) {
        if let Some(previous) = self.back.pop() {
            self.nav_direction = -1.0;
            self.page = previous;
            self.load_page();
        }
    }

    /// Starts loading an artist/playlist/track page that has not loaded yet.
    fn load_page(&mut self) {
        self.page_seq = self.page_seq.wrapping_add(1);
        let seq = self.page_seq;
        match &mut self.page {
            Page::Artist(page) if page.sections.is_empty() => {
                page.seq = seq;
                let user_id = page.user.id;
                self.fetch(Target::Profile(seq), move |agent, client_id| {
                    let user = api::user(agent, client_id, user_id)?;
                    Ok(Chunk::new(Results::Profile(Box::new(user))))
                });
                self.load_artist_section(false);
            }
            Page::Playlist(page) if matches!(page.tracks, Loadable::Idle) => {
                page.seq = seq;
                page.tracks = Loadable::Loading;
                let playlist_id = page.playlist.id;
                self.fetch(Target::Page(seq), move |agent, client_id| {
                    let playlist = api::playlist(agent, client_id, playlist_id)?;
                    Ok(Chunk::new(Results::Tracks(playlist.tracks)))
                });
            }
            Page::Radio(page) if matches!(page.tracks, Loadable::Idle) => {
                page.seq = seq;
                page.tracks = Loadable::Loading;
                let seed = page.seed.clone();
                self.fetch(Target::Page(seq), move |agent, client_id| {
                    let related = api::related_tracks(agent, client_id, seed.id, RADIO_PAGE_LIMIT)?;
                    let mut tracks = vec![seed.clone()];
                    tracks.extend(related.collection.into_iter().filter(|track| track.id != seed.id));
                    Ok(Chunk::new(Results::Tracks(tracks)))
                });
            }
            Page::Track(page) if matches!(page.waveform, Loadable::Idle) => {
                page.seq = seq;
                page.waveform = Loadable::Loading;
                page.markers = Loadable::Loading;
                page.related = Loadable::Loading;
                page.playlists = Loadable::Loading;
                page.likers = Loadable::Loading;
                let track_id = page.track.id;
                let waveform_url = page.track.waveform_url.clone();

                self.fetch(Target::Track(seq, TrackPart::Details), move |agent, client_id| {
                    let track = api::track(agent, client_id, track_id)?;
                    Ok(Chunk::new(Results::Track(Box::new(track))))
                });
                self.fetch(Target::Track(seq, TrackPart::Waveform), move |agent, client_id| {
                    // Tracks from some lists lack the waveform URL; the full track has it.
                    let url = match &waveform_url {
                        Some(url) => url.clone(),
                        None => api::track(agent, client_id, track_id)?
                            .waveform_url
                            .ok_or_else(|| anyhow::anyhow!("у трека нет волны"))?,
                    };
                    Ok(Chunk::new(Results::Waveform(api::waveform(agent, &url)?)))
                });
                self.fetch(Target::Track(seq, TrackPart::Markers), move |agent, client_id| {
                    // The web player shows every timestamped comment on the waveform,
                    // so page through them all (capped) instead of using the list page.
                    let mut markers = Vec::new();
                    let mut next: Option<String> = None;
                    for _ in 0..MARKER_PAGES {
                        let page: SearchResponse<Comment> = api::track_section(
                            agent,
                            client_id,
                            track_id,
                            TrackSection::Comments,
                            MARKER_PAGE_SIZE,
                            next.as_deref(),
                        )?;
                        markers.extend(page.collection.into_iter().filter(|c| c.timestamp.is_some()));
                        match page.next_href {
                            Some(href) => next = Some(href),
                            None => break,
                        }
                    }
                    Ok(Chunk::new(Results::Comments(markers)))
                });
                for (part, section) in [
                    (TrackPart::Related, TrackSection::Related),
                    (TrackPart::Playlists, TrackSection::Playlists),
                    (TrackPart::Likers, TrackSection::Likers),
                ] {
                    self.fetch(Target::Track(seq, part), move |agent, client_id| {
                        fetch_track_section(agent, client_id, track_id, section, SIDE_LIMIT, None)
                    });
                }
                self.load_track_comments(false);
            }
            _ => {}
        }
    }

    /// Loads the open profile tab, or its next page when `more` is set.
    fn load_artist_section(&mut self, more: bool) {
        let Page::Artist(page) = &mut self.page else {
            return;
        };
        let (seq, section, user_id) = (page.seq, page.tab, page.user.id);
        let Some(next) = start_paged(page.sections.entry(section).or_default(), more) else {
            return;
        };
        self.fetch(Target::Section(seq, section, more), move |agent, client_id| {
            fetch_section(agent, client_id, user_id, section, next.as_deref())
        });
    }

    /// Loads the comments of the open track page, or their next page when `more` is set.
    fn load_track_comments(&mut self, more: bool) {
        let Page::Track(page) = &mut self.page else {
            return;
        };
        let (seq, track_id) = (page.seq, page.track.id);
        let Some(next) = start_paged(&mut page.comments, more) else {
            return;
        };
        self.fetch(Target::Track(seq, TrackPart::Comments(more)), move |agent, client_id| {
            let section = TrackSection::Comments;
            fetch_track_section(agent, client_id, track_id, section, COMMENTS_LIMIT, next.as_deref())
        });
    }

    fn track_page_mut(&mut self, seq: u64) -> Option<&mut TrackPage> {
        std::iter::once(&mut self.page)
            .chain(self.back.iter_mut())
            .find_map(|page| match page {
                Page::Track(page) if page.seq == seq => Some(page),
                _ => None,
            })
    }

    fn artist_page_mut(&mut self, seq: u64) -> Option<&mut ArtistPage> {
        std::iter::once(&mut self.page)
            .chain(self.back.iter_mut())
            .find_map(|page| match page {
                Page::Artist(page) if page.seq == seq => Some(page),
                _ => None,
            })
    }

    fn reset_focus(&self) {
        self.ui.invoke_reset_focus();
    }

    fn open_dialog(&mut self, dialog: Dialog, text: String) {
        self.dialog = Some(dialog);
        self.dialog_error.clear();
        self.ui.global::<AppState>().set_dialog_text(text.into());
        let weak = self.ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(30), move || {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_focus_dialog();
            }
        });
    }

    fn apply(&mut self, action: Action) {
        self.reset_focus();
        match action {
            Action::Play(tracks, index) => self.play_from(tracks, index),
            Action::Shuffle(tracks) => {
                self.queue = tracks;
                shuffle(&mut self.queue, &mut self.rng);
                self.play_index(0);
            }
            Action::PlayNext(track) => {
                let at = self.queue_index.map(|index| index + 1).unwrap_or(0);
                self.queue.insert(at.min(self.queue.len()), track);
                self.notify("Добавлено: играет следующим");
                self.prefetch_upcoming();
            }
            Action::Enqueue(track) => {
                self.queue.push(track);
                self.notify("Добавлено в очередь");
                self.prefetch_upcoming();
            }
            Action::ToggleLike(track) => {
                if self.pending_cloud_likes.contains(&track.id) {
                    self.notify("Лайк ещё обрабатывается SoundCloud…");
                    return;
                }
                if self.library.is_liked(track.id) {
                    if self.library.is_soundcloud_liked(track.id) {
                        self.set_soundcloud_like(track, false);
                    } else {
                        self.library.remove_like(track.id);
                        self.notify("Убрано из избранного");
                        self.save_library();
                        self.sync();
                    }
                } else {
                    match self.library.like_target {
                        1 => {
                            self.library.likes.insert(0, track.clone());
                            if let Some((at, when)) = self.heart_at {
                                if when.elapsed() < Duration::from_secs(1) {
                                    self.heart_burst(at);
                                }
                            }
                            self.notify_with("Добавлено в локальные лайки", "Отменить", Action::ToggleLike(track.clone()));
                            self.save_library();
                            self.sync();
                        }
                        2 => {
                            self.set_soundcloud_like(track, true);
                        }
                        _ => {
                            self.ui.global::<AppState>().set_dialog_remember(false);
                            self.dialog = Some(Dialog::LikeTarget(track));
                            self.sync();
                        }
                    }
                }
            }
            Action::Radio(track) => {
                let seed = track.id;
                self.queue = vec![track.clone()];
                self.play_index(0);
                self.start_radio(seed, false);
                self.open_page(Page::Radio(RadioPage {
                    seed: track,
                    seq: 0,
                    tracks: Loadable::Idle,
                }));
            }
            Action::CreatePlaylist(track) => {
                let name = format!("Мой плейлист {}", self.library.playlists.len() + 1);
                let id = self.library.create_playlist(&name);
                self.library.add_to_playlist(id, &track);
                self.notify_with(format!("Добавлено в «{name}»"), "Открыть", Action::OpenLocalPlaylist(id));
                self.save_library();
            }
            Action::OpenCreate => {
                let name = format!("Мой плейлист {}", self.library.playlists.len() + 1);
                self.open_dialog(Dialog::Create, name);
            }
            Action::AddToPlaylist(id, track) => {
                let name = self.library.playlist(id).map(|playlist| playlist.name.clone()).unwrap_or_default();
                let message = if self.library.add_to_playlist(id, &track) {
                    format!("Добавлено в «{name}»")
                } else {
                    format!("Уже есть в «{name}»")
                };
                if matches!(self.page, Page::LocalPlaylist(open) if open == id) {
                    self.notify(message);
                } else {
                    self.notify_with(message, "Открыть", Action::OpenLocalPlaylist(id));
                }
                self.save_library();
            }
            Action::RemoveFromPlaylist(id, track_id) => {
                self.library.remove_from_playlist(id, track_id);
                self.save_library();
            }
            Action::OpenLocalPlaylist(id) => self.open_page(Page::LocalPlaylist(id)),
            Action::StartRename(id) => {
                let name = self.library.playlist(id).map(|playlist| playlist.name.clone()).unwrap_or_default();
                self.open_dialog(Dialog::Rename(id), name);
            }
            Action::CloseDialog => self.dialog = None,
            Action::DeletePlaylist(id) => self.open_dialog(Dialog::Delete(id), String::new()),
            Action::ToggleImport => {
                self.import = match self.import.take() {
                    Some(_) => None,
                    None => {
                        self.ui.global::<AppState>().set_import_link(SharedString::new());
                        Some(ImportForm::default())
                    }
                };
            }
            Action::StartImport => {
                let link = self.ui.global::<AppState>().get_import_link().trim().to_string();
                let Some(form) = &mut self.import else {
                    return;
                };
                if link.is_empty() || form.busy {
                    return;
                }
                form.busy = true;
                form.error = None;
                self.fetch(Target::Import, move |agent, client_id| {
                    let playlist = api::playlist_from_link(agent, client_id, &link)?;
                    Ok(Chunk::new(Results::Playlists(vec![playlist])))
                });
            }
            Action::OpenArtist(user) => self.open_page(Page::Artist(ArtistPage {
                user,
                seq: 0,
                tab: UserSection::TopTracks,
                sections: HashMap::new(),
            })),
            Action::OpenPlaylist(playlist) => self.open_page(Page::Playlist(PlaylistPage {
                playlist,
                seq: 0,
                tracks: Loadable::Idle,
            })),
            Action::Navigate(tab) => self.navigate(tab),
            Action::SetSetting(key, index) => self.setting_pick(&key, index as i32),
            Action::Back => self.go_back(),
            Action::SearchKind(kind) => {
                if self.search.kind != kind {
                    self.search.kind = kind;
                    self.run_search();
                }
            }
            Action::OpenTrack(track) => self.open_page(Page::Track(TrackPage {
                track,
                seq: 0,
                waveform: Loadable::Idle,
                markers: Loadable::Idle,
                comments: Paged::default(),
                related: Loadable::Idle,
                playlists: Loadable::Idle,
                likers: Loadable::Idle,
                expanded: false,
                revealed: None,
            })),
            Action::PlayAt(tracks, position) => {
                let Some(first) = tracks.first() else {
                    return;
                };
                if self.current_id() == Some(first.id) {
                    self.try_seek(position);
                    if let Some(sink) = &self.sink {
                        sink.play();
                    }
                } else {
                    self.pending_seek = Some((first.id, position));
                    self.play_from(tracks, 0);
                }
            }
            Action::TogglePlayback => self.toggle_playback(),
            Action::SearchFor(query) => {
                self.query = query.clone();
                self.ui.global::<AppState>().set_query(query.into());
                self.start_search();
            }
            Action::ExpandDescription => {
                if let Page::Track(page) = &mut self.page {
                    page.expanded = !page.expanded;
                }
            }
            Action::MoreComments => self.load_track_comments(true),
            Action::ArtistTab(section) => {
                if let Page::Artist(page) = &mut self.page {
                    page.tab = section;
                }
                self.load_artist_section(false);
            }
            Action::LoadMore => self.load_artist_section(true),
            Action::JumpTo(index) => self.play_index(index),
            Action::EditGenres => {
                self.genre_draft = self.library.genres.clone();
                self.onboarding_step = 1;
                self.page = Page::Onboarding;
                self.back.clear();
            }
        }
    }

    fn dialog_submit(&mut self) {
        let text = self.ui.global::<AppState>().get_dialog_text().trim().to_string();
        let named = matches!(self.dialog, Some(Dialog::Create) | Some(Dialog::Rename(_)));
        if named && text.is_empty() {
            self.dialog_error = "Название не может быть пустым".to_string();
            return;
        }
        self.dialog_error.clear();
        match self.dialog {
            Some(Dialog::Create) => {
                let id = self.library.create_playlist(&text);
                self.save_library();
                self.dialog = None;
                self.open_page(Page::LocalPlaylist(id));
            }
            Some(Dialog::Rename(id)) => {
                self.library.rename_playlist(id, &text);
                self.save_library();
                self.dialog = None;
            }
            Some(Dialog::Delete(id)) => {
                self.dialog = None;
                self.library.delete_playlist(id);
                self.save_library();
                // Leave the deleted playlist's page; stay on the tab otherwise.
                if matches!(self.page, Page::LocalPlaylist(open) if open == id) {
                    self.navigate(Tab::Playlists);
                }
                self.notify("Плейлист удалён");
            }
            Some(Dialog::Reset) => {
                self.dialog = None;
                self.settings.reset();
                self.save_settings();
                self.apply_settings();
                self.notify("Настройки сброшены");
            }
            Some(Dialog::LikeTarget(_)) | None => {}
        }
        self.reset_focus();
    }

    // ---------- Lists ----------

    fn entry(&self, list: i32, index: i32) -> Option<Entry> {
        self.lists.get(list as usize)?.get(index as usize).cloned()
    }

    fn entry_track(&self, list: i32, index: i32) -> Option<Track> {
        match self.entry(list, index)? {
            Entry::Track { queue, index } => queue.get(index).cloned(),
            Entry::Queued(index) => self.queue.get(index).cloned(),
            _ => None,
        }
    }

    /// The tracks of a list, in order.
    fn list_tracks(&self, list: i32) -> Vec<Track> {
        let Some(entries) = self.lists.get(list as usize) else {
            return Vec::new();
        };
        entries
            .iter()
            .find_map(|entry| match entry {
                Entry::Track { queue, .. } => Some(queue.to_vec()),
                _ => None,
            })
            .unwrap_or_default()
    }

    fn row_activate(&mut self, list: i32, index: i32) {
        match self.entry(list, index) {
            // "Только этот трек" plays the track alone instead of the list from it.
            Some(Entry::Track { queue, index }) if self.settings.index("click") == 1 => {
                if let Some(track) = queue.get(index).cloned() {
                    self.apply(Action::Play(vec![track], 0));
                }
            }
            Some(Entry::Track { queue, index }) => self.apply(Action::Play(queue.to_vec(), index)),
            Some(Entry::User(user)) => self.apply(Action::OpenArtist(user)),
            Some(Entry::Playlist(playlist)) => self.apply(Action::OpenPlaylist(playlist)),
            Some(Entry::Local(id)) => self.apply(Action::OpenLocalPlaylist(id)),
            Some(Entry::Queued(index)) => self.apply(Action::JumpTo(index)),
            Some(Entry::Header) | None => {}
        }
    }

    fn row_open(&mut self, list: i32, index: i32) {
        if let Some(track) = self.entry_track(list, index) {
            self.apply(Action::OpenTrack(track));
        }
    }

    fn row_action(&mut self, list: i32, index: i32, which: i32) {
        let Some(Entry::Local(id)) = self.entry(list, index) else {
            return;
        };
        let action = match which {
            0 => {
                let tracks = self.library.playlist(id).map(|playlist| playlist.tracks.clone()).unwrap_or_default();
                Action::Play(tracks, 0)
            }
            1 => Action::StartRename(id),
            2 => Action::DeletePlaylist(id),
            3 => {
                self.export_local_playlist_to_soundcloud(id);
                return;
            }
            _ => return,
        };
        self.apply(action);
    }

    fn export_local_playlist_to_soundcloud(&mut self, local_playlist_id: u64) {
        if sc_desktop::auth::get_token().is_none() {
            self.notify("Для экспорта в SoundCloud требуется войти в аккаунт (Настройки -> Сеть)");
            return;
        }
        let Some(pl) = self.library.playlist(local_playlist_id).cloned() else {
            return;
        };
        let title = pl.name.clone();
        let track_ids: Vec<u64> = pl.tracks.iter().map(|t| t.id).collect();
        let count = track_ids.len();
        self.notify(&format!("Экспорт «{title}» ({count} треков) в SoundCloud…"));

        let client_id = self.client_id.clone();
        std::thread::spawn(move || {
            let result = sc_desktop::impersonate::create_remote_playlist(&client_id, &title, "public", &track_ids);
            let _ = slint::invoke_from_event_loop(move || {
                with_app(move |app| match result {
                    Ok(val) => {
                        let remote_id = val.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                        app.notify(&format!("Плейлист «{title}» опубликован в SoundCloud (ID: {remote_id})!"));
                    }
                    Err(err) => {
                        app.notify(&format!("Ошибка экспорта: {err:#}"));
                    }
                });
            });
        });
    }

    fn import_likes_from_soundcloud(&mut self) {
        let session = sc_desktop::auth::get_session();
        let Some((uid, _)) = session.as_ref().and_then(|s| s.user_id.zip(s.token.as_ref())) else {
            self.notify("Сначала выполните вход в аккаунт SoundCloud (Настройки -> Аккаунт)");
            return;
        };

        self.notify("Загружаем лайки из профиля SoundCloud…");
        let agent = self.agent.clone();
        let client_id = self.client_id.clone();

        std::thread::spawn(move || {
            let result = sc_desktop::api::fetch_all_user_likes(&agent, &client_id, uid);
            let _ = slint::invoke_from_event_loop(move || {
                with_app(move |app| match result {
                    Ok(cloud_tracks) => {
                        let total = cloud_tracks.len();
                        app.library.soundcloud_likes = cloud_tracks;
                        app.library.likes.retain(|local| {
                            !app.library.soundcloud_likes.iter().any(|cloud| cloud.id == local.id)
                        });
                        app.save_library();
                        app.sync();
                        app.notify(&format!("Синхронизировано {total} лайков из SoundCloud"));
                    }
                    Err(err) => {
                        app.notify(&format!("Ошибка импорта лайков: {err:#}"));
                    }
                });
            });
        });
    }

    fn auto_sync_soundcloud_likes(&mut self) {
        let session = sc_desktop::auth::get_session();
        let Some((uid, _)) = session.as_ref().and_then(|s| s.user_id.zip(s.token.as_ref())) else {
            return;
        };
        let agent = self.agent.clone();
        let client_id = self.client_id.clone();
        std::thread::spawn(move || {
            if let Ok(cloud_tracks) = sc_desktop::api::fetch_all_user_likes(&agent, &client_id, uid) {
                let _ = slint::invoke_from_event_loop(move || {
                    with_app(move |app| {
                        if !cloud_tracks.is_empty() {
                            app.library.soundcloud_likes = cloud_tracks;
                            app.library.likes.retain(|local| {
                                !app.library.soundcloud_likes.iter().any(|cloud| cloud.id == local.id)
                            });
                            app.save_library();
                            app.sync();
                        }
                    });
                });
            }
        });
    }

    fn set_soundcloud_like(&mut self, track: Track, liked: bool) {
        let Some(uid) = sc_desktop::auth::get_session()
            .filter(|session| session.token.is_some())
            .and_then(|session| session.user_id) else {
            self.notify("Для лайков SoundCloud сначала войдите в аккаунт");
            return;
        };
        if !self.pending_cloud_likes.insert(track.id) {
            self.notify("Лайк ещё обрабатывается SoundCloud…");
            return;
        }
        self.notify(if liked { "Добавляем лайк в SoundCloud…" } else { "Убираем лайк из SoundCloud…" });
        let client_id = self.client_id.clone();
        std::thread::spawn(move || {
            let result = if liked {
                sc_desktop::impersonate::like_track(&client_id, uid, track.id)
            } else {
                sc_desktop::impersonate::unlike_track(&client_id, uid, track.id)
            };
            let _ = slint::invoke_from_event_loop(move || {
                with_app(move |app| {
                    app.pending_cloud_likes.remove(&track.id);
                    if sc_desktop::auth::get_session().and_then(|session| session.user_id) != Some(uid) {
                        return;
                    }
                    match result {
                        Ok(_) => {
                            if liked {
                                if !app.library.is_soundcloud_liked(track.id) {
                                    app.library.soundcloud_likes.insert(0, track.clone());
                                }
                                app.notify_with("Добавлено в лайки SoundCloud", "Отменить", Action::ToggleLike(track));
                            } else {
                                app.library.remove_like(track.id);
                                app.notify("Убрано из лайков SoundCloud");
                            }
                            app.save_library();
                            app.sync();
                        }
                        Err(error) => app.notify(&format!("Лайк не изменён: {error:#}")),
                    }
                });
            });
        });
    }

    fn handle_like_choice(&mut self, choice: i32) {
        let track = match self.dialog.take() {
            Some(Dialog::LikeTarget(track)) => track,
            _ => return,
        };
        let remember = self.ui.global::<AppState>().get_dialog_remember();
        if remember && (choice == 1 || choice == 2) {
            self.library.like_target = choice as u8;
        }
        if choice == 1 {
            if !self.library.is_local_liked(track.id) {
                self.library.likes.insert(0, track.clone());
            }
            self.notify_with("Добавлено в локальные лайки", "Отменить", Action::ToggleLike(track.clone()));
        } else if choice == 2 {
            self.set_soundcloud_like(track.clone(), true);
        }
        if let Some((at, when)) = self.heart_at {
            if when.elapsed() < Duration::from_secs(1) {
                self.heart_burst(at);
            }
        }
        self.save_library();
        self.sync();
    }

    fn open_menu(&mut self, list: i32, index: i32, x: f32, y: f32) {
        let Some(track) = self.entry_track(list, index) else {
            return;
        };
        let icons = self.ui.global::<Icons>();
        let liked = self.library.is_liked(track.id);
        let mut items: Vec<(SharedString, String, Action)> = vec![
            (icons.get_next(), "Играть следующим".into(), Action::PlayNext(track.clone())),
            (icons.get_queue(), "Добавить в очередь".into(), Action::Enqueue(track.clone())),
            (icons.get_radio(), "Радио по треку".into(), Action::Radio(track.clone())),
            (icons.get_person(), "Перейти к артисту".into(), Action::OpenArtist(track.user.clone())),
            (
                if liked { icons.get_heart() } else { icons.get_heart_filled() },
                if liked { "Убрать из избранного" } else { "В избранное" }.into(),
                Action::ToggleLike(track.clone()),
            ),
        ];
        // shortcut: one item per playlist, no submenu; fine for a handful of playlists.
        for playlist in &self.library.playlists {
            items.push((
                icons.get_playlist_add(),
                format!("В «{}»", playlist.name),
                Action::AddToPlaylist(playlist.id, track.clone()),
            ));
        }
        items.push((icons.get_library(), "В новый плейлист".into(), Action::CreatePlaylist(track.clone())));
        if let Page::LocalPlaylist(id) = self.page {
            items.push((
                icons.get_playlist_remove(),
                "Убрать из плейлиста".into(),
                Action::RemoveFromPlaylist(id, track.id),
            ));
        }
        // Groups as in the design: playback, the track's artist and like, playlists; the
        // removal from the open playlist stands apart in red.
        let removable = matches!(self.page, Page::LocalPlaylist(_));
        let count = items.len();
        let entries: Vec<MenuEntry> = items
            .iter()
            .enumerate()
            .map(|(i, (icon, label, _))| {
                let danger = removable && i == count - 1;
                MenuEntry {
                    icon: icon.clone(),
                    label: label.into(),
                    group: if danger { 3 } else if i < 3 { 0 } else if i < 5 { 1 } else { 2 },
                    danger,
                }
            })
            .collect();
        self.menu_actions = items.into_iter().map(|(_, _, action)| action).collect();
        let model = self.models.rows("menu", entries);
        self.ui.global::<AppState>().set_menu(model);
        self.ui.invoke_show_menu(x, y);
    }

    fn hero_play(&mut self) {
        let Some((track, recent)) = self.hero.clone() else {
            return;
        };
        if self.current_id() == Some(track.id) {
            self.apply(Action::TogglePlayback);
        } else {
            self.apply(Action::Play(recent, 0));
        }
    }

    /// The track with its related tracks after it, so playback continues naturally.
    fn track_queue(page: &TrackPage) -> Vec<Track> {
        let mut queue = vec![page.track.clone()];
        if let Loadable::Ready(Results::Tracks(related)) = &page.related {
            queue.extend(related.iter().filter(|track| track.id != page.track.id).cloned());
        }
        queue
    }

    fn track_toggle(&mut self) {
        let Page::Track(page) = &self.page else {
            return;
        };
        if self.current_id() == Some(page.track.id) {
            self.apply(Action::TogglePlayback);
        } else {
            let queue = Self::track_queue(page);
            self.apply(Action::Play(queue, 0));
        }
    }

    fn track_duration(&self, track: &Track) -> Duration {
        match &self.current {
            Some(current) if current.track.id == track.id => current.duration,
            _ => Duration::from_millis(track.duration),
        }
    }

    fn track_seek(&mut self, fraction: f32) {
        let Page::Track(page) = &self.page else {
            return;
        };
        let at = self.track_duration(&page.track).mul_f32(fraction.clamp(0.0, 1.0));
        self.seek_track_page(at);
    }

    fn seek_track_page(&mut self, at: Duration) {
        let Page::Track(page) = &self.page else {
            return;
        };
        let queue = Self::track_queue(page);
        self.apply(Action::PlayAt(queue, at));
    }

    fn track_action(&mut self, which: i32) {
        let Page::Track(page) = &self.page else {
            return;
        };
        let track = page.track.clone();
        self.apply(match which {
            0 => Action::ToggleLike(track),
            1 => Action::Radio(track),
            2 => Action::PlayNext(track),
            _ => Action::Enqueue(track),
        });
    }

    fn track_comment(&self, index: i32) -> Option<Comment> {
        let Page::Track(page) = &self.page else {
            return None;
        };
        match &page.comments.results {
            Loadable::Ready(Results::Comments(comments)) => comments.get(index.max(0) as usize).cloned(),
            _ => None,
        }
    }

    // ---------- Playback ----------

    fn play_from(&mut self, tracks: Vec<Track>, index: usize) {
        if tracks.is_empty() {
            return;
        }
        self.queue = tracks;
        if self.library.shuffle {
            // Keep the chosen track first and shuffle the rest after it.
            let last = self.queue.len() - 1;
            self.queue.swap(0, index.min(last));
            shuffle(&mut self.queue[1..], &mut self.rng);
            self.play_index(0);
        } else {
            self.play_index(index);
        }
    }

    fn play_index(&mut self, index: usize) {
        let Some(track) = self.queue.get(index).cloned() else {
            return;
        };
        self.queue_index = Some(index);
        self.start_play(track);
    }

    fn next_index(&self) -> Option<usize> {
        let index = self.queue_index?;
        if index + 1 < self.queue.len() {
            Some(index + 1)
        } else if self.library.repeat == Repeat::All && !self.queue.is_empty() {
            Some(0)
        } else {
            None
        }
    }

    /// What plays when the current track ends on its own.
    fn auto_next_index(&self) -> Option<usize> {
        if self.library.repeat == Repeat::One {
            self.queue_index
        } else {
            self.next_index()
        }
    }

    fn play_next(&mut self, automatic: bool) {
        let index = if automatic { self.auto_next_index() } else { self.next_index() };
        if let Some(index) = index {
            self.play_index(index);
            return;
        }

        let seed = self
            .queue_index
            .and_then(|index| self.queue.get(index))
            .or(self.queue.last())
            .map(|track| track.id);
        match seed {
            Some(seed) if self.library.autoplay => self.start_radio(seed, true),
            _ if automatic => self.notify("Очередь закончилась"),
            _ => self.notify("Это последний трек в очереди"),
        }
    }

    fn play_previous(&mut self) {
        let position = self.position();
        match self.queue_index {
            Some(index) if index > 0 && position < Duration::from_secs_f32(self.settings.number("back.restart")) => {
                self.play_index(index - 1)
            }
            _ => {
                if let Some(sink) = &self.sink {
                    let _ = sink.try_seek(Duration::ZERO);
                }
            }
        }
    }

    fn start_radio(&mut self, seed: u64, play_now: bool) {
        self.radio_seq = self.radio_seq.wrapping_add(1);
        if play_now {
            self.status = "Подбираем похожие треки…".to_string();
        }
        self.fetch(Target::Radio(self.radio_seq, play_now), move |agent, client_id| {
            api::related_tracks(agent, client_id, seed, RADIO_LIMIT).map(tracks)
        });
    }

    fn toggle_shuffle(&mut self) {
        self.library.shuffle = !self.library.shuffle;
        if self.library.shuffle {
            let start = self.queue_index.map(|index| index + 1).unwrap_or(0);
            if start < self.queue.len() {
                shuffle(&mut self.queue[start..], &mut self.rng);
                self.prefetch_upcoming();
            }
        }
        self.save_library();
    }

    fn cycle_repeat(&mut self) {
        self.library.repeat = match self.library.repeat {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        };
        self.prefetch_upcoming();
        self.save_library();
    }

    fn start_play(&mut self, track: Track) {
        self.playback_seq = self.playback_seq.wrapping_add(1);
        let seq = self.playback_seq;

        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.current = None;
        self.playback_error = None;
        self.failed_track = Some(track.clone());

        if let Some((id, audio)) = self.prefetch.take() {
            if id == track.id {
                self.loading_track = None;
                self.handle_ready(track, audio);
                return;
            }
        }

        self.loading_track = Some(track.id);
        self.status = format!("Загружаем «{}»…", track.title);

        let agent = self.agent.clone();
        let current_client_id = self.client_id.clone();
        std::thread::spawn(move || playback_worker(agent, current_client_id, track, seq));
    }

    /// Downloads and decodes the upcoming track in the background so it starts instantly.
    fn prefetch_upcoming(&mut self) {
        if !self.settings.flag("prefetch") {
            return;
        }
        let Some(track) = self.auto_next_index().and_then(|index| self.queue.get(index)) else {
            return;
        };
        if self.current.is_none() || self.prefetch.as_ref().is_some_and(|(id, _)| *id == track.id) {
            return;
        }

        self.prefetch = None;
        self.prefetch_seq = self.prefetch_seq.wrapping_add(1);
        let seq = self.prefetch_seq;
        let track = track.clone();
        let agent = self.agent.clone();
        let current_client_id = self.client_id.clone();
        std::thread::spawn(move || {
            if let Ok(audio) = fetch_audio(&agent, &current_client_id, &track, |_| {}) {
                send_playback(PlaybackEvent::Prefetched {
                    seq,
                    track_id: track.id,
                    audio,
                });
            }
        });
    }

    fn toggle_playback(&mut self) {
        let Some(sink) = &self.sink else {
            return;
        };
        if sink.is_paused() {
            sink.play();
            self.status = "Играет".to_string();
        } else {
            sink.pause();
            self.status = "Пауза".to_string();
        }
    }

    fn stop_playback(&mut self) {
        self.playback_seq = self.playback_seq.wrapping_add(1);
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.current = None;
        self.loading_track = None;
        self.status = "Остановлено".to_string();
    }

    fn try_seek(&self, target: Duration) {
        if let Some(sink) = &self.sink {
            let speed = self.settings.number("speed");
            let pos = if speed > 0.0 && (speed - 1.0).abs() > 0.001 {
                target.div_f64(speed as f64)
            } else {
                target
            };
            let _ = sink.try_seek(pos);
        }
    }

    fn seek_fraction(&mut self, fraction: f32) {
        if let Some(current) = &self.current {
            self.try_seek(current.duration.mul_f32(fraction.clamp(0.0, 1.0)));
        }
    }

    /// Jumps `seconds` forward (or back, when negative) within the track.
    fn seek_by(&mut self, seconds: f32) {
        if let Some(current) = &self.current {
            let now = self.position().as_secs_f32();
            let to = (now + seconds).clamp(0.0, current.duration.as_secs_f32());
            self.try_seek(Duration::from_secs_f32(to));
        }
    }

    fn lyric_seek(&mut self, index: i32) {
        let Some((_, Loadable::Ready(Some((api::Lyrics::Synced(lines), _))))) = &self.lyrics else {
            return;
        };
        if let Some(line) = lines.get(index.max(0) as usize) {
            self.try_seek(Duration::from_millis(line.at));
        }
    }

    fn ensure_audio(&mut self) -> Result<(), String> {
        if self.audio_out.is_none() {
            match OutputStream::try_default() {
                Ok((stream, handle)) => self.audio_out = Some((stream, handle)),
                Err(error) => return Err(format!("Не удалось открыть аудиовыход: {error}")),
            }
        }
        Ok(())
    }

    fn handle_ready(&mut self, track: Track, audio: DecodedAudio) {
        if let Err(error) = self.ensure_audio() {
            self.loading_track = None;
            self.playback_error = Some(error);
            self.status = "Нет аудиовыхода".to_string();
            return;
        }
        let handle = &self.audio_out.as_ref().expect("audio output is initialized").1;
        let sink = match Sink::try_new(handle) {
            Ok(sink) => sink,
            Err(error) => {
                self.loading_track = None;
                self.playback_error = Some(format!("Не удалось создать аудиопоток: {error}"));
                self.status = "Ошибка аудиовыхода".to_string();
                return;
            }
        };

        let DecodedAudio {
            samples,
            sample_rate,
            channels,
            duration,
        } = audio;

        sink.set_volume(volume_gain(self.library.volume));
        sink.set_speed(self.settings.number("speed"));
        sink.append(SamplesBuffer::new(channels, sample_rate, samples));
        self.sink = Some(sink);
        self.current = Some(CurrentTrack { track: track.clone(), duration });
        if let Some((track_id, position)) = self.pending_seek.take() {
            if track_id == track.id {
                self.try_seek(position);
            }
        }
        if let Some(sink) = &self.sink {
            sink.play();
        }

        if self.settings.flag("history") {
            self.library.push_history(&track, unix_now());
        }
        self.save_library();
        self.loading_track = None;
        self.status = "Играет".to_string();
        self.prefetch_upcoming();
    }

    fn handle_playback(&mut self, event: PlaybackEvent) {
        match event {
            PlaybackEvent::Stage { seq, text } => {
                if seq == self.playback_seq {
                    self.status = text;
                }
            }
            PlaybackEvent::Ready { seq, track, audio } => {
                if seq == self.playback_seq {
                    self.handle_ready(*track, audio);
                }
            }
            PlaybackEvent::Error { seq, message } => {
                if seq == self.playback_seq {
                    self.loading_track = None;
                    self.playback_error = Some(message);
                    self.status = "Ошибка воспроизведения".to_string();
                }
            }
            PlaybackEvent::Prefetched { seq, track_id, audio } => {
                if seq == self.prefetch_seq {
                    self.prefetch = Some((track_id, audio));
                }
            }
        }
    }

    fn handle_api(&mut self, target: Target, result: Fetched) {
        match target {
            Target::Search(seq) => {
                if seq != self.search.seq {
                    return;
                }
                match result {
                    Ok(chunk) => {
                        self.search.results = Loadable::Ready(chunk.results);
                        self.search.total = chunk.total;
                    }
                    Err(error) => self.search.results = Loadable::Failed(error),
                }
            }
            Target::Profile(seq) => {
                if let (Some(page), Ok(Chunk { results: Results::Profile(user), .. })) =
                    (self.artist_page_mut(seq), result)
                {
                    page.user = *user;
                }
            }
            Target::Section(seq, section, more) => {
                if let Some(page) = self.artist_page_mut(seq) {
                    finish_paged(page.sections.entry(section).or_default(), result, more);
                }
            }
            Target::Import => {
                let Some(form) = &mut self.import else {
                    return;
                };
                form.busy = false;
                match result {
                    Ok(Chunk {
                        results: Results::Playlists(mut found),
                        ..
                    }) if !found.is_empty() => {
                        let playlist = found.remove(0);
                        let name = if playlist.title.trim().is_empty() {
                            "Импорт из SoundCloud".to_string()
                        } else {
                            playlist.title.clone()
                        };
                        let id = self.library.create_playlist(&name);
                        for track in &playlist.tracks {
                            self.library.add_to_playlist(id, track);
                        }
                        self.save_library();
                        // On the first run the step lists what came in and takes more links.
                        if matches!(self.page, Page::Onboarding) {
                            self.onboarding_imports.push((name, playlist.tracks.len()));
                            self.ui.global::<AppState>().set_import_link(SharedString::new());
                            return;
                        }
                        self.import = None;
                        self.notify(format!("Импортировано: {} треков", playlist.tracks.len()));
                        self.open_page(Page::LocalPlaylist(id));
                    }
                    Ok(_) => form.error = Some("SoundCloud не вернул плейлист".to_string()),
                    Err(error) => form.error = Some(error),
                }
            }
            Target::CurrentWave(track_id) => {
                if let Some((id, ready)) = &mut self.current_wave {
                    if *id == track_id {
                        if let Ok(Chunk {
                            results: Results::Waveform(samples),
                            ..
                        }) = result
                        {
                            self.waveforms.borrow_mut().insert(CURRENT_WAVE_KEY, samples);
                            *ready = true;
                        }
                    }
                }
            }
            Target::Lyrics(track_id) => {
                if let Some((id, state)) = &mut self.lyrics {
                    if *id == track_id {
                        *state = match result {
                            Ok(Chunk {
                                results: Results::Lyrics(lyrics),
                                ..
                            }) => Loadable::Ready(lyrics),
                            Ok(_) => Loadable::Failed("неожиданный тип ответа".to_string()),
                            Err(error) => Loadable::Failed(error),
                        };
                    }
                }
            }
            Target::Track(seq, part) => {
                let Some(page) = self.track_page_mut(seq) else {
                    return;
                };
                match part {
                    TrackPart::Details => {
                        if let Ok(Chunk {
                            results: Results::Track(track),
                            ..
                        }) = result
                        {
                            page.track = *track;
                        }
                    }
                    TrackPart::Waveform => {
                        page.waveform = match result {
                            Ok(Chunk {
                                results: Results::Waveform(samples),
                                ..
                            }) => Loadable::Ready(samples),
                            Ok(_) => Loadable::Failed("неожиданный тип ответа".to_string()),
                            Err(error) => Loadable::Failed(error),
                        };
                    }
                    TrackPart::Markers => {
                        page.markers = match result {
                            Ok(Chunk {
                                results: Results::Comments(comments),
                                ..
                            }) => Loadable::Ready(comments),
                            Ok(_) => Loadable::Failed("неожиданный тип ответа".to_string()),
                            Err(error) => Loadable::Failed(error),
                        };
                    }
                    TrackPart::Comments(more) => {
                        let count = |paged: &Paged| match &paged.results {
                            Loadable::Ready(Results::Comments(comments)) => comments.len(),
                            _ => 0,
                        };
                        let before = count(&page.comments);
                        finish_paged(&mut page.comments, result, more);
                        if more && count(&page.comments) > before {
                            page.revealed = Some(before);
                        }
                    }
                    TrackPart::Related => page.related = into_results(result),
                    TrackPart::Playlists => page.playlists = into_results(result),
                    TrackPart::Likers => page.likers = into_results(result),
                }
            }
            Target::Genre(genre) => {
                if let Some((_, slot)) = self.home.iter_mut().find(|(name, _)| *name == genre) {
                    *slot = into_tracks(result);
                }
            }
            Target::Page(seq) => {
                // The page may already be in the back stack; it should still get its data.
                let slot = std::iter::once(&mut self.page)
                    .chain(self.back.iter_mut())
                    .find_map(|page| match page {
                        Page::Playlist(page) if page.seq == seq => Some(&mut page.tracks),
                        Page::Radio(page) if page.seq == seq => Some(&mut page.tracks),
                        _ => None,
                    });
                if let Some(slot) = slot {
                    *slot = into_tracks(result);
                }
            }
            Target::Radio(seq, play_now) => {
                if seq != self.radio_seq {
                    return;
                }
                match into_tracks(result) {
                    Loadable::Ready(related) => {
                        let start = self.queue.len();
                        for track in related {
                            if !self.queue.iter().any(|queued| queued.id == track.id) {
                                self.queue.push(track);
                            }
                        }
                        if self.queue.len() == start {
                            self.notify("Похожих треков не нашлось");
                        } else if play_now {
                            self.play_index(start);
                        } else {
                            self.prefetch_upcoming();
                        }
                    }
                    Loadable::Failed(error) => self.playback_error = Some(error),
                    _ => {}
                }
            }
        }
    }

    fn current_id(&self) -> Option<u64> {
        self.current.as_ref().map(|current| current.track.id)
    }

    fn is_paused(&self) -> bool {
        self.sink.as_ref().map(|sink| sink.is_paused()).unwrap_or(false)
    }

    fn position(&self) -> Duration {
        let raw = self.sink.as_ref().map(|sink| sink.get_pos()).unwrap_or_default();
        let speed = self.settings.number("speed");
        let pos = if speed > 0.0 && (speed - 1.0).abs() > 0.001 {
            raw.mul_f64(speed as f64)
        } else {
            raw
        };
        if let Some(current) = &self.current {
            pos.min(current.duration)
        } else {
            pos
        }
    }

    fn close_now_playing(&mut self) {
        self.now_playing = false;
        let window = self.ui.window();
        if window.is_fullscreen() {
            window.set_fullscreen(false);
        }
    }

    /// Hearts and sparks bursting out of a point (liking a track).
    fn heart_burst(&mut self, at: (f32, f32)) {
        // "Ничего" turns the burst off.
        if self.settings.index("burst") == 3 {
            return;
        }
        let count = self.settings.number("burst.count").round().max(1.0) as usize;
        let colors = theme::burst_colors(&self.ui);
        for index in 0..count {
            // Spread around the circle with jitter, biased upwards.
            let angle = index as f32 / count as f32 * TAU + random(&mut self.rng) * 0.5;
            let speed = 140.0 + random(&mut self.rng) * 220.0;
            let heart = index % 3 != 0;
            let size = if heart {
                10.0 + random(&mut self.rng) * 8.0
            } else {
                2.5 + random(&mut self.rng) * 2.5
            };
            self.sparks.push(Spark {
                from: at,
                velocity: (angle.cos() * speed, (angle.sin() - 0.6) * speed),
                born: Instant::now(),
                size: if heart { size } else { size * 2.0 },
                color: colors[index % colors.len()],
                heart,
            });
        }
    }

    // ---------- Frame tick ----------

    /// Moves what moves by itself: playback position, live comment, lyrics, the heart
    /// burst, the end of a track. Returns whether the rest of the interface needs a sync.
    fn tick(&mut self) -> bool {
        let mut changed = false;
        // "Менять по времени суток": switch looks when the hour crosses the boundary.
        if self.settings.flag("look.by-time") {
            let hour = local_hour();
            if hour != self.look_hour {
                self.look_hour = hour;
                self.apply_settings();
            }
        }
        let ui = self.ui.clone_strong();
        let state = ui.global::<AppState>();

        // A track that played to its end.
        let finished = self.sink.as_ref().map(|sink| sink.empty()).unwrap_or(false);
        if finished && self.current.is_some() {
            self.current = None;
            self.sink = None;
            self.play_next(true);
            changed = true;
        }
        if self.now_playing && self.current.is_none() && self.loading_track.is_none() {
            self.close_now_playing();
            changed = true;
        }

        let position = self.position();
        if let Some(current) = &self.current {
            let total = current.duration.as_secs_f64();
            let progress = if total > 0.0 { (position.as_secs_f64() / total).clamp(0.0, 1.0) } else { 0.0 };
            state.set_progress(progress as f32);
            state.set_position_text(format_duration(position).into());
            state.set_duration_text(format_duration(current.duration).into());
            if state.get_playing() == self.is_paused() {
                changed = true;
            }
        }

        // Waveform progress and the live comment on the open track page.
        let mut live = None;
        if let Page::Track(page) = &self.page {
            if self.current_id() == Some(page.track.id) {
                let total = self.track_duration(&page.track).as_millis().max(1) as f32;
                let now = position.as_millis() as u64;
                state.set_track_progress((now as f32 / total).clamp(0.0, 1.0));
                if !self.is_paused() {
                    let comments: &[Comment] = match (&page.markers, &page.comments.results) {
                        (Loadable::Ready(markers), _) => markers,
                        (_, Loadable::Ready(Results::Comments(comments))) => comments,
                        _ => &[],
                    };
                    live = comments
                        .iter()
                        .filter_map(|comment| Some((comment.timestamp?, comment)))
                        .filter(|(at, _)| *at <= now && now - at < 5_000)
                        .max_by_key(|(at, _)| *at)
                        .map(|(at, comment)| (at as f32 / total, comment.clone()));
                }
            } else {
                state.set_track_progress(-1.0);
            }
        }
        match live {
            Some((at, comment)) => {
                let scale = ui.window().scale_factor();
                let avatar = self.images.get(comment.user.avatar_url.as_deref(), (20.0 * scale) as u32);
                state.set_live_visible(true);
                state.set_live_at(at);
                state.set_live_name(comment.user.username.into());
                state.set_live_body(one_line(&comment.body).into());
                state.set_live_avatar(avatar);
            }
            None => state.set_live_visible(false),
        }

        // The synced lyric line being sung.
        if let Some((id, Loadable::Ready(Some((api::Lyrics::Synced(lines), _))))) = &self.lyrics {
            if self.current_id() == Some(*id) {
                let now = position.as_millis() as u64;
                let active = lines.iter().rposition(|line| line.at <= now).map(|i| i as i32).unwrap_or(-1);
                state.set_lyrics_active(active);

                // Word by word: what is sung, the word being sung, and how far it faded in.
                let line = (active >= 0).then(|| &lines[active as usize]).filter(|line| !line.words.is_empty());
                state.set_lyrics_karaoke(line.is_some());
                if let Some(line) = line {
                    let started = line.words.iter().take_while(|word| word.start <= now).count();
                    if self.karaoke_shown != (active, started) {
                        self.karaoke_shown = (active, started);
                        state.set_lyrics_sung(line.first_words(started.saturating_sub(1)).into());
                        state.set_lyrics_singing(line.first_words(started).into());
                    }
                    // A quick fade, not one stretched over a held note.
                    let progress = match started.checked_sub(1).map(|i| &line.words[i]) {
                        Some(word) => {
                            let span = (word.end - word.start).clamp(1, 320) as f32;
                            ((now - word.start) as f32 / span).clamp(0.0, 1.0)
                        }
                        None => 0.0,
                    };
                    state.set_lyrics_word_fade(progress);
                }
            }
        }

        // Heart burst: air drag slows the throw, gravity pulls down.
        self.sparks.retain(|spark| spark.born.elapsed().as_secs_f32() < PARTICLE_LIFE);
        if !self.sparks.is_empty() || state.get_particles().row_count() > 0 {
            let particles: Vec<Particle> = self
                .sparks
                .iter()
                .map(|spark| {
                    let age = spark.born.elapsed().as_secs_f32();
                    let fade = (1.0 - age / PARTICLE_LIFE).powf(1.5);
                    let drag = (1.0 - (-3.0 * age).exp()) / 3.0;
                    let grow = shapes::mix(0.6, 1.0, ease_out_back((age / 0.2).min(1.0)));
                    Particle {
                        x: spark.from.0 + spark.velocity.0 * drag,
                        y: spark.from.1 + spark.velocity.1 * drag + 0.5 * GRAVITY * age * age * 0.4,
                        size: spark.size * grow,
                        color: spark.color.with_alpha(fade),
                        heart: spark.heart,
                    }
                })
                .collect();
            let model = self.models.rows("particles", particles);
            state.set_particles(model);
        }

        let window = ui.window();
        state.set_maximized(window.is_maximized());
        state.set_fullscreen(window.is_fullscreen());
        changed
    }

    // ---------- Sync ----------

    /// Pushes the whole state into the interface. Rows update in place, so this is
    /// cheap enough to run after every event.
    fn sync(&mut self) {
        self.ensure_home_loaded();
        self.ensure_current_wave();
        // Looked up as soon as a track starts, so the full-screen view opens with them ready.
        self.ensure_lyrics();

        let ui = self.ui.clone_strong();
        let state = ui.global::<AppState>();
        let motion = ui.global::<Motion>();

        let key = self.page_key();
        if key != self.shown_page {
            self.shown_page = key;
            self.page_serial = self.page_serial.wrapping_add(1);
            motion.set_page_direction(self.nav_direction);
            state.set_page_key(self.page_serial);
        }

        let tab = match self.current_tab() {
            Some(tab) => TABS.iter().position(|item| *item == tab).unwrap_or(0) as i32,
            None => -1,
        };
        let next_label = self
            .next_index()
            .and_then(|index| self.queue.get(index))
            .map(|next| format!("{} — {}", next.title, next.artist()))
            .unwrap_or_default();

        self.lists.clear();
        let scale = ui.window().scale_factor();
        let mut ctx = RowCtx {
            images: &mut self.images,
            models: &mut self.models,
            lists: &mut self.lists,
            library: &self.library,
            scale,
            current: self.current.as_ref().map(|current| current.track.id),
            playing: !self.sink.as_ref().map(|sink| sink.is_paused()).unwrap_or(false),
            loading: self.loading_track,
        };

        state.set_tab(tab);
        state.set_can_go_back(!self.back.is_empty());
        state.set_client_warning(self.client_warning.clone().unwrap_or_default().into());

        let kind = match &self.page {
            Page::Onboarding => PageKind::Onboarding,
            Page::Home => PageKind::Home,
            Page::Search => PageKind::Search,
            Page::Likes => PageKind::Likes,
            Page::History => PageKind::History,
            Page::Artist(_) => PageKind::Artist,
            Page::Playlist(_) => PageKind::Playlist,
            Page::Track(_) => PageKind::Track,
            Page::Playlists => PageKind::Playlists,
            Page::LocalPlaylist(_) => PageKind::LocalPlaylist,
            Page::Radio(_) => PageKind::Radio,
            Page::Settings(_) => PageKind::Settings,
        };
        state.set_page(kind);

        match &self.page {
            Page::Onboarding => {
                let chips: Vec<Chip> = GENRES
                    .iter()
                    .map(|genre| Chip {
                        label: genre_title(genre).into(),
                        selected: self.genre_draft.iter().any(|chosen| chosen == genre),
                    })
                    .collect();
                state.set_genres(ctx.models.rows("genres", chips));
                state.set_genres_selected(!self.genre_draft.is_empty());
                state.set_onboarded(self.library.onboarded);
                state.set_key_busy(self.client_refreshing);
                state.set_key_warning(self.client_warning.clone().unwrap_or_default().into());
                state.set_key_source(self.client_source.clone().into());
                state.set_onboarding_step(if self.library.onboarded { 1 } else { self.onboarding_step });
                state.set_settings_look(self.settings.index("look") as i32);
                let genres = self.genre_draft.len();
                state.set_onboarding_summary_genres(
                    if genres == 0 { String::new() } else { format!("{genres} {}", plural(genres, "жанр", "жанра", "жанров")) }.into(),
                );
                let playlists = self.onboarding_imports.len();
                state.set_onboarding_summary_playlists(
                    if playlists == 0 {
                        String::new()
                    } else {
                        format!("{playlists} {}", plural(playlists, "плейлист", "плейлиста", "плейлистов"))
                    }
                    .into(),
                );
                let mut imported: Vec<Imported> = self
                    .onboarding_imports
                    .iter()
                    .map(|(name, count)| Imported {
                        title: name.clone().into(),
                        meta: format!("{count} {}", plural(*count, "трек", "трека", "треков")).into(),
                        busy: false,
                    })
                    .collect();
                if self.import.as_ref().is_some_and(|form| form.busy) {
                    imported.push(Imported {
                        title: state.get_import_link(),
                        meta: "Загружаем треки…".into(),
                        busy: true,
                    });
                }
                state.set_onboarding_imports(ctx.models.rows("onboarding-imports", imported));
                state.set_import_busy(self.import.as_ref().is_some_and(|form| form.busy));
                state.set_import_error(
                    self.import.as_ref().and_then(|form| form.error.clone()).unwrap_or_default().into(),
                );
            }
            Page::Home => {
                self.hero = sync_home(&mut ctx, &state, &self.home, self.current.as_ref());
                state.set_likes_count((self.library.likes.len() + self.library.soundcloud_likes.len()) as i32);
            }
            Page::Search => {
                let chips: Vec<Chip> = GENRES
                    .iter()
                    .map(|genre| Chip { label: genre_title(genre).into(), selected: false })
                    .collect();
                state.set_genres(ctx.models.rows("genres", chips));
                state.set_search_query(self.search.submitted.clone().into());
                state.set_search_kind(SEARCH_KINDS.iter().position(|kind| *kind == self.search.kind).unwrap_or(0) as i32);
                state.set_search_total(self.search.total.map(api::format_count).unwrap_or_default().into());
                state.set_search_idle(matches!(self.search.results, Loadable::Idle));
                state.set_search_key_failed(matches!(
                    &self.search.results,
                    Loadable::Failed(error) if error.contains("status code 401")
                ));
                let recent: Vec<SharedString> = self.library.recent_searches.iter().map(SharedString::from).collect();
                state.set_recent_searches(ctx.models.rows("recent-searches", recent));
                let listing = ctx.listing("search", &self.search.results, "", "Ищем…");
                state.set_search(listing);
            }
            Page::Likes => {
                let total_tracks = self.library.soundcloud_likes.len() + self.library.likes.len();
                let total_ms: u64 = self.library.soundcloud_likes.iter().chain(self.library.likes.iter()).map(|t| t.duration).sum();
                state.set_list_title("Лайки".into());
                state.set_list_count(if total_tracks == 0 { String::new() } else { total_tracks.to_string() }.into());
                let meta = if !self.library.soundcloud_likes.is_empty() && !self.library.likes.is_empty() {
                    format!("{} треков ({} SoundCloud, {} локально) · {}", total_tracks, self.library.soundcloud_likes.len(), self.library.likes.len(), api::format_duration_ms(total_ms))
                } else if !self.library.soundcloud_likes.is_empty() {
                    format!("{} треков · {} · синхронизировано с SoundCloud", total_tracks, api::format_duration_ms(total_ms))
                } else {
                    format!("{} треков · {} · только на этом компьютере", total_tracks, api::format_duration_ms(total_ms))
                };
                state.set_list_meta(meta.into());

                let mut rows: Vec<Row> = Vec::new();
                let mut entries: Vec<Entry> = Vec::new();

                let mut all_tracks = Vec::with_capacity(total_tracks);
                all_tracks.extend(self.library.likes.iter().cloned());
                all_tracks.extend(self.library.soundcloud_likes.iter().cloned());
                let queue = Rc::new(all_tracks);

                if !self.library.likes.is_empty() {
                    rows.push(Row {
                        kind: RowKind::Header,
                        title: "Локальные".into(),
                        subtitle: format!("{}", self.library.likes.len()).into(),
                        ..Default::default()
                    });
                    entries.push(Entry::Header);

                    for (index, track) in self.library.likes.iter().enumerate() {
                        rows.push(ctx.track_row(track, false));
                        entries.push(Entry::Track {
                            queue: queue.clone(),
                            index,
                        });
                    }
                }

                if !self.library.soundcloud_likes.is_empty() {
                    rows.push(Row {
                        kind: RowKind::Header,
                        title: "Из Soundcloud".into(),
                        subtitle: format!("{}", self.library.soundcloud_likes.len()).into(),
                        ..Default::default()
                    });
                    entries.push(Entry::Header);

                    let offset = self.library.likes.len();
                    for (index, track) in self.library.soundcloud_likes.iter().enumerate() {
                        rows.push(ctx.track_row(track, false));
                        entries.push(Entry::Track {
                            queue: queue.clone(),
                            index: offset + index,
                        });
                    }
                }

                let list = ctx.register(entries);
                let listing = Listing {
                    status: Status::Ready,
                    empty: "У вас пока нет лайков".into(),
                    list,
                    rows: ctx.models.rows("collection", rows),
                    ..Default::default()
                };
                state.set_collection(listing);
            }
            Page::History => {
                let tracks = &self.library.history;
                state.set_list_title("Недавнее".into());
                state.set_list_count(if tracks.is_empty() { String::new() } else { tracks.len().to_string() }.into());
                let total: u64 = tracks.iter().map(|track| track.duration).sum();
                state.set_list_meta(
                    format!("{} треков · {} · только на этом компьютере", tracks.len(), api::format_duration_ms(total)).into(),
                );
                // By day: "Сегодня", "Вчера", then dates; tracks played before times were
                // kept go under "Раньше".
                let queue = Rc::new(tracks.clone());
                let offset = local_offset();
                let day_of = |unix: u64| (unix as i64 + offset).div_euclid(86_400);
                let today = day_of(unix_now());
                let mut rows: Vec<Row> = Vec::new();
                let mut entries: Vec<Entry> = Vec::new();
                let mut last_day: Option<Option<i64>> = None;
                for (index, track) in tracks.iter().enumerate() {
                    let day = self.library.played_at.get(&track.id).map(|at| day_of(*at));
                    if last_day != Some(day) {
                        last_day = Some(day);
                        let title = match day {
                            Some(day) if day == today => "Сегодня".to_string(),
                            Some(day) if day == today - 1 => "Вчера".to_string(),
                            Some(day) => day_title(day),
                            None => "Раньше".to_string(),
                        };
                        rows.push(Row { kind: RowKind::Header, title: title.into(), ..Default::default() });
                        entries.push(Entry::Header);
                    }
                    rows.push(ctx.track_row(track, false));
                    entries.push(Entry::Track { queue: queue.clone(), index });
                }
                let list = ctx.register(entries);
                state.set_collection(Listing {
                    status: Status::Ready,
                    list,
                    rows: ctx.models.rows("collection", rows),
                    ..Default::default()
                });
            }
            Page::Artist(page) => state.set_artist(artist_view(&mut ctx, page)),
            Page::Playlist(page) => {
                let playlist = &page.playlist;
                let mut details = String::new();
                if let Some(count) = playlist.track_count {
                    details = format!("· {count} {}", plural(count as usize, "трек", "трека", "треков"));
                }
                if let Loadable::Ready(tracks) = &page.tracks {
                    let total: u64 = tracks.iter().map(|track| track.duration).sum();
                    if total > 0 {
                        details = format!("{details} · {}", api::format_duration_ms(total)).trim_start().to_string();
                    }
                }
                let listing = ctx.loadable_tracks("collection", &page.tracks, "Плейлист пуст");
                state.set_playlist(CollectionView {
                    label: "Плейлист".into(),
                    title: playlist.title.clone().into(),
                    author: playlist.user.username.clone().into(),
                    details: details.into(),
                    cover: ctx.art(playlist.artwork().map(|url| api::image_size(url, "t300x300")).as_deref(), 204.0),
                    tone: tone(playlist.id),
                    radio: false,
                    listing,
                });
            }
            Page::Radio(page) => {
                let seed = &page.seed;
                let details = match &page.tracks {
                    Loadable::Ready(tracks) => format!("· {} треков", tracks.len()),
                    _ => String::new(),
                };
                let listing = ctx.loadable_tracks("collection", &page.tracks, "Похожих треков не нашлось");
                state.set_playlist(CollectionView {
                    label: "Радио".into(),
                    title: format!("Похожее на «{}»", seed.title).into(),
                    author: seed.artist().into(),
                    details: details.into(),
                    cover: ctx.art(seed.artwork().map(|url| api::image_size(url, "t300x300")).as_deref(), 176.0),
                    tone: tone(seed.id),
                    radio: true,
                    listing,
                });
            }
            Page::LocalPlaylist(id) => {
                let view = match self.library.playlist(*id) {
                    Some(playlist) => {
                        let total: u64 = playlist.tracks.iter().map(|track| track.duration).sum();
                        let image = playlist.tracks.first().and_then(Track::artwork).map(|url| api::image_size(url, "t300x300"));
                        let mut listing = ctx.tracks_listing("collection", &playlist.tracks, "Плейлист пуст");
                        listing.empty = "Плейлист пуст".into();
                        CollectionView {
                            label: "Мой плейлист".into(),
                            title: playlist.name.clone().into(),
                            author: SharedString::new(),
                            details: format!("{} треков · {} · на этом компьютере", playlist.tracks.len(), api::format_duration_ms(total))
                                .into(),
                            cover: ctx.art(image.as_deref(), 204.0),
                            tone: tone(playlist.id),
                            radio: false,
                            listing,
                        }
                    }
                    None => {
                        let mut listing = ctx.tracks_listing("collection", &[], "Плейлист удалён");
                        listing.empty = "Плейлист удалён".into();
                        CollectionView {
                            label: "Мой плейлист".into(),
                            title: "Плейлист удалён".into(),
                            listing,
                            ..Default::default()
                        }
                    }
                };
                state.set_playlist(view);
            }
            Page::Settings(category) => {
                state.set_settings_category(*category);
                state.set_settings_look(self.settings.index("look") as i32);
                let sections = if *category == -2 {
                    let hits = settings::search(&self.settings_query);
                    state.set_settings_query(self.settings_query.clone().into());
                    state.set_settings_hits(
                        format!("{} {}", hits.len(), plural(hits.len(), "совпадение", "совпадения", "совпадений")).into(),
                    );
                    search_sections(ctx.models, &self.settings, &self.library, &hits)
                } else {
                    settings_sections(ctx.models, &self.settings, &self.library, *category)
                };
                state.set_settings_sections(sections);
                let chips: Vec<Chip> = GENRES
                    .iter()
                    .map(|genre| Chip {
                        label: genre_title(genre).into(),
                        selected: self.library.genres.iter().any(|chosen| chosen == genre),
                    })
                    .collect();
                state.set_genres(ctx.models.rows("genres", chips));
            }
            Page::Playlists => {
                let mut rows = Vec::new();
                let mut entries = Vec::new();
                for playlist in &self.library.playlists {
                    let total: u64 = playlist.tracks.iter().map(|track| track.duration).sum();
                    rows.push(Row {
                        kind: RowKind::Local,
                        title: playlist.name.clone().into(),
                        subtitle: format!("{} треков · {}", playlist.tracks.len(), api::format_duration_ms(total)).into(),
                        art: ctx.art(
                            playlist.tracks.first().and_then(Track::artwork).map(|url| api::image_size(url, "t300x300")).as_deref(),
                            196.0,
                        ),
                        tone: tone(playlist.id),
                        has_tracks: !playlist.tracks.is_empty(),
                        ..Default::default()
                    });
                    entries.push(Entry::Local(playlist.id));
                }
                let list = ctx.register(entries);
                state.set_local_playlists(Listing {
                    status: Status::Ready,
                    empty: "Локальных плейлистов пока нет. Создайте плейлист или добавьте трек через меню ⋮ → «В новый плейлист».".into(),
                    list,
                    rows: ctx.models.rows("local-playlists", rows),
                    ..Default::default()
                });
                state.set_import_open(self.import.is_some());
                state.set_import_busy(self.import.as_ref().is_some_and(|form| form.busy));
                state.set_import_error(
                    self.import.as_ref().and_then(|form| form.error.clone()).unwrap_or_default().into(),
                );
            }
            Page::Track(page) => {
                let duration = match &self.current {
                    Some(current) if current.track.id == page.track.id => current.duration,
                    _ => Duration::from_millis(page.track.duration),
                };
                let (view, marker_times) = track_view(&mut ctx, page, duration, &self.waveforms);
                self.marker_times = marker_times;
                state.set_track(view);
            }
        }

        // Player bar: hidden until something plays, loads or fails to.
        state.set_player_visible(
            self.current.is_some()
                || self.loading_track.is_some()
                || self.playback_error.is_some()
                || self.settings.flag("dock.idle"),
        );
        state.set_has_current(self.current.is_some());
        state.set_loading(self.loading_track.is_some());
        state.set_status(self.status.clone().into());
        state.set_error(self.playback_error.clone().unwrap_or_default().into());
        state.set_playing(self.current.is_some() && ctx.playing);
        state.set_shuffle(self.library.shuffle);
        state.set_repeat(match self.library.repeat {
            Repeat::Off => 0,
            Repeat::All => 1,
            Repeat::One => 2,
        });
        state.set_volume(self.library.volume);
        state.set_queue_open(self.show_queue);
        state.set_autoplay(self.library.autoplay);
        if let Some(current) = &self.current {
            let track = &current.track;
            state.set_title(track.title.clone().into());
            state.set_artist_name(track.artist().into());
            state.set_art(ctx.art(track.artwork(), 44.0));
            let large = track.artwork().map(|url| api::image_size(url, "t500x500"));
            state.set_art_large(ctx.art(large.as_deref(), 520.0));
            // Cut to the design's cookies, so they sit on the player's soft backdrop.
            state.set_art_cookie(ctx.art_shaped(large.as_deref(), 344.0, images::Shape::Cookie(12)));
            state.set_art_cookie_small(ctx.art_shaped(track.artwork(), 96.0, images::Shape::Cookie(9)));
            // The dock's 64 px cover: a squircle at rest, a cookie-9 while playing.
            let medium = track.artwork().map(|url| api::image_size(url, "t300x300"));
            state.set_art_dock_square(ctx.art_shaped(medium.as_deref(), 64.0, images::Shape::Squircle));
            state.set_art_dock_cookie(ctx.art_shaped(medium.as_deref(), 64.0, images::Shape::Cookie(9)));
            state.set_tone(tone(track.id));
            state.set_liked(self.library.is_liked(track.id));
        }
        let wave_ready = matches!((&self.current, self.current_wave), (Some(current), Some((id, true))) if current.track.id == id);
        state.set_current_wave_key(if wave_ready { CURRENT_WAVE_KEY } else { -1 });
        state.set_next_label(next_label.into());

        // Queue panel.
        let mut rows = Vec::new();
        let mut entries = Vec::new();
        for (index, track) in self.queue.iter().enumerate() {
            let selected = self.queue_index == Some(index);
            let mut row = ctx.track_row(track, true);
            row.current = selected;
            row.playing = selected && row.playing;
            rows.push(row);
            entries.push(Entry::Queued(index));
        }
        let list = ctx.register(entries);
        state.set_queue(Listing {
            status: Status::Ready,
            list,
            rows: ctx.models.rows("queue", rows),
            ..Default::default()
        });
        state.set_queue_index(self.queue_index.map(|index| index as i32).unwrap_or(-1));

        // Full-window player and lyrics.
        state.set_now_playing(self.now_playing);
        if self.now_playing {
            sync_lyrics(&mut ctx, &state, self.current.as_ref(), self.lyrics.as_ref());
        }

        // Dialog.
        state.set_dialog(match self.dialog {
            None => DialogKind::None,
            Some(Dialog::Rename(_)) => DialogKind::Rename,
            Some(Dialog::Create) => DialogKind::Create,
            Some(Dialog::Delete(_)) => DialogKind::Delete,
            Some(Dialog::Reset) => DialogKind::Reset,
            Some(Dialog::LikeTarget(_)) => DialogKind::LikeTarget,
        });
        if let Some(Dialog::Delete(id)) = self.dialog {
            let (name, count) = self
                .library
                .playlist(id)
                .map(|playlist| (playlist.name.clone(), playlist.tracks.len()))
                .unwrap_or_default();
            state.set_dialog_message(
                format!("«{name}» и {count} треков в нём будут удалены с этого компьютера. Это нельзя отменить.").into(),
            );
        } else if let Some(Dialog::LikeTarget(ref track)) = self.dialog {
            state.set_dialog_message(format!("«{}» — {}", track.title, track.artist()).into());
        }
        state.set_dialog_error(self.dialog_error.clone().into());
        state.set_toast(self.toast.clone().into());
        state.set_toast_serial(self.toast_serial);
        state.set_toast_action(self.toast_action.as_ref().map(|(label, _)| label.clone()).unwrap_or_default().into());
        state.set_duration_ms(self.current.as_ref().map(|current| current.duration.as_millis() as f32).unwrap_or(0.0));
    }
}

/// Everything row builders need, borrowed apart from the page being shown.
struct RowCtx<'a> {
    images: &'a mut Images,
    models: &'a mut Models,
    lists: &'a mut Vec<Vec<Entry>>,
    library: &'a Library,
    scale: f32,
    current: Option<u64>,
    playing: bool,
    loading: Option<u64>,
}

impl RowCtx<'_> {
    /// Image at `url`, sized for `logical` pixels on this screen.
    fn art(&mut self, url: Option<&str>, logical: f32) -> Image {
        self.images.get(url, (logical * self.scale).round() as u32)
    }

    fn art_shaped(&mut self, url: Option<&str>, logical: f32, shape: images::Shape) -> Image {
        self.images.get_shaped(url, (logical * self.scale).round() as u32, shape)
    }

    fn register(&mut self, entries: Vec<Entry>) -> i32 {
        self.lists.push(entries);
        self.lists.len() as i32 - 1
    }

    fn track_row(&mut self, track: &Track, compact: bool) -> Row {
        let current = self.current == Some(track.id);
        Row {
            kind: RowKind::Track,
            title: if track.title.is_empty() { "Без названия".into() } else { track.title.clone().into() },
            subtitle: track.artist().into(),
            // Likes live in the row's like pill.
            plays: match (compact, track.playback_count) {
                (false, Some(plays)) => api::format_count(plays).into(),
                _ => SharedString::new(),
            },
            duration: track.duration_text().into(),
            likes: track.likes_count.map(api::format_count).unwrap_or_default().into(),
            liked: self.library.is_liked(track.id),
            current,
            playing: current && self.playing,
            loading: self.loading == Some(track.id),
            art: self.art(track.artwork(), if compact { 40.0 } else { 48.0 }),
            tone: tone(track.id),
            has_tracks: false,
        }
    }

    fn user_row(&mut self, user: &User) -> Row {
        let mut details = Vec::new();
        if let Some(followers) = user.followers_count {
            details.push(format!("{} подписчиков", api::format_count(followers)));
        }
        if let Some(count) = user.track_count {
            details.push(format!("{} треков", api::format_count(count)));
        }
        Row {
            kind: RowKind::User,
            title: user.username.clone().into(),
            subtitle: details.join(" · ").into(),
            // Shown as 168 px cards.
            art: self.art(user.avatar_url.as_deref().map(|url| api::image_size(url, "t300x300")).as_deref(), 168.0),
            ..Default::default()
        }
    }

    fn playlist_row(&mut self, playlist: &Playlist) -> Row {
        let mut details = playlist.user.username.clone();
        if let Some(count) = playlist.track_count {
            details.push_str(&format!(" · {count} треков"));
        }
        Row {
            kind: RowKind::Playlist,
            title: playlist.title.clone().into(),
            subtitle: details.into(),
            art: self.art(playlist.artwork().map(|url| api::image_size(url, "t300x300")).as_deref(), 196.0),
            tone: tone(playlist.id),
            ..Default::default()
        }
    }

    /// Rows of any kind of results, registered as one list.
    fn result_rows(&mut self, key: &str, results: &Results, compact: bool) -> (i32, ModelRc<Row>) {
        let mut rows = Vec::new();
        let mut entries = Vec::new();
        match results {
            Results::Tracks(tracks) => {
                let queue = Rc::new(tracks.clone());
                for (index, track) in tracks.iter().enumerate() {
                    rows.push(self.track_row(track, compact));
                    entries.push(Entry::Track { queue: queue.clone(), index });
                }
            }
            Results::Users(users) => {
                for user in users {
                    rows.push(self.user_row(user));
                    entries.push(Entry::User(user.clone()));
                }
            }
            Results::Playlists(playlists) => {
                for playlist in playlists {
                    rows.push(self.playlist_row(playlist));
                    entries.push(Entry::Playlist(playlist.clone()));
                }
            }
            Results::Activities(items) => {
                // Playing a track queues only the tracks of the list, in order.
                let queue: Rc<Vec<Track>> = Rc::new(items.iter().filter_map(|item| item.track.clone()).collect());
                let mut track_index = 0;
                for item in items {
                    if let Some(track) = &item.track {
                        rows.push(self.track_row(track, compact));
                        entries.push(Entry::Track {
                            queue: queue.clone(),
                            index: track_index,
                        });
                        track_index += 1;
                    } else if let Some(playlist) = &item.playlist {
                        rows.push(self.playlist_row(playlist));
                        entries.push(Entry::Playlist(playlist.clone()));
                    }
                }
            }
            _ => {}
        }
        let list = self.register(entries);
        (list, self.models.rows(key, rows))
    }

    fn listing(&mut self, key: &str, state: &Loadable<Results>, empty: &str, loading: &str) -> Listing {
        self.listing_with(key, state, empty, loading, false)
    }

    fn listing_with(&mut self, key: &str, state: &Loadable<Results>, empty: &str, loading: &str, compact: bool) -> Listing {
        let mut listing = Listing {
            empty: empty.into(),
            message: loading.into(),
            list: -1,
            ..Default::default()
        };
        match state {
            Loadable::Idle => listing.status = Status::Idle,
            Loadable::Loading => listing.status = Status::Loading,
            Loadable::Failed(error) => {
                listing.status = Status::Failed;
                listing.message = error.clone().into();
            }
            Loadable::Ready(results) => {
                let (list, rows) = self.result_rows(key, results, compact);
                listing.status = Status::Ready;
                listing.list = list;
                listing.rows = rows;
            }
        }
        listing
    }

    fn paged(&mut self, key: &str, paged: &Paged, empty: &str) -> Listing {
        let mut listing = self.listing(key, &paged.results, empty, "Загружаем…");
        if listing.status == Status::Ready {
            listing.more = paged.next.is_some();
            listing.loading_more = paged.loading_more;
            listing.error = paged.error.clone().unwrap_or_default().into();
        }
        listing
    }

    fn tracks_listing(&mut self, key: &str, tracks: &[Track], empty: &str) -> Listing {
        let (list, rows) = self.result_rows(key, &Results::Tracks(tracks.to_vec()), false);
        Listing {
            status: Status::Ready,
            empty: empty.into(),
            list,
            rows,
            ..Default::default()
        }
    }

    fn loadable_tracks(&mut self, key: &str, state: &Loadable<Vec<Track>>, empty: &str) -> Listing {
        match state {
            Loadable::Ready(tracks) => self.tracks_listing(key, tracks, empty),
            Loadable::Failed(error) => Listing {
                status: Status::Failed,
                message: error.clone().into(),
                list: -1,
                ..Default::default()
            },
            Loadable::Idle | Loadable::Loading => Listing {
                status: Status::Loading,
                message: "Загружаем треки…".into(),
                list: -1,
                ..Default::default()
            },
        }
    }

    /// Carousel cards of a shelf.
    fn cards(&mut self, key: &str, tracks: &[Track]) -> (i32, ModelRc<Card>) {
        let queue = Rc::new(tracks.to_vec());
        let mut cards = Vec::new();
        let mut entries = Vec::new();
        for (index, track) in tracks.iter().enumerate() {
            let current = self.current == Some(track.id);
            let small = track.artwork().map(|url| api::image_size(url, "t300x300"));
            let large = track.artwork().map(|url| api::image_size(url, "t500x500"));
            cards.push(Card {
                title: track.title.clone().into(),
                artist: track.artist().into(),
                art: self.art(small.as_deref(), 192.0),
                art_large: self.art(large.as_deref(), 336.0),
                tone: tone(track.id),
                current,
                playing: current && self.playing,
                loading: self.loading == Some(track.id),
            });
            entries.push(Entry::Track { queue: queue.clone(), index });
        }
        let list = self.register(entries);
        (list, self.models.rows(key, cards))
    }
}

/// Home: "Продолжить слушать", recently played, genre shelves and likes. Returns the
/// hero track with what plays along with it.
fn sync_home(
    ctx: &mut RowCtx,
    state: &AppState,
    home: &[(String, Loadable<Vec<Track>>)],
    current: Option<&CurrentTrack>,
) -> Option<(Track, Vec<Track>)> {
    // History is unique by id, but re-uploads of a song get new ids: one card per
    // title and artist.
    let mut seen = HashSet::new();
    let recent: Vec<Track> = ctx
        .library
        .history
        .iter()
        .filter(|track| seen.insert((track.title.to_lowercase(), track.artist().to_lowercase())))
        .take(SHELF_LIMIT + 1)
        .cloned()
        .collect();
    let hero = current.map(|current| current.track.clone()).or_else(|| recent.first().cloned());

    match &hero {
        Some(track) => {
            let is_current = ctx.current == Some(track.id);
            let image = track.artwork().map(|url| api::image_size(url, "t500x500"));
            state.set_hero(Hero {
                visible: true,
                title: track.title.clone().into(),
                artist: track.artist().into(),
                art: ctx.art(image.as_deref(), 390.0),
                tone: tone(track.id),
                current: is_current,
                playing: is_current && ctx.playing,
            });
        }
        None => state.set_hero(Hero::default()),
    }

    // Rows leave out the hero's track: it's already the answer to "what to play".
    let hero_id = hero.as_ref().map(|hero| hero.id);
    let without_hero = |tracks: &[Track]| -> Vec<Track> {
        tracks
            .iter()
            .filter(|track| Some(track.id) != hero_id)
            .take(SHELF_LIMIT)
            .cloned()
            .collect()
    };

    let mut shelves = Vec::new();
    let ready = |ctx: &mut RowCtx, key: String, title: String, action: &str, tracks: &[Track]| {
        let (list, cards) = ctx.cards(&key, tracks);
        Shelf {
            title: title.into(),
            action: action.into(),
            status: Status::Ready,
            message: SharedString::new(),
            list,
            cards,
        }
    };

    let shelf = without_hero(&recent);
    if !shelf.is_empty() {
        shelves.push(ready(ctx, "shelf-recent".into(), "Недавно прослушанное".into(), "", &shelf));
    }
    for (index, (genre, loadable)) in home.iter().enumerate() {
        let action = if index == 0 { "Изменить жанры" } else { "" };
        let shelf = match loadable {
            Loadable::Ready(tracks) => {
                let tracks = without_hero(tracks);
                ready(ctx, format!("shelf-{genre}"), genre_title(genre), action, &tracks)
            }
            Loadable::Failed(error) => Shelf {
                title: genre_title(genre).into(),
                action: action.into(),
                status: Status::Failed,
                message: error.clone().into(),
                list: -1,
                ..Default::default()
            },
            Loadable::Idle | Loadable::Loading => Shelf {
                title: genre_title(genre).into(),
                action: action.into(),
                status: Status::Loading,
                list: -1,
                ..Default::default()
            },
        };
        shelves.push(shelf);
    }
    let liked = without_hero(&ctx.library.likes.clone());
    if !liked.is_empty() {
        shelves.push(ready(ctx, "shelf-likes".into(), "Избранное".into(), "", &liked));
    }
    // Every genre failed: show "no connection" instead of a column of errors.
    let offline = !home.is_empty() && home.iter().all(|(_, state)| matches!(state, Loadable::Failed(_)));
    if offline {
        shelves.clear();
    }
    state.set_home_offline(offline);
    let model = ctx.models.rows("shelves", shelves);
    state.set_shelves(model);
    state.set_no_genres(home.is_empty());

    hero.map(|track| {
        let queue = if recent.first().is_some_and(|first| first.id == track.id) {
            recent.clone()
        } else {
            vec![track.clone()]
        };
        (track, queue)
    })
}

fn artist_view(ctx: &mut RowCtx, page: &ArtistPage) -> ArtistView {
    let user = &page.user;
    let location: Vec<&str> = [user.city.as_deref(), user.country_code.as_deref()]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    let stats: Vec<Stat> = [
        (user.followers_count, "подписчиков", 7),
        (user.followings_count, "подписок", 6),
        (user.track_count, "треков", 1),
        (user.playlist_count, "плейлистов", 3),
        (user.likes_count, "лайков", 5),
    ]
    .into_iter()
    .filter_map(|(count, label, tab)| {
        Some(Stat {
            value: api::format_count(count?).into(),
            label: label.into(),
            tab,
        })
    })
    .collect();

    // Popular tracks play from the header, like the web player's big play button.
    let popular_list = match page.sections.get(&UserSection::TopTracks) {
        Some(Paged {
            results: Loadable::Ready(Results::Tracks(popular)),
            ..
        }) if !popular.is_empty() => {
            let queue = Rc::new(popular.clone());
            let entries = (0..popular.len())
                .map(|index| Entry::Track { queue: queue.clone(), index })
                .collect();
            ctx.register(entries)
        }
        _ => -1,
    };

    let listing = match page.sections.get(&page.tab) {
        Some(paged) => ctx.paged("artist", paged, "Здесь пока пусто"),
        None => Listing {
            status: Status::Loading,
            list: -1,
            ..Default::default()
        },
    };
    let avatar = user.avatar_url.as_deref().map(|url| api::image_size(url, "t300x300"));
    let banner = user.banner();
    ArtistView {
        name: user.username.clone().into(),
        verified: user.verified,
        location: location.join(", ").into(),
        avatar: ctx.art(avatar.as_deref(), 128.0),
        banner: ctx.art(banner.as_deref(), 1040.0),
        stats: ctx.models.rows("artist-stats", stats),
        description: user
            .description
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(|text| clip(text, 400))
            .unwrap_or_default()
            .into(),
        tab: PROFILE_TABS.iter().position(|tab| *tab == page.tab).unwrap_or(0) as i32,
        listing,
        popular_list,
    }
}

fn track_view(ctx: &mut RowCtx, page: &TrackPage, duration: Duration, waveforms: &Waveforms) -> (TrackView, Vec<u64>) {
    let track = &page.track;
    let current = ctx.current == Some(track.id);
    let liked = ctx.library.is_liked(track.id);

    let created = track.created_at.as_deref();
    let mut meta = Vec::new();
    if let Some(date) = created.and_then(api::format_date) {
        meta.push(date);
    }
    if let Some(ago) = created.and_then(|value| api::time_ago(value, unix_now())) {
        meta.push(ago);
    }
    let stats: Vec<Stat> = [
        (track.playback_count, "прослушиваний"),
        (track.likes_count, "лайков"),
        (track.reposts_count, "репостов"),
        (track.comment_count, "комментариев"),
    ]
    .into_iter()
    .filter_map(|(count, label)| {
        Some(Stat {
            value: api::format_count(count?).into(),
            label: label.into(),
            tab: 0,
        })
    })
    .collect();
    let tags: Vec<SharedString> = track_tags(track).into_iter().map(SharedString::from).collect();

    // Waveform: the key changes once the samples are in, so the bars get redrawn.
    let seq_key = (page.seq % i32::MAX as u64) as i32;
    let waveform_key = match &page.waveform {
        Loadable::Ready(samples) => {
            waveforms.borrow_mut().entry(seq_key).or_insert_with(|| samples.clone());
            seq_key
        }
        _ => -1,
    };

    // Prefer the full set of timestamped comments; fall back to the list page.
    let comments_for_markers: &[Comment] = match (&page.markers, &page.comments.results) {
        (Loadable::Ready(markers), _) => markers,
        (_, Loadable::Ready(Results::Comments(comments))) => comments,
        _ => &[],
    };
    let total = duration.as_millis().max(1) as f32;
    let mut marker_times = Vec::new();
    let mut markers = Vec::new();
    for comment in comments_for_markers.iter().filter(|comment| comment.timestamp.is_some()).take(MARKERS_SHOWN) {
        let at = comment.timestamp.unwrap_or_default();
        marker_times.push(at);
        markers.push(Marker {
            at: (at as f32 / total).clamp(0.0, 1.0),
            avatar: ctx.art(comment.user.avatar_url.as_deref(), 18.0),
            heading: format!("{} · {}", comment.user.username, format_duration(Duration::from_millis(at))).into(),
            body: comment.body.clone().into(),
        });
    }

    let now = unix_now();
    let (comments_status, comments_message, comment_items) = match &page.comments.results {
        Loadable::Idle | Loadable::Loading => (Status::Loading, String::new(), Vec::new()),
        Loadable::Failed(error) => (Status::Failed, error.clone(), Vec::new()),
        Loadable::Ready(Results::Comments(comments)) => {
            let items = comments
                .iter()
                .map(|comment| CommentItem {
                    name: comment.user.username.clone().into(),
                    avatar: ctx.art(comment.user.avatar_url.as_deref(), 36.0),
                    stamp: comment
                        .timestamp
                        .map(|at| format!("на {}", format_duration(Duration::from_millis(at))))
                        .unwrap_or_default()
                        .into(),
                    ago: comment
                        .created_at
                        .as_deref()
                        .and_then(|value| api::time_ago(value, now))
                        .unwrap_or_default()
                        .into(),
                    body: comment.body.clone().into(),
                })
                .collect();
            (Status::Ready, String::new(), items)
        }
        Loadable::Ready(_) => (Status::Ready, String::new(), Vec::new()),
    };

    let (likers_status, likers_message, likers) = match &page.likers {
        Loadable::Idle | Loadable::Loading => (Status::Loading, String::new(), Vec::new()),
        Loadable::Failed(error) => (Status::Failed, error.clone(), Vec::new()),
        Loadable::Ready(Results::Users(users)) => {
            let people = users
                .iter()
                .map(|user| Person {
                    name: user.username.clone().into(),
                    avatar: ctx.art(user.avatar_url.as_deref(), 36.0),
                })
                .collect();
            (Status::Ready, String::new(), people)
        }
        Loadable::Ready(_) => (Status::Ready, String::new(), Vec::new()),
    };

    let cover = track.artwork().map(|url| api::image_size(url, "t500x500"));
    let likes = track.likes_count.map(api::format_count).unwrap_or_default();
    let view = TrackView {
        title: track.title.clone().into(),
        artist: track.artist().into(),
        meta: meta.join(" · ").into(),
        cover: ctx.art(cover.as_deref(), 232.0),
        tone: tone(track.id),
        current,
        playing: current && ctx.playing,
        liked,
        likes_label: if likes.is_empty() { "Нравится".into() } else { likes.into() },
        stats: ctx.models.rows("track-stats", stats),
        description: track.description.as_deref().unwrap_or_default().trim().into(),
        expanded: page.expanded,
        tags: ctx.models.rows("track-tags", tags),
        comment_count: track.comment_count.map(api::format_count).unwrap_or_default().into(),
        comments_status,
        comments_message: comments_message.into(),
        comments: ctx.models.rows("track-comments", comment_items),
        comments_more: page.comments.next.is_some(),
        comments_loading_more: page.comments.loading_more,
        comments_error: page.comments.error.clone().unwrap_or_default().into(),
        revealed_from: page.revealed.map(|from| from as i32).unwrap_or(i32::MAX),
        waveform_key,
        duration_ms: duration.as_millis() as f32,
        markers: ctx.models.rows("track-markers", markers),
        artist_avatar: ctx.art(track.user.avatar_url.as_deref(), 48.0),
        artist_followers: track
            .user
            .followers_count
            .map(|followers| format!("{} подписчиков", api::format_count(followers)))
            .unwrap_or_default()
            .into(),
        related: ctx.listing_with("track-related", &page.related, "Пока пусто", "Загружаем…", true),
        playlists: ctx.listing_with("track-playlists", &page.playlists, "Пока пусто", "Загружаем…", true),
        likers_status,
        likers_message: likers_message.into(),
        likers: ctx.models.rows("track-likers", likers),
    };
    (view, marker_times)
}

/// Lyrics of the full-window player: synced lines, plain text, or the track
/// description when it looks like a song text.
fn sync_lyrics(
    ctx: &mut RowCtx,
    state: &AppState,
    current: Option<&CurrentTrack>,
    lyrics: Option<&(u64, Loadable<Option<(api::Lyrics, api::LyricsSource)>>)>,
) {
    let Some(current) = current else {
        state.set_lyrics_status(Status::Loading);
        return;
    };
    let track = &current.track;
    let description = track
        .description
        .as_deref()
        .map(str::trim)
        .filter(|text| text.lines().count() >= 4);
    let found = match lyrics {
        Some((id, state)) if *id == track.id => state,
        _ => &Loadable::Loading,
    };
    let (source, content) = match found {
        Loadable::Idle | Loadable::Loading => {
            state.set_lyrics_status(Status::Loading);
            state.set_lyrics_source(SharedString::new());
            return;
        }
        Loadable::Ready(Some((found, from))) => {
            let has_words = match found {
                api::Lyrics::Synced(lines) => lines.iter().any(|l| !l.words.is_empty()),
                _ => false,
            };
            let own = ctx.library.user_lyrics.contains_key(&track.id);
            let source = match from {
                _ if own => "Свой текст",
                api::LyricsSource::Musixmatch if has_words => "Текст: Musixmatch (по словам)",
                api::LyricsSource::Musixmatch => "Текст: Musixmatch",
                api::LyricsSource::NetEase => "Текст: NetEase",
                api::LyricsSource::Lrclib if has_words => "Текст: LRCLIB (по словам)",
                api::LyricsSource::Lrclib => "Текст: LRCLIB",
                api::LyricsSource::Megalobiz => "Текст: Megalobiz",
            };
            (source, Some(found.clone()))
        }
        Loadable::Ready(None) | Loadable::Failed(_) => match description {
            Some(text) => ("Из описания трека", Some(api::Lyrics::Plain(text.to_string()))),
            None => ("", None),
        },
    };
    state.set_lyrics_source(source.into());
    let mut lines = Vec::new();
    match content {
        None => state.set_lyrics_status(Status::Failed),
        Some(api::Lyrics::Plain(text)) => {
            state.set_lyrics_status(Status::Ready);
            state.set_lyrics_plain(text.into());
        }
        Some(api::Lyrics::Synced(synced)) => {
            state.set_lyrics_status(Status::Ready);
            lines = synced
                .iter()
                .map(|line| LyricLine {
                    text: line.text.clone().into(),
                    gap: line.text.is_empty(),
                })
                .collect();
        }
    }
    let model = ctx.models.rows("lyrics", lines);
    state.set_lyrics_lines(model);
}

/// Genre first, then the track's tags.
fn track_tags(track: &Track) -> Vec<String> {
    track
        .genre
        .clone()
        .filter(|genre| !genre.is_empty())
        .into_iter()
        .chain(track.tags())
        .collect()
}

/// Placeholder tone of artwork without an image.
fn tone(id: u64) -> i32 {
    (id % 4) as i32
}

fn genre_title(genre: &str) -> String {
    if genre == "r&b" {
        return "R&B".to_string();
    }
    let mut chars = genre.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}


fn ease_out_back(t: f32) -> f32 {
    const C1: f32 = 1.70158;
    const C3: f32 = C1 + 1.0;
    1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
}

fn random(state: &mut u64) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state % 10_000) as f32 / 10_000.0
}

/// Marks a list as loading. Returns the cursor to request (`None` for the first
/// page), or nothing when there is nothing to load.
fn start_paged(paged: &mut Paged, more: bool) -> Option<Option<String>> {
    if more {
        let next = paged.next.clone().filter(|_| !paged.loading_more)?;
        paged.loading_more = true;
        paged.error = None;
        Some(Some(next))
    } else if matches!(paged.results, Loadable::Idle) {
        paged.results = Loadable::Loading;
        Some(None)
    } else {
        None
    }
}

/// Stores a loaded page; a failed further page keeps what was already loaded.
fn finish_paged(paged: &mut Paged, result: Fetched, more: bool) {
    paged.loading_more = false;
    match result {
        Ok(chunk) => {
            paged.next = chunk.next;
            if !more {
                paged.results = Loadable::Ready(chunk.results);
            } else if let Loadable::Ready(loaded) = &mut paged.results {
                loaded.extend(chunk.results);
            }
        }
        Err(error) if more => paged.error = Some(error),
        Err(error) => paged.results = Loadable::Failed(error),
    }
}

fn into_results(result: Fetched) -> Loadable<Results> {
    match result {
        Ok(chunk) => Loadable::Ready(chunk.results),
        Err(error) => Loadable::Failed(error),
    }
}

/// One page of a track page list, typed by what that list contains.
fn fetch_track_section(
    agent: &ureq::Agent,
    client_id: &str,
    track_id: u64,
    section: TrackSection,
    limit: u32,
    next: Option<&str>,
) -> anyhow::Result<Chunk> {
    Ok(match section {
        TrackSection::Comments => chunk(
            api::track_section(agent, client_id, track_id, section, limit, next)?,
            Results::Comments,
        ),
        TrackSection::Likers => chunk(
            api::track_section(agent, client_id, track_id, section, limit, next)?,
            Results::Users,
        ),
        TrackSection::Playlists => chunk(
            api::track_section(agent, client_id, track_id, section, limit, next)?,
            Results::Playlists,
        ),
        TrackSection::Related => tracks(api::track_section(agent, client_id, track_id, section, limit, next)?),
    })
}

/// Amplitude for a volume slider position. Hearing is logarithmic, so a linear slider
/// sounds loud almost everywhere; a cubic curve spreads quiet levels across the slider
/// (50% ≈ −18 dB, 25% ≈ −36 dB).
fn volume_gain(slider: f32) -> f32 {
    slider.clamp(0.0, 1.0).powi(3)
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or(0)
}

/// Cuts long text at a character boundary.
fn clip(value: &str, max_chars: usize) -> String {
    match value.char_indices().nth(max_chars) {
        Some((end, _)) => format!("{}…", value[..end].trim_end()),
        None => value.to_string(),
    }
}

fn chunk<T>(response: SearchResponse<T>, wrap: fn(Vec<T>) -> Results) -> Chunk {
    Chunk {
        results: wrap(response.collection),
        total: response.total_results,
        next: response.next_href,
    }
}

fn tracks(response: SearchResponse) -> Chunk {
    chunk(response, Results::Tracks)
}

/// One page of a profile section, typed by what that section contains.
fn fetch_section(
    agent: &ureq::Agent,
    client_id: &str,
    user_id: u64,
    section: UserSection,
    next: Option<&str>,
) -> anyhow::Result<Chunk> {
    let limit = SECTION_LIMIT;
    Ok(match section {
        UserSection::TopTracks | UserSection::Tracks => {
            tracks(api::user_section(agent, client_id, user_id, section, limit, next)?)
        }
        UserSection::Albums | UserSection::Playlists => chunk(
            api::user_section(agent, client_id, user_id, section, limit, next)?,
            Results::Playlists,
        ),
        UserSection::Reposts | UserSection::Likes => chunk(
            api::user_section(agent, client_id, user_id, section, limit, next)?,
            Results::Activities,
        ),
        UserSection::Followings | UserSection::Followers => chunk(
            api::user_section(agent, client_id, user_id, section, limit, next)?,
            Results::Users,
        ),
    })
}

fn into_tracks(result: Fetched) -> Loadable<Vec<Track>> {
    match result {
        Ok(Chunk {
            results: Results::Tracks(tracks),
            ..
        }) => Loadable::Ready(tracks),
        Ok(_) => Loadable::Failed("неожиданный тип ответа".to_string()),
        Err(error) => Loadable::Failed(error),
    }
}

/// Runs an API call; on 401 refreshes the web client_id once and retries.
fn with_auth_retry<T>(
    agent: &ureq::Agent,
    current_client_id: String,
    request: impl Fn(&ureq::Agent, &str) -> anyhow::Result<T>,
) -> (anyhow::Result<T>, Option<String>) {
    let result = request(agent, &current_client_id);
    let needs_refresh = result.as_ref().err().map(api::is_auth_error).unwrap_or(false);
    if !needs_refresh {
        return (result, None);
    }

    let refreshed = client_id::resolve_client_id(true);
    if refreshed.id == current_client_id {
        return (result, None);
    }
    let retried = request(agent, &refreshed.id);
    (retried, Some(refreshed.id))
}

/// Fisher–Yates shuffle with a xorshift generator (no `rand` dependency needed).
fn shuffle<T>(items: &mut [T], state: &mut u64) {
    for i in (1..items.len()).rev() {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        let j = (*state % (i as u64 + 1)) as usize;
        items.swap(i, j);
    }
}

fn format_duration(value: Duration) -> String {
    api::format_duration_ms(value.as_millis() as u64)
}

fn send_playback(event: PlaybackEvent) {
    let _ = slint::invoke_from_event_loop(move || with_app(move |app| app.handle_playback(event)));
}

fn playback_worker(agent: ureq::Agent, current_client_id: String, track: Track, seq: u64) {
    let stage = |text: &str| {
        send_playback(PlaybackEvent::Stage {
            seq,
            text: text.to_string(),
        });
    };
    match fetch_audio(&agent, &current_client_id, &track, stage) {
        Ok(audio) => send_playback(PlaybackEvent::Ready {
            seq,
            track: Box::new(track),
            audio,
        }),
        Err(error) => send_playback(PlaybackEvent::Error {
            seq,
            message: format!("{error:#}"),
        }),
    }
}

fn fetch_audio(
    agent: &ureq::Agent,
    current_client_id: &str,
    track: &Track,
    stage: impl Fn(&str),
) -> anyhow::Result<DecodedAudio> {
    stage("Получаем поток…");

    let source = match api::resolve_stream(agent, current_client_id, track) {
        Ok(source) => source,
        // Saved tracks can carry an expired track_authorization; fetch a fresh copy once.
        Err(error) => {
            let fresh = api::tracks_by_ids(agent, current_client_id, &[track.id])
                .ok()
                .and_then(|tracks| tracks.into_iter().next())
                .ok_or(error)?;
            api::resolve_stream(agent, current_client_id, &fresh)?
        }
    };

    let bytes = match &source {
        StreamSource::Hls(url) => {
            let preset = if url.contains("aac_256k") {
                "256k AAC (Go+ HQ / 320k эквивалент)"
            } else if url.contains("aac_160k") {
                "160k AAC (High Quality)"
            } else if url.contains("mp3") {
                "MP3 поток"
            } else {
                "HLS поток"
            };
            eprintln!("[Качество звука] {preset}: {url}");
            stage("Скачиваем HLS-сегменты…");
            hls::download_fmp4(agent, url)?
        }
        StreamSource::Progressive(url) => {
            eprintln!("[Качество звука] Progressive MP3: {url}");
            stage("Скачиваем аудиофайл…");
            hls::download_bytes(agent, url)?
        }
    };

    stage("Декодируем аудио…");
    audio::decode(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffle_keeps_every_item() {
        let mut items: Vec<u32> = (0..50).collect();
        let mut state = 0x9E37_79B9_7F4A_7C15;
        shuffle(&mut items, &mut state);
        assert_ne!(items, (0..50).collect::<Vec<_>>());
        items.sort_unstable();
        assert_eq!(items, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn clip_respects_char_boundaries() {
        assert_eq!(clip("привет мир", 6), "привет…");
        assert_eq!(clip("коротко", 50), "коротко");
    }

    #[test]
    fn genre_title_capitalizes() {
        assert_eq!(genre_title("drum & bass"), "Drum & bass");
        assert_eq!(genre_title(""), "");
    }
}

/// The rows of a settings category as the interface model: one SetRow per item, with
/// its current value, options and tiles.
fn settings_sections(models: &mut Models, s: &Settings, library: &Library, category: i32) -> ModelRc<SetSection> {
    let Some(schema) = usize::try_from(category).ok().and_then(|index| settings::schema().get(index)) else {
        return models.rows::<SetSection>("set-sections", Vec::new());
    };
    let mut sections = Vec::new();
    for (si, section) in schema.iter().enumerate() {
        let rows: Vec<SetRow> = section
            .items
            .iter()
            .enumerate()
            .map(|(ri, item)| set_row(models, s, library, item, &format!("{category}-{si}-{ri}")))
            .collect();
        sections.push(SetSection {
            title: section.title.into(),
            rows: models.rows(&format!("set-rows-{category}-{si}"), rows),
        });
    }
    models.rows("set-sections", sections)
}

/// Settings search results, one section per category with its matching items.
fn search_sections(
    models: &mut Models,
    s: &Settings,
    library: &Library,
    hits: &[(usize, usize, usize)],
) -> ModelRc<SetSection> {
    let schema = settings::schema();
    let mut sections = Vec::new();
    let mut index = 0;
    while index < hits.len() {
        let category = hits[index].0;
        let mut rows = Vec::new();
        while index < hits.len() && hits[index].0 == category {
            let (ci, si, ri) = hits[index];
            let section = &schema[ci][si];
            let item = &section.items[ri];
            let mut row = set_row(models, s, library, item, &format!("{ci}-{si}-{ri}"));
            // Untitled blocks (tiles) take their section's name.
            if row.title.is_empty() && !matches!(item.control, Control::Tiles(..)) {
                row.title = section.title.into();
            }
            rows.push(row);
            index += 1;
        }
        sections.push(SetSection {
            title: settings::CATEGORY_NAMES[category].into(),
            rows: models.rows(&format!("set-rows-search-{}", sections.len()), rows),
        });
    }
    models.rows("set-sections", sections)
}

/// One settings item as the interface draws it; `id` keys its option lists.
fn set_row(models: &mut Models, s: &Settings, library: &Library, item: &settings::Item, id: &str) -> SetRow {
    let mut row = SetRow {
        key: item.key.into(),
        title: item.title.into(),
        sub: item.sub.into(),
        icon: item.icon.into(),
        ..Default::default()
    };
    match &item.control {
        Control::Switch(_) => {
            row.kind = 0;
            row.on = if item.key == "autoplay" { library.autoplay } else { s.flag(item.key) };
        }
        Control::Group(options, _) => {
            row.kind = 1;
            row.index = s.index(item.key) as i32;
            row.options = strings(models, format!("o{id}"), options);
        }
        Control::Slider { min, max, fmt, .. } => {
            row.kind = 2;
            let value = s.number(item.key);
            row.frac = ((value - min) / (max - min)).clamp(0.0, 1.0);
            row.value = settings::format(value, *fmt).into();
        }
        Control::Choice(options, _) => {
            row.kind = 3;
            row.value = options.get(s.index(item.key)).copied().unwrap_or_default().into();
        }
        Control::Button { label, style, command } => {
            row.kind = 4;
            row.value = (*label).into();
            row.style = *style;
            row.command = (*command).into();

            if item.key == "oauth-account" {
                if let Some(session) = sc_desktop::auth::current_session() {
                    let name = session.username.as_deref().unwrap_or("пользователь");
                    let plan = if session.has_go_plus {
                        "Go+ активен (256k AAC HQ)"
                    } else {
                        "Free аккаунт"
                    };
                    row.title = format!("Вы вошли как: {name}").into();
                    row.sub = format!("ID: {} • {plan}", session.user_id.unwrap_or(0)).into();
                    row.value = "Выйти".into();
                    row.style = 3;
                    row.command = "oauth-logout".into();
                }
            }
        }
        Control::Tiles(kind, labels, _) => {
            row.kind = 5;
            row.tile_kind = *kind;
            row.index = s.index(item.key) as i32;
            row.options = strings(models, format!("t{id}"), labels);
        }
        Control::Seeds(_) => {
            row.kind = 6;
            row.index = s.index(item.key) as i32;
        }
        Control::Swatches(_) => {
            row.kind = 7;
            row.index = s.index(item.key) as i32;
        }
        Control::Keys(keys) => {
            row.kind = 10;
            row.options = strings(models, format!("k{id}"), keys);
        }
        Control::Genres => row.kind = 11,
        Control::Info(text) => {
            row.kind = 12;
            row.value = (*text).into();
        }
        Control::About => row.kind = 13,
    }
    row
}

fn strings(models: &mut Models, key: String, list: &[&str]) -> ModelRc<SharedString> {
    models.rows(&key, list.iter().map(|text| SharedString::from(*text)).collect())
}

/// The local hour (0..23), from Windows.
fn local_hour() -> u16 {
    #[repr(C)]
    struct LocalTime {
        year: u16,
        month: u16,
        weekday: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        millis: u16,
    }
    extern "system" {
        fn GetLocalTime(time: *mut LocalTime);
    }
    let mut time = LocalTime { year: 0, month: 0, weekday: 0, day: 0, hour: 0, minute: 0, second: 0, millis: 0 };
    // SAFETY: GetLocalTime fills the struct it is given and keeps no pointer to it.
    unsafe { GetLocalTime(&mut time) };
    time.hour
}

/// The Russian plural for `n`: 1 трек, 2 трека, 5 треков.
fn plural<'a>(n: usize, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    match (n % 10, n % 100) {
        (1, rest) if rest != 11 => one,
        (2..=4, rest) if !(12..=14).contains(&rest) => few,
        _ => many,
    }
}

/// The local time zone's offset from UTC now, in seconds (from Windows).
fn local_offset() -> i64 {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        weekday: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        millis: u16,
    }
    extern "system" {
        fn GetLocalTime(time: *mut SystemTime);
        fn GetSystemTime(time: *mut SystemTime);
    }
    let blank = || SystemTime { year: 0, month: 0, weekday: 0, day: 0, hour: 0, minute: 0, second: 0, millis: 0 };
    let (mut local, mut utc) = (blank(), blank());
    // SAFETY: both calls fill the struct they are given and keep no pointer to it.
    unsafe {
        GetLocalTime(&mut local);
        GetSystemTime(&mut utc);
    }
    let seconds = |t: &SystemTime| days_from_civil(t.year as i64, t.month as i64, t.day as i64) * 86_400
        + t.hour as i64 * 3600
        + t.minute as i64 * 60
        + t.second as i64;
    // Rounded to a quarter hour: the two readings can straddle a second.
    ((seconds(&local) - seconds(&utc)) as f64 / 900.0).round() as i64 * 900
}

/// Days since 1970-01-01 of a calendar date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The local day number (days since 1970-01-01) of a Unix time.
fn local_day(unix: u64) -> i64 {
    (unix as i64 + local_offset()).div_euclid(86_400)
}

/// "12 марта" for a local day number (with the year when it isn't this one).
fn day_title(day: i64) -> String {
    const MONTHS: [&str; 12] = [
        "января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября",
        "декабря",
    ];
    // Civil date from days, the inverse of days_from_civil.
    let civil = |days: i64| {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        (yoe + era * 400 + i64::from(m <= 2), m, d)
    };
    let (year, month, date) = civil(day);
    let (this_year, _, _) = civil(local_day(unix_now()));
    let month = MONTHS[(month - 1).clamp(0, 11) as usize];
    if year == this_year {
        format!("{date} {month}")
    } else {
        format!("{date} {month} {year}")
    }
}

/// The system "open file" dialog; `filter` is its label and `pattern` like "*.lrc;*.txt".
fn pick_file(filter: &str, pattern: &str) -> Option<std::path::PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    #[repr(C)]
    struct OpenFileName {
        struct_size: u32,
        owner: isize,
        instance: isize,
        filter: *const u16,
        custom_filter: *mut u16,
        max_custom_filter: u32,
        filter_index: u32,
        file: *mut u16,
        max_file: u32,
        file_title: *mut u16,
        max_file_title: u32,
        initial_dir: *const u16,
        title: *const u16,
        flags: u32,
        file_offset: u16,
        file_extension: u16,
        default_ext: *const u16,
        cust_data: isize,
        hook: isize,
        template_name: *const u16,
        reserved_ptr: isize,
        reserved: u32,
        flags_ex: u32,
    }
    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(params: *mut OpenFileName) -> i32;
    }
    const OFN_FILEMUSTEXIST: u32 = 0x1000;
    const OFN_PATHMUSTEXIST: u32 = 0x800;
    const OFN_NOCHANGEDIR: u32 = 0x8;
    // "label\0pattern\0\0"
    let filter: Vec<u16> = format!("{filter}\0{pattern}\0\0").encode_utf16().collect();
    let mut file = vec![0u16; 1024];
    let mut params = OpenFileName {
        struct_size: std::mem::size_of::<OpenFileName>() as u32,
        owner: 0,
        instance: 0,
        filter: filter.as_ptr(),
        custom_filter: std::ptr::null_mut(),
        max_custom_filter: 0,
        filter_index: 1,
        file: file.as_mut_ptr(),
        max_file: file.len() as u32,
        file_title: std::ptr::null_mut(),
        max_file_title: 0,
        initial_dir: std::ptr::null(),
        title: std::ptr::null(),
        flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        file_offset: 0,
        file_extension: 0,
        default_ext: std::ptr::null(),
        cust_data: 0,
        hook: 0,
        template_name: std::ptr::null(),
        reserved_ptr: 0,
        reserved: 0,
        flags_ex: 0,
    };
    // SAFETY: every pointer in `params` points into buffers that outlive the call, and
    // `file` is as long as `max_file` says.
    let picked = unsafe { GetOpenFileNameW(&mut params) } != 0;
    if !picked {
        return None;
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(file.len());
    Some(std::ffi::OsString::from_wide(&file[..len]).into())
}
