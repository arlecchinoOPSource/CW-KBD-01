//! Input probe (#7): prints the input status and how many presses and releases each key group
//! has seen, once a second for `seconds` (default 60). It never sees or prints which key was
//! pressed. Pass --request to show macOS's Input Monitoring prompt.
//!
//!   cargo run --release --example input -- [seconds] [--request]

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use cw_kbd_01_lib::cartridge::{Edge, Group};
use cw_kbd_01_lib::input;

static COUNTS: [AtomicU32; 12] = [const { AtomicU32::new(0) }; 12];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let seconds: u32 = args.iter().find_map(|a| a.parse().ok()).unwrap_or(60);
    input::start(|group, edge| {
        let i = Group::ALL.iter().position(|g| *g == group).unwrap() * 2 + usize::from(edge == Edge::Release);
        COUNTS[i].fetch_add(1, Ordering::Relaxed);
    });
    std::thread::sleep(Duration::from_millis(300));
    if args.iter().any(|a| a == "--request") && input::status() != input::Status::Listening {
        input::request_access();
    }
    for t in 0..=seconds {
        let counts = |edge: usize| Group::ALL.iter().enumerate().map(|(i, g)| format!("\"{g:?}\":{}", COUNTS[i * 2 + edge].load(Ordering::Relaxed))).collect::<Vec<_>>().join(",");
        println!("{{\"t\":{t},\"status\":\"{:?}\",\"press\":{{{}}},\"release\":{{{}}}}}", input::status(), counts(0), counts(1));
        std::thread::sleep(Duration::from_secs(1));
    }
}
