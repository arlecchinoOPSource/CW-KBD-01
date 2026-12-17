//! Measures press-to-output latency on the real output device (#6). Plays a silent sample, so
//! nothing is heard. Prints one JSON object.
//!
//!   cargo run --release --example latency                 default output, 500 presses
//!   cargo run --release --example latency -- "Device"     also switches to "Device" and back mid-run
//!   cargo run --release --example latency -- --list       lists output devices

use std::sync::Arc;
use std::time::{Duration, Instant};

use cw_kbd_01_lib::audio::{Engine, Picker, Sample};

const PRESSES: usize = 500;

fn percentile(sorted: &[f64], p: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

fn main() {
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("--list") {
        for name in Engine::devices() {
            println!("{name}");
        }
        return;
    }
    let engine = Engine::start().expect("open output");
    let start_info = engine.info();
    let mut latencies = engine.record_latency(PRESSES * 2);
    let silent = Arc::new(Sample::new(vec![0.0; 9_600], 48_000));
    let mut picker = Picker::new(0x5eed);
    let mut switches = Vec::new();
    let began = Instant::now();
    for press in 0..PRESSES {
        if let Some(name) = &arg {
            // Switch away a third of the way in and back at two thirds, timing each reopen.
            if press == PRESSES / 3 || press == 2 * PRESSES / 3 {
                let target = if press == PRESSES / 3 { Some(name.clone()) } else { None };
                let t = Instant::now();
                let result = engine.set_device(target);
                switches.push(format!(
                    "{{\"to\":\"{}\",\"ok\":{},\"reopen_ms\":{:.1}}}",
                    engine.info().device,
                    result.is_ok(),
                    t.elapsed().as_secs_f64() * 1e3
                ));
            }
        }
        let (rate, gain) = picker.jitter(0.03, 0.15);
        engine.play(&silent, gain, rate);
        // 10–60 ms apart, so presses overlap like fast typing.
        let (spread, _) = picker.jitter(0.5, 0.0);
        std::thread::sleep(Duration::from_secs_f64((10.0 + 50.0 * f64::from(spread - 0.5)) / 1e3));
    }
    std::thread::sleep(Duration::from_millis(200));
    let (mut wait, mut output, mut total) = (Vec::new(), Vec::new(), Vec::new());
    while let Ok(l) = latencies.pop() {
        wait.push(l.wait.as_secs_f64() * 1e3);
        output.push(l.output.as_secs_f64() * 1e3);
        total.push(l.total().as_secs_f64() * 1e3);
    }
    for v in [&mut wait, &mut output, &mut total] {
        v.sort_by(f64::total_cmp);
    }
    let stats = |v: &[f64]| format!("{{\"p50\":{:.2},\"p95\":{:.2},\"p99\":{:.2},\"max\":{:.2}}}", percentile(v, 0.5), percentile(v, 0.95), percentile(v, 0.99), v[v.len() - 1]);
    let over = total.iter().filter(|&&t| t > 20.0).count();
    println!(
        "{{\"device\":\"{}\",\"sample_rate\":{},\"channels\":{},\"buffer_frames\":{},\"presses\":{},\"measured\":{},\"played\":{},\"seconds\":{:.1},\"wait_ms\":{},\"output_ms\":{},\"total_ms\":{},\"over_20ms\":{},\"reroutes\":{},\"switches\":[{}]}}",
        start_info.device,
        start_info.sample_rate,
        start_info.channels,
        start_info.buffer_frames.map_or("null".into(), |f| f.to_string()),
        PRESSES,
        total.len(),
        engine.played(),
        began.elapsed().as_secs_f64(),
        stats(&wait),
        stats(&output),
        stats(&total),
        over,
        engine.reroutes(),
        switches.join(",")
    );
}
