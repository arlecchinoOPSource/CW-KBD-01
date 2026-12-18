pub mod audio;
pub mod cartridge;
pub mod input;

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::Manager;

use audio::{Engine, Picker};
use cartridge::Cartridge;

/// What a key event needs: the output, the loaded cartridges and which one is in the slot.
/// Controls (#9) will change `slot`, volume and power; for now slot 1 plays at full volume.
struct Player {
    engine: Engine,
    cartridges: Vec<Cartridge>,
    slot: usize,
    picker: Picker,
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
        .setup(|app| {
            let (cartridges, failed) = Cartridge::load_all(&sounds_dir(app));
            for (id, rule) in failed {
                eprintln!("cartridge {id} refused: {rule}");
            }
            let engine = Engine::start()?;
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
            let player = Mutex::new(Player { engine, cartridges, slot: 0, picker: Picker::new(seed) });
            input::start(move |group, edge| {
                let mut guard = player.lock().unwrap_or_else(|e| e.into_inner());
                let Player { engine, cartridges, slot, picker } = &mut *guard;
                if let Some((sample, gain, rate)) = cartridges.get_mut(*slot).and_then(|c| c.pick(group, edge, picker)) {
                    engine.play(&sample, gain, rate);
                }
            });
            if input::status() != input::Status::Listening {
                input::request_access();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running CW-KBD-01");
}
