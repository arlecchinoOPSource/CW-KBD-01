//! Auditions the bundled cartridges (#8): types the same phrase on each and writes one WAV per
//! cartridge, or plays them live with --play.
//!
//!   cargo run --release --example audition -- <out dir>      writes terminal.wav, mint.wav, velvet.wav
//!   cargo run --release --example audition -- --play         plays each cartridge on the default output

use std::path::PathBuf;
use std::time::Duration;

use cw_kbd_01_lib::audio::{render_offline, Engine, Picker};
use cw_kbd_01_lib::cartridge::{Cartridge, Edge, Group};

/// Key groups and the gap before each, in ms: steady typing, a fast burst, a correction,
/// a Shift that must stay silent, Enter and an arrow key.
fn phrase() -> Vec<(Group, u32)> {
    let mut keys = Vec::new();
    for word in ["candid", "wonder", "keyboard"] {
        keys.extend(std::iter::repeat_n((Group::Key, 140), word.len()));
        keys.push((Group::Space, 160));
    }
    keys.extend(std::iter::repeat_n((Group::Key, 45), 12)); // about 22 keys a second
    keys.extend([(Group::Backspace, 220), (Group::Backspace, 120), (Group::Modifier, 200), (Group::Key, 90), (Group::Key, 120), (Group::Enter, 260), (Group::Other, 240)]);
    keys
}

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let (cartridges, failed) = Cartridge::load_all(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sounds"));
    for (id, error) in &failed {
        eprintln!("{id}: {error}");
    }
    let engine = (arg == "--play").then(|| Engine::start().expect("open output"));
    for mut c in cartridges {
        let mut picker = Picker::new(0xc0de);
        if let Some(engine) = &engine {
            println!("{}", c.name);
            for (group, gap) in phrase() {
                std::thread::sleep(Duration::from_millis(u64::from(gap)));
                if let Some((sample, gain, rate)) = c.pick(group, Edge::Press, &mut picker) {
                    engine.play(&sample, gain, rate);
                }
            }
            std::thread::sleep(Duration::from_millis(800));
            continue;
        }
        let rate = 48_000usize;
        let mut at = 0;
        let mut events = Vec::new();
        for (group, gap) in phrase() {
            at += gap as usize * rate / 1000;
            if let Some((sample, gain, r)) = c.pick(group, Edge::Press, &mut picker) {
                events.push((at, sample, gain, r));
            }
        }
        let out = render_offline(&events, rate as u32, at + rate / 2, 1.0);
        let path = PathBuf::from(&arg).join(format!("{}.wav", c.id));
        let spec = hound::WavSpec { channels: 1, sample_rate: rate as u32, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut w = hound::WavWriter::create(&path, spec).expect("create wav");
        for v in &out {
            w.write_sample((v.clamp(-1.0, 1.0) * 32767.0) as i16).expect("write");
        }
        w.finalize().expect("finish wav");
        let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        println!("{}: {} presses, peak {:.1} dBFS -> {}", c.name, events.len(), 20.0 * peak.log10(), path.display());
    }
}
