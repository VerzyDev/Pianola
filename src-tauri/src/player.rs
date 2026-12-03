use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::input;
use crate::layout::{self, KEYS};
use crate::midi::Song;

const CHORD_WINDOW_US: u64 = 3_000;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(50);
const FOCUS_CHECK_INTERVAL: Duration = Duration::from_millis(10);

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub transpose: i32,
    pub speed: f64,
    pub semitone: bool,
    pub parts: Vec<usize>,
    pub max_chord: usize,
    pub touch: Touch,
    #[serde(default)]
    pub focus_lock: bool,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Touch {
    pub hold_ms: f64,
    pub hold_variation_ms: f64,
    pub timing_ms: f64,
    pub chord_spread_ms: f64,
    pub drift_ms: f64,
}

#[derive(Clone, Copy)]
pub struct KeyEvent {
    t: u64,
    key: u8,
    down: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    position_us: u64,
    keys: Vec<u8>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Focus {
    active: bool,
    title: String,
}

struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Rng(seed | 1)
    }

    fn next_f64(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn gauss(&mut self, sigma: f64) -> f64 {
        if sigma <= 0.0 {
            return 0.0;
        }
        let u1 = self.next_f64().max(1e-12);
        let u2 = self.next_f64();
        let z = (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos();
        z.clamp(-2.5, 2.5) * sigma
    }
}

pub fn fit_ratios(song: &Song, settings: &Settings) -> Vec<f64> {
    let enabled: HashSet<usize> = settings.parts.iter().copied().collect();
    let pitches: Vec<i32> = song
        .notes
        .iter()
        .filter(|n| enabled.contains(&n.part))
        .map(|n| n.pitch as i32)
        .collect();
    (-24..=24)
        .map(|t| {
            if pitches.is_empty() {
                return 0.0;
            }
            let ok = pitches
                .iter()
                .filter(|&&p| layout::fits(p + t, settings.semitone))
                .count();
            ok as f64 / pitches.len() as f64
        })
        .collect()
}

pub fn build_events(song: &Song, settings: &Settings) -> Vec<KeyEvent> {
    let enabled: HashSet<usize> = settings.parts.iter().copied().collect();

    let mut chords: Vec<(u64, Vec<(i32, usize)>)> = Vec::new();
    for n in song.notes.iter().filter(|n| enabled.contains(&n.part)) {
        let pitch = n.pitch as i32 + settings.transpose;
        let key = layout::key_for(pitch, settings.semitone);
        match chords.last_mut() {
            Some((t, notes)) if n.time_us - *t <= CHORD_WINDOW_US => notes.push((pitch, key)),
            _ => chords.push((n.time_us, vec![(pitch, key)])),
        }
    }

    let touch = &settings.touch;
    let mut rng = Rng::new();
    let mut drift = 0.0f64;
    let mut presses: Vec<(u64, u8, u64)> = Vec::new();
    for (t, mut notes) in chords {
        notes.sort_by(|a, b| b.0.cmp(&a.0));
        let mut seen = HashSet::new();
        notes.retain(|&(_, key)| seen.insert(key));
        if settings.max_chord > 0 && notes.len() > settings.max_chord {
            let lowest = *notes.last().unwrap();
            notes.truncate(settings.max_chord.saturating_sub(1).max(1));
            if settings.max_chord >= 2 {
                notes.push(lowest);
            }
        }
        notes.sort_by_key(|&(pitch, _)| pitch);
        if rng.next_f64() < 0.15 {
            notes.reverse();
        }

        if touch.drift_ms > 0.0 {
            drift = (drift * 0.92 + rng.gauss(touch.drift_ms * 0.3)).clamp(-touch.drift_ms, touch.drift_ms);
        }
        let base_ms = t as f64 / 1000.0 + drift + rng.gauss(touch.timing_ms);
        let spread_ms = if notes.len() > 1 {
            touch.chord_spread_ms * (0.6 + 0.8 * rng.next_f64())
        } else {
            0.0
        };
        let last = notes.len().saturating_sub(1).max(1) as f64;
        for (i, &(_, key)) in notes.iter().enumerate() {
            let offset_ms = (spread_ms * i as f64 / last + rng.gauss(spread_ms * 0.15)).max(0.0);
            let press_ms = (base_ms + offset_ms).max(0.0);
            let hold_ms = (touch.hold_ms + rng.gauss(touch.hold_variation_ms / 2.0)).max(15.0);
            presses.push(((press_ms * 1000.0) as u64, key as u8, (hold_ms * 1000.0) as u64));
        }
    }
    presses.sort_by_key(|&(t, _, _)| t);

    let mut next_press = [u64::MAX; 37];
    let mut events = Vec::with_capacity(presses.len() * 2);
    for &(t, key, hold) in presses.iter().rev() {
        let next = next_press[key as usize];
        next_press[key as usize] = t;
        if next == t {
            continue;
        }
        let hold = if next == u64::MAX {
            hold
        } else {
            hold.min((next - t) * 3 / 4).max(1)
        };
        events.push(KeyEvent { t, key, down: true });
        events.push(KeyEvent {
            t: t + hold,
            key,
            down: false,
        });
    }
    events.sort_by_key(|e| (e.t, e.down));
    events
}

pub struct Player {
    stop: Arc<AtomicBool>,
    speed: Arc<AtomicU64>,
    thread: Option<JoinHandle<()>>,
}

impl Player {
    pub fn start(
        app: AppHandle,
        events: Vec<KeyEvent>,
        start_us: u64,
        speed: f64,
        countdown_s: u32,
        focus_lock: bool,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let speed = Arc::new(AtomicU64::new(speed.to_bits()));
        let thread = {
            let stop = stop.clone();
            let speed = speed.clone();
            std::thread::spawn(move || run(app, events, start_us, countdown_s, focus_lock, stop, speed))
        };
        Player {
            stop,
            speed,
            thread: Some(thread),
        }
    }

    pub fn set_speed(&self, speed: f64) {
        self.speed.store(speed.to_bits(), Ordering::Relaxed);
    }

    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(
    app: AppHandle,
    events: Vec<KeyEvent>,
    start_us: u64,
    countdown_s: u32,
    focus_lock: bool,
    stop: Arc<AtomicBool>,
    speed: Arc<AtomicU64>,
) {
    input::enable_precise_timer();

    for remaining in (1..=countdown_s).rev() {
        let _ = app.emit("countdown", remaining);
        for _ in 0..10 {
            if stop.load(Ordering::Relaxed) {
                let _ = app.emit("countdown", 0);
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    let _ = app.emit("started", ());

    let mut held = [false; 37];
    let mut pressed_since_tick: Vec<u8> = Vec::new();
    let mut last_tick = Instant::now() - PROGRESS_INTERVAL;
    let mut anchor_wall = Instant::now();
    let mut anchor_song = start_us as f64;
    let mut current_speed = f64::from_bits(speed.load(Ordering::Relaxed));
    let own_pid = std::process::id();
    let mut target: Option<isize> = None;
    let mut away = false;
    let mut announced = false;
    let mut last_focus_check = Instant::now() - FOCUS_CHECK_INTERVAL;

    let first = events.partition_point(|e| e.t < start_us);
    for ev in &events[first..] {
        if !ev.down && !held[ev.key as usize] {
            continue;
        }
        loop {
            if stop.load(Ordering::Relaxed) {
                release_all(&mut held);
                return;
            }
            let now = Instant::now();
            if focus_lock && (away || now.duration_since(last_focus_check) >= FOCUS_CHECK_INTERVAL) {
                last_focus_check = now;
                let fg = input::foreground();
                if target.is_none() {
                    if let Some((window, pid)) = fg {
                        if pid != own_pid {
                            target = Some(window);
                        }
                    }
                }
                let focused = target.is_some() && fg.map(|(window, _)| window) == target;
                if !focused {
                    if !away {
                        away = true;
                        anchor_song += now.duration_since(anchor_wall).as_micros() as f64 * current_speed;
                        release_all(&mut held);
                        emit_focus(&app, false, target);
                    }
                    std::thread::sleep(Duration::from_millis(20));
                    continue;
                }
                if away || !announced {
                    if away {
                        away = false;
                        anchor_wall = Instant::now();
                    }
                    announced = true;
                    emit_focus(&app, true, target);
                    continue;
                }
            }
            let new_speed = f64::from_bits(speed.load(Ordering::Relaxed));
            if new_speed != current_speed {
                anchor_song += now.duration_since(anchor_wall).as_micros() as f64 * current_speed;
                anchor_wall = now;
                current_speed = new_speed;
            }
            let song_now = anchor_song + now.duration_since(anchor_wall).as_micros() as f64 * current_speed;

            if now.duration_since(last_tick) >= PROGRESS_INTERVAL {
                last_tick = now;
                let _ = app.emit(
                    "progress",
                    Progress {
                        position_us: song_now as u64,
                        keys: std::mem::take(&mut pressed_since_tick),
                    },
                );
            }

            let wait_us = (ev.t as f64 - song_now) / current_speed;
            if wait_us <= 0.0 {
                break;
            }
            if wait_us > 2_000.0 {
                std::thread::sleep(Duration::from_micros((wait_us - 1_500.0).min(10_000.0) as u64));
            } else {
                std::hint::spin_loop();
            }
        }

        input::send_key(KEYS[ev.key as usize].1, ev.down);
        held[ev.key as usize] = ev.down;
        if ev.down {
            pressed_since_tick.push(ev.key);
        }
    }

    release_all(&mut held);
    let _ = app.emit("ended", ());
}

fn emit_focus(app: &AppHandle, active: bool, target: Option<isize>) {
    let title = target.map(input::window_title).unwrap_or_default();
    let _ = app.emit("focus", Focus { active, title });
}

fn release_all(held: &mut [bool; 37]) {
    for (key, is_held) in held.iter_mut().enumerate() {
        if *is_held {
            input::send_key(KEYS[key].1, false);
            *is_held = false;
        }
    }
}
