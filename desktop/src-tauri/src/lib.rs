pub mod audio;
pub mod cartridge;

/// Opens the device window. Audio, input and preferences arrive in later phases (#6, #7, #11).
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running CW-KBD-01");
}
