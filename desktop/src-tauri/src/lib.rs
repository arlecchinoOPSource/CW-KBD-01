pub mod audio;
pub mod cartridge;
pub mod input;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::menu::{AboutMetadata, CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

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
    /// Preferences (#11): where they live, what was last saved, and whether that is stale.
    prefs: PathBuf,
    saved: State,
    dirty: bool,
    /// Number of the last state update applied. Invokes can arrive out of order, so an older one is dropped.
    seq: u64,
}

/// True if update `seq` is newer than `last`. 1 starts a new page, which restarts the count.
fn newer(last: &mut u64, seq: u64) -> bool {
    if seq != 1 && seq <= *last {
        return false;
    }
    *last = seq;
    true
}

/// Reads saved preferences. A missing, unreadable or invalid file gives the factory state.
fn load_prefs(path: &Path) -> State {
    let saved = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<State>(&t).ok());
    saved.map_or_else(State::default, |s| {
        let s = s.valid();
        State { slot: s.slot.or(Some(1)), ..s }
    })
}

/// Writes to a temporary file and renames it over the old one, so a crash mid-write keeps the old file.
fn save_prefs(path: &Path, state: State) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&state)?)?;
    std::fs::rename(tmp, path)
}

impl Player {
    fn apply(&mut self, state: State) {
        self.state = state.valid();
        self.engine.set_volume(f32::from(self.state.level) / 16.0);
        self.engine.set_muted(self.state.mute || !self.state.power);
        // An empty dock is a moment mid-swap, not a preference: keep the last seated slot.
        let keep = State { slot: self.state.slot.or(self.saved.slot), ..self.state };
        if keep != self.saved {
            self.saved = keep;
            self.dirty = true;
        }
    }

    /// Saves preferences if they changed. Called every 100 ms by the feed, and on quit.
    fn flush(&mut self) {
        if self.dirty && save_prefs(&self.prefs, self.saved).is_ok() {
            self.dirty = false;
        }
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
fn set_state(player: tauri::State<Shared>, state: State, seq: u64) {
    let mut p = lock(&player);
    if newer(&mut p.seq, seq) {
        p.apply(state);
    }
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
        lock(&player).flush();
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

/// Opt-in diagnostic (#14, #15): with `CW_DIAG` set, prints one JSON line a second to stdout with
/// how many sounds played, the input status and press-to-output latency. Counts only: no key,
/// group or timing of single events. Off unless the environment variable is set.
fn diagnostics(player: Shared) {
    let mut latencies = lock(&player).engine.record_latency(8192);
    let (mut all, start) = (Vec::<f32>::new(), std::time::Instant::now());
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        while let Ok(l) = latencies.pop() {
            all.push(l.total().as_secs_f32() * 1000.0);
        }
        let mut sorted = all.clone();
        sorted.sort_by(f32::total_cmp);
        let at = |q: f32| sorted.get(((sorted.len() as f32 - 1.0) * q).round() as usize).copied().unwrap_or(0.0);
        let p = lock(&player);
        println!(
            "{{\"t\":{},\"played\":{},\"input\":\"{:?}\",\"reroutes\":{},\"lat_n\":{},\"p50_ms\":{:.2},\"p99_ms\":{:.2},\"max_ms\":{:.2},\"over20\":{}}}",
            start.elapsed().as_secs(), p.engine.played(), input::status(), p.engine.reroutes(), sorted.len(), at(0.5), at(0.99), at(1.0), sorted.iter().filter(|v| **v > 20.0).count()
        );
    }
}

fn show(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = (w.show(), w.unminimize(), w.set_focus());
    }
}

/// The About text: privacy promise, every sound credit once, and where the third-party notices are.
fn about_text<'a>(attributions: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let mut text = String::from(
        "Plays a sound for each key press. Keys are never stored, logged or sent: the app makes no network connections.\n\nSounds\n",
    );
    for (cartridge, credit) in attributions {
        text += &format!("{cartridge}: {credit}\n");
    }
    text + "Terminal and Velvet: Thock by unicaegames, CC0 1.0.\n\nThird-party software licenses are in THIRD-PARTY-NOTICES.txt inside the app."
}

/// Tray (#11): the app keeps playing with its window closed, and quits from here.
fn tray(app: &tauri::App, credits: String) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "show", "Show CW-KBD-01", true, None::<&str>)?;
    // About (#17): license, privacy promise and the sound credits CC BY 3.0 requires. macOS shows `credits`,
    // Windows shows `comments`.
    let about = PredefinedMenuItem::about(
        app,
        Some("About CW-KBD-01"),
        Some(AboutMetadata {
            name: Some("CW-KBD-01".into()),
            version: Some(app.package_info().version.to_string()),
            copyright: Some("© 2026 Arlecchino · MIT License".into()),
            license: Some("MIT".into()),
            website: Some("https://github.com/arlecchinoOPSource/CW-KBD-01".into()),
            comments: Some(credits.clone()),
            credits: Some(credits),
            ..Default::default()
        }),
    )?;
    let login = CheckMenuItem::with_id(app, "login", "Launch at Login", true, app.autolaunch().is_enabled().unwrap_or(false), None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit CW-KBD-01", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &about, &login, &quit])?;
    let tray = TrayIconBuilder::with_id("main").tooltip("CW-KBD-01").menu(&menu).show_menu_on_left_click(true);
    #[cfg(target_os = "macos")]
    let tray = tray.icon(tauri::include_image!("icons/tray.png")).icon_as_template(true);
    #[cfg(not(target_os = "macos"))]
    let tray = tray.icon(tauri::include_image!("icons/32x32.png"));
    tray.on_menu_event(move |app, event| match event.id.as_ref() {
        "show" => show(app),
        "login" => {
            let auto = app.autolaunch();
            let _ = if auto.is_enabled().unwrap_or(false) { auto.disable() } else { auto.enable() };
            let _ = login.set_checked(auto.is_enabled().unwrap_or(false));
        }
        "quit" => app.exit(0),
        _ => {}
    })
    .build(app)?;
    Ok(())
}

