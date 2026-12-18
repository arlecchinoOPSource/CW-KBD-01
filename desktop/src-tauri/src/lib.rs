pub mod audio;
pub mod cartridge;
pub mod input;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager};

use audio::{Engine, Picker};
use cartridge::{Cartridge, Edge, Group};

/// The device's audio state (#9). The renderer owns the controls and sends this whenever one
/// settles; `slot` is the seated cartridge (1–3), or None while the dock is empty mid-swap.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub slot: Option<u8>,
    pub power: bool,
    pub mute: bool,
    /// Volume dial, 0–16 (the dial's steps); 10 is the factory setting.
    pub level: u8,
}

impl Default for State {
    fn default() -> Self {
        Self { slot: Some(1), power: true, mute: false, level: 10 }
    }
}

impl State {
    /// Clamps anything out of range, so a bad value from the renderer cannot reach the engine.
    pub fn valid(self) -> Self {
        Self { slot: self.slot.filter(|s| (1..=3).contains(s)), level: self.level.min(16), ..self }
    }
}

struct Player {
    engine: Engine,
    cartridges: Vec<Cartridge>,
    state: State,
    picker: Picker,
}

impl Player {
    fn apply(&mut self, state: State) {
        self.state = state.valid();
        self.engine.set_volume(f32::from(self.state.level) / 16.0);
        self.engine.set_muted(self.state.mute || !self.state.power);
    }

    /// Plays one key event on the seated cartridge. Standby and an empty dock are silent.
    fn sound(&mut self, group: Group, edge: Edge) {
        let Some(slot) = self.state.slot.filter(|_| self.state.power) else { return };
        let Player { engine, cartridges, picker, .. } = self;
        if let Some((sample, gain, rate)) = cartridges.iter_mut().find(|c| c.slot == slot).and_then(|c| c.pick(group, edge, picker)) {
            engine.play(&sample, gain, rate);
        }
    }
}

type Shared = Arc<Mutex<Player>>;

fn lock(player: &Shared) -> std::sync::MutexGuard<'_, Player> {
    player.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Serialize)]
struct Device {
    state: State,
    /// Slots whose cartridge loaded; a missing one shows as an empty dock.
    loaded: Vec<u8>,
    input: String,
    played: u64,
}

#[tauri::command]
fn device(player: tauri::State<Shared>) -> Device {
    let p = lock(&player);
    Device { state: p.state, loaded: p.cartridges.iter().map(|c| c.slot).collect(), input: format!("{:?}", input::status()), played: p.engine.played() }
}

#[tauri::command]
fn set_state(player: tauri::State<Shared>, state: State) {
    lock(&player).apply(state);
}

/// The Preview button: one key press on the seated cartridge.
#[tauri::command]
fn preview(player: tauri::State<Shared>) {
    lock(&player).sound(Group::Key, Edge::Press);
}

/// Display feed (#10). Every 100 ms: an empty `activity` event if anything played since the last
/// tick, and `input` when the input status changes. Nothing is sent while the window is hidden or
/// minimised. Activity carries no count, so the renderer learns only "typing", never keystrokes.
fn feed(app: tauri::AppHandle, player: Shared) {
    let (mut played, mut status) = (0, None);
    loop {
        std::thread::sleep(std::time::Duration::from_millis(100));
        let Some(window) = app.get_webview_window("main") else { continue };
        if !window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(true) {
            continue;
        }
        let now = lock(&player).engine.played();
        if now != played {
            played = now;
            let _ = window.emit("activity", ());
        }
        let s = input::status();
        if status != Some(s) {
            status = Some(s);
            let _ = window.emit("input", format!("{s:?}"));
        }
    }
}

fn sounds_dir(app: &tauri::App) -> PathBuf {
    let bundled = app.path().resource_dir().map(|d| d.join("sounds")).unwrap_or_default();
    if bundled.is_dir() {
        return bundled;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sounds") // `tauri dev`
}

/// Opens the device window and starts playback from key input. Preferences arrive in #11.
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![device, set_state, preview])
        .setup(|app| {
            let (cartridges, failed) = Cartridge::load_all(&sounds_dir(app));
            for (id, rule) in failed {
                eprintln!("cartridge {id} refused: {rule}");
            }
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            let mut player = Player { engine: Engine::start()?, cartridges, state: State::default(), picker: Picker::new(seed) };
            player.apply(State::default());
            let player: Shared = Arc::new(Mutex::new(player));
            app.manage(player.clone());
            let (handle, feed_player) = (app.handle().clone(), player.clone());
            std::thread::Builder::new().name("cw-feed".into()).spawn(move || feed(handle, feed_player))?;
            input::start(move |group, edge| lock(&player).sound(group, edge));
            if input::status() != input::Status::Listening {
                input::request_access();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running CW-KBD-01");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_from_the_renderer_is_clamped() {
        let s = State { slot: Some(7), power: true, mute: false, level: 200 }.valid();
        assert_eq!((s.slot, s.level), (None, 16));
        assert_eq!(State::default().valid(), State::default());
        let json: State = serde_json::from_str(r#"{"slot":null,"power":false,"mute":true,"level":3}"#).unwrap();
        assert_eq!(json, State { slot: None, power: false, mute: true, level: 3 });
    }
}
