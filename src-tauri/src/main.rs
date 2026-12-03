#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod input;
mod layout;
mod midi;
mod player;

use std::sync::Mutex;

use serde::Serialize;
use tauri::{Emitter, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};

use midi::{Part, Song};
use player::{Player, Settings};

#[derive(Default)]
struct AppState {
    song: Mutex<Option<Song>>,
    player: Mutex<Option<Player>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SongInfo {
    parts: Vec<Part>,
    duration_us: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Analysis {
    best: i32,
    fits: Vec<f64>,
}

const HOTKEYS: [(Code, &str); 4] = [
    (Code::F8, "prev"),
    (Code::F9, "toggle"),
    (Code::F10, "stop"),
    (Code::F11, "next"),
];

fn stop_player(state: &AppState) {
    if let Some(player) = state.player.lock().unwrap().take() {
        player.stop();
    }
}

#[tauri::command]
fn layout_keys() -> Vec<layout::KeyInfo> {
    layout::info()
}

#[tauri::command]
fn is_elevated() -> bool {
    input::is_elevated()
}

#[tauri::command]
fn load_midi(bytes: Vec<u8>, state: State<AppState>) -> Result<SongInfo, String> {
    stop_player(&state);
    let song = midi::parse(&bytes)?;
    let info = SongInfo {
        parts: song.parts.clone(),
        duration_us: song.duration_us,
    };
    *state.song.lock().unwrap() = Some(song);
    Ok(info)
}

#[tauri::command]
fn analyze(settings: Settings, state: State<AppState>) -> Result<Analysis, String> {
    let guard = state.song.lock().unwrap();
    let song = guard.as_ref().ok_or("Nenhuma música carregada.")?;
    let fits = player::fit_ratios(song, &settings);
    let best = (-12..=12)
        .max_by(|&a: &i32, &b: &i32| {
            fits[(a + 24) as usize]
                .partial_cmp(&fits[(b + 24) as usize])
                .unwrap()
                .then(b.abs().cmp(&a.abs()))
        })
        .unwrap_or(0);
    Ok(Analysis { best, fits })
}

#[tauri::command]
fn play(
    settings: Settings,
    start_us: u64,
    countdown: u32,
    app: tauri::AppHandle,
    state: State<AppState>,
) -> Result<(), String> {
    stop_player(&state);
    let events = {
        let guard = state.song.lock().unwrap();
        let song = guard.as_ref().ok_or("Nenhuma música carregada.")?;
        player::build_events(song, &settings)
    };
    let player = Player::start(app, events, start_us, settings.speed, countdown, settings.focus_lock);
    *state.player.lock().unwrap() = Some(player);
    Ok(())
}

#[tauri::command]
fn stop_playback(state: State<AppState>) {
    stop_player(&state);
}

#[tauri::command]
fn set_speed(speed: f64, state: State<AppState>) {
    if let Some(player) = state.player.lock().unwrap().as_ref() {
        player.set_speed(speed);
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    if let Some((_, action)) = HOTKEYS.iter().find(|(code, _)| shortcut.key == *code) {
                        let _ = app.emit("hotkey", *action);
                    }
                })
                .build(),
        )
        .manage(AppState::default())
        .setup(|app| {
            for (code, _) in HOTKEYS {
                if let Err(e) = app.global_shortcut().register(Shortcut::new(None, code)) {
                    eprintln!("Não foi possível registrar {code:?}: {e}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            layout_keys,
            is_elevated,
            load_midi,
            analyze,
            play,
            stop_playback,
            set_speed
        ])
        .run(tauri::generate_context!())
        .expect("falha ao iniciar o Pianola");
}