fn sounds_dir(app: &tauri::App) -> tauri::Result<PathBuf> {
    let bundled = app.path().resource_dir()?.join("sounds");
    // Only tauri dev may fall back to the source tree. Keep the builder's
    // absolute checkout path out of release binaries.
    #[cfg(debug_assertions)]
    if !bundled.is_dir() {
        return Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sounds"));
    }
    Ok(bundled)
}

/// Opens the device window and starts playback from key input. Preferences arrive in #11.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        // Closing the window hides it: typing keeps sounding until Quit.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![device, set_state, preview])
        .setup(|app| {
            let (cartridges, failed) = Cartridge::load_all(&sounds_dir(app)?);
            let credits = about_text(cartridges.iter().flat_map(|c| c.attributions.iter().map(move |a| (c.name.as_str(), a.as_str()))));
            for (id, rule) in failed {
                eprintln!("cartridge {id} refused: {rule}");
            }
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            let prefs = app.path().app_config_dir()?.join("prefs.json");
            let restored = load_prefs(&prefs);
            let mut player = Player { engine: Engine::start()?, cartridges, state: restored, picker: Picker::new(seed), prefs, saved: restored, dirty: false, seq: 0 };
            player.apply(restored);
            let player: Shared = Arc::new(Mutex::new(player));
            app.manage(player.clone());
            let (handle, feed_player) = (app.handle().clone(), player.clone());
            std::thread::Builder::new().name("cw-feed".into()).spawn(move || feed(handle, feed_player))?;
            if std::env::var_os("CW_DIAG").is_some() {
                let diag_player = player.clone();
                std::thread::Builder::new().name("cw-diag".into()).spawn(move || diagnostics(diag_player))?;
            }
            input::start(move |group, edge| lock(&player).sound(group, edge));
            if input::status() != input::Status::Listening {
                input::request_access();
            }
            tray(app, credits)?;
            // Started at login: stay in the tray.
            if std::env::args().any(|a| a == "--hidden")
                && let Some(w) = app.get_webview_window("main")
            {
                w.hide()?;
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building CW-KBD-01")
        .run(|app, event| match event {
            RunEvent::Exit => lock(&app.state::<Shared>()).flush(),
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => show(app),
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_round_trip_and_survive_bad_files() {
        let dir = std::env::temp_dir().join(format!("cw-prefs-{}", std::process::id()));
        let path = dir.join("nested").join("prefs.json");
        assert_eq!(load_prefs(&path), State::default(), "no file yet");
        let s = State { slot: Some(3), power: false, mute: true, level: 4 };
        save_prefs(&path, s).unwrap();
        assert_eq!(load_prefs(&path), s);
        assert!(!path.with_extension("json.tmp").exists(), "temporary file renamed away");
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(load_prefs(&path), State::default(), "corrupt file");
        std::fs::write(&path, r#"{"slot":9,"power":true,"mute":false,"level":99}"#).unwrap();
        assert_eq!(load_prefs(&path), State { slot: Some(1), power: true, mute: false, level: 16 }, "out of range");
        std::fs::write(&path, r#"{"slot":null,"power":true,"mute":false,"level":5}"#).unwrap();
        assert_eq!(load_prefs(&path).slot, Some(1), "never restore an empty dock");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn about_shows_every_sound_credit() {
        let text = about_text([("Mint", "Copyright 2012 eklee · CC BY 3.0.")].into_iter());
        assert!(text.contains("Mint: Copyright 2012 eklee · CC BY 3.0.") && text.contains("no network"));
    }

    #[test]
    fn late_state_updates_are_dropped() {
        let mut last = 0;
        assert!(newer(&mut last, 1) && newer(&mut last, 2) && newer(&mut last, 4));
        assert!(!newer(&mut last, 3), "arrived after 4");
        assert!(!newer(&mut last, 4), "duplicate");
        assert!(newer(&mut last, 1), "a reloaded page starts again at 1");
    }

    #[test]
    fn state_from_the_renderer_is_clamped() {
        let s = State { slot: Some(7), power: true, mute: false, level: 200 }.valid();
        assert_eq!((s.slot, s.level), (None, 16));
        assert_eq!(State::default().valid(), State::default());
        let json: State = serde_json::from_str(r#"{"slot":null,"power":false,"mute":true,"level":3}"#).unwrap();
        assert_eq!(json, State { slot: None, power: false, mute: true, level: 3 });
    }
}
