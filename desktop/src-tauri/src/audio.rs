//! Native sample playback (#6). Samples are decoded once into memory; a key press becomes a
//! `Play` command on a lock-free ring, and the output callback mixes up to `MAX_VOICES` voices.
//! The callback never allocates, blocks or logs. Nothing here knows which key was pressed.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, ErrorKind, SampleFormat, StreamConfig, SupportedBufferSize};

/// Voices sounding at once. A new press past this steals the oldest, which fades out.
pub const MAX_VOICES: usize = 8;
/// Slots include room for voices that are fading out after being stolen.
const SLOTS: usize = MAX_VOICES + 4;
/// Frames a stolen voice takes to fade out (about 1.5 ms), so stealing does not click.
const STEAL_FADE: u32 = 64;
/// Time constant of gain and mute changes, so they do not zipper or click.
const GAIN_SMOOTHING: f32 = 0.005;
/// Output above this level is softly limited so overlapping presses never clip.
const LIMIT_KNEE: f32 = 0.8;
/// Frames per callback we ask for. Small buffers mean low latency; the device may round it.
const WANTED_BUFFER: u32 = 128;

/// A decoded mono sample.
pub struct Sample {
    data: Box<[f32]>,
    rate: u32,
}

impl Sample {
    pub fn new(data: Vec<f32>, rate: u32) -> Self {
        Self { data: data.into_boxed_slice(), rate }
    }

    /// Reads a 16-bit PCM or 32-bit float WAV. Stereo is downmixed to mono.
    pub fn load(path: &Path) -> Result<Self, String> {
        let mut reader = hound::WavReader::open(path).map_err(|e| e.to_string())?;
        let spec = reader.spec();
        let raw: Vec<f32> = match (spec.sample_format, spec.bits_per_sample) {
            (hound::SampleFormat::Int, 16) => reader.samples::<i16>().map(|s| s.map(|v| f32::from(v) / 32768.0)).collect::<Result<_, _>>(),
            (hound::SampleFormat::Float, 32) => reader.samples::<f32>().collect::<Result<_, _>>(),
            (format, bits) => return Err(format!("unsupported WAV: {bits}-bit {format:?}")),
        }
        .map_err(|e| e.to_string())?;
        let channels = usize::from(spec.channels.max(1));
        let mono = raw.chunks(channels).map(|frame| frame.iter().sum::<f32>() / channels as f32).collect();
        Ok(Self::new(mono, spec.sample_rate))
    }

    pub fn data(&self) -> &[f32] {
        &self.data
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    pub fn duration(&self) -> Duration {
        Duration::from_secs_f64(self.data.len() as f64 / f64::from(self.rate))
    }
}

/// Picks a variant other than the last one, with Terminal's small rate and gain jitter.
pub struct Picker {
    state: u64,
}

impl Picker {
    pub fn new(seed: u64) -> Self {
        Self { state: seed | 1 }
    }

    fn next(&mut self) -> f32 {
        // xorshift64*: enough randomness for variant choice, no dependency.
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        (self.state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Index into `count` variants, never `last` again when there is a choice.
    pub fn variant(&mut self, count: usize, last: Option<usize>) -> usize {
        if count <= 1 {
            return 0;
        }
        let mut index = ((self.next() * count as f32) as usize).min(count - 1);
        if Some(index) == last {
            index = (index + 1) % count;
        }
        index
    }

    /// Playback rate 1 ± `rate` and gain 1 − `gain`..1.
    pub fn jitter(&mut self, rate: f32, gain: f32) -> (f32, f32) {
        (1.0 - rate + 2.0 * rate * self.next(), 1.0 - gain * self.next())
    }
}

struct Play {
    sample: Arc<Sample>,
    gain: f32,
    rate: f32,
    at: Instant,
}

#[derive(Clone, Copy)]
struct Voice {
    position: f64,
    step: f64,
    gain: f32,
    fade: Option<u32>,
    age: u64,
}

/// Mixer state owned by the output callback. Samples stay alive in the caller's bank, so
/// dropping a finished voice's `Arc` in the callback never frees memory there.
pub struct Mixer {
    voices: [Option<(Arc<Sample>, Voice)>; SLOTS],
    commands: rtrb::Consumer<Play>,
    shared: Arc<Shared>,
    rate: f32,
    gain: f32,
    started: u64,
}

/// Values the app sets and the callback reads.
pub struct Shared {
    volume: AtomicU32,
    muted: AtomicBool,
    lost: AtomicBool,
    rerouted: AtomicU32,
    latencies: Mutex<Option<rtrb::Producer<Latency>>>,
    played: AtomicU64,
}

impl Shared {
    fn new() -> Self {
        Self {
            volume: AtomicU32::new(1.0f32.to_bits()),
            muted: AtomicBool::new(false),
            lost: AtomicBool::new(false),
            rerouted: AtomicU32::new(0),
            latencies: Mutex::new(None),
            played: AtomicU64::new(0),
        }
    }
}

/// How long one press took to reach the output: queue wait plus the device's own delay.
#[derive(Clone, Copy, Debug)]
pub struct Latency {
    pub wait: Duration,
    pub output: Duration,
}

impl Latency {
    pub fn total(&self) -> Duration {
        self.wait + self.output
    }
}

impl Mixer {
    fn new(commands: rtrb::Consumer<Play>, shared: Arc<Shared>, rate: u32) -> Self {
        Self { voices: std::array::from_fn(|_| None), commands, shared, rate: rate as f32, gain: 0.0, started: 0 }
    }

    fn start(&mut self, play: Play) {
        self.started += 1;
        let voice = Voice {
            position: 0.0,
            step: f64::from(play.rate) * f64::from(play.sample.rate) / f64::from(self.rate),
            gain: play.gain,
            fade: None,
            age: self.started,
        };
        let sounding = self.voices.iter().flatten().filter(|(_, v)| v.fade.is_none()).count();
        if sounding >= MAX_VOICES
            && let Some((_, oldest)) = self.voices.iter_mut().flatten().filter(|(_, v)| v.fade.is_none()).min_by_key(|(_, v)| v.age)
        {
            oldest.fade = Some(STEAL_FADE);
        }
        let slot = match self.voices.iter().position(Option::is_none) {
            Some(free) => free,
            // Every slot is fading: replace the oldest one outright.
            None => self.voices.iter().enumerate().min_by_key(|(_, v)| v.as_ref().map_or(0, |(_, v)| v.age)).map_or(0, |(i, _)| i),
        };
        self.voices[slot] = Some((play.sample, voice));
    }

    /// Fills an interleaved buffer. `output_delay` is the device's predicted delay to the speaker.
    pub fn render(&mut self, data: &mut [f32], channels: usize, now: Instant, output_delay: Duration) {
        let muted = self.shared.muted.load(Ordering::Relaxed);
        while let Ok(play) = self.commands.pop() {
            self.shared.played.fetch_add(1, Ordering::Relaxed);
            if let Ok(mut guard) = self.shared.latencies.try_lock()
                && let Some(latencies) = guard.as_mut()
            {
                let _ = latencies.push(Latency { wait: now.saturating_duration_since(play.at), output: output_delay });
            }
            if !muted {
                self.start(play);
            }
        }
        let target = if muted { 0.0 } else { f32::from_bits(self.shared.volume.load(Ordering::Relaxed)) };
        let smoothing = 1.0 - (-1.0 / (GAIN_SMOOTHING * self.rate)).exp();
        for frame in data.chunks_mut(channels.max(1)) {
            self.gain += (target - self.gain) * smoothing;
            let mut mix = 0.0f32;
            for slot in &mut self.voices {
                let Some((sample, voice)) = slot else { continue };
                let index = voice.position as usize;
                if index + 1 >= sample.data.len() || voice.fade == Some(0) {
                    *slot = None;
                    continue;
                }
                let t = (voice.position - index as f64) as f32;
                let value = sample.data[index] * (1.0 - t) + sample.data[index + 1] * t;
                let envelope = voice.fade.map_or(1.0, |left| left as f32 / STEAL_FADE as f32);
                mix += value * voice.gain * envelope;
                voice.position += voice.step;
                if let Some(left) = voice.fade.as_mut() {
                    *left -= 1;
                }
            }
            frame.fill(limit(mix * self.gain));
        }
    }

    #[cfg(test)]
    fn sounding(&self) -> usize {
        self.voices.iter().flatten().filter(|(_, v)| v.fade.is_none()).count()
    }
}

/// Renders presses offline through the same mixer: `(start frame, sample, gain, rate)`, for
/// tests and audition files. Volume is the knob level 0–1.
pub fn render_offline(events: &[(usize, Arc<Sample>, f32, f32)], rate: u32, frames: usize, volume: f32) -> Vec<f32> {
    let (mut producer, consumer) = rtrb::RingBuffer::new(events.len().max(1));
    let shared = Arc::new(Shared::new());
    shared.volume.store((volume * volume).to_bits(), Ordering::Relaxed);
    let mut mixer = Mixer::new(consumer, shared, rate);
    mixer.gain = volume * volume;
    let mut out = vec![0.0; frames];
    let mut next = 0;
    for (start, block) in (0..frames).step_by(64).map(|s| (s, (s + 64).min(frames))) {
        while next < events.len() && events[next].0 < block {
            let (_, sample, gain, rate) = &events[next];
            let _ = producer.push(Play { sample: sample.clone(), gain: *gain, rate: *rate, at: Instant::now() });
            next += 1;
        }
        mixer.render(&mut out[start..block], 1, Instant::now(), Duration::ZERO);
    }
    out
}

/// Soft knee: unchanged below `LIMIT_KNEE`, then approaches full scale and never passes it.
pub fn limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= LIMIT_KNEE {
        return x;
    }
    let room = 1.0 - LIMIT_KNEE;
    x.signum() * (LIMIT_KNEE + room * ((a - LIMIT_KNEE) / room).tanh())
}

/// The output stream and the queue that feeds it.
pub struct Engine {
    inner: Arc<Inner>,
}

struct Inner {
    commands: Mutex<rtrb::Producer<Play>>,
    mixer: Arc<Mutex<Mixer>>,
    shared: Arc<Shared>,
    stream: Mutex<Option<cpal::Stream>>,
    device: Mutex<Option<String>>,
    info: Mutex<OutputInfo>,
    stop: AtomicBool,
}

/// What the current stream runs on.
#[derive(Clone, Debug, Default)]
pub struct OutputInfo {
    pub device: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub buffer_frames: Option<u32>,
}

impl Engine {
    /// Opens the system default output. Volume starts at 1, unmuted.
    pub fn start() -> Result<Self, String> {
        let (producer, consumer) = rtrb::RingBuffer::new(256);
        let shared = Arc::new(Shared::new());
        let inner = Arc::new(Inner {
            commands: Mutex::new(producer),
            mixer: Arc::new(Mutex::new(Mixer::new(consumer, shared.clone(), 48_000))),
            shared,
            stream: Mutex::new(None),
            device: Mutex::new(None),
            info: Mutex::new(OutputInfo::default()),
            stop: AtomicBool::new(false),
        });
        // No output device at launch (none plugged in, a headless machine) is not fatal: the app
        // starts silent and the watcher below opens the output once a device appears.
        if inner.open().is_err() {
            inner.shared.lost.store(true, Ordering::Relaxed);
        }
        // Reopens the output when its device disappears and no default replaces it.
        let watcher = Arc::downgrade(&inner);
        std::thread::Builder::new()
            .name("cw-audio-watch".into())
            .spawn(move || {
                while let Some(inner) = watcher.upgrade() {
                    if inner.stop.load(Ordering::Relaxed) {
                        break;
                    }
                    if inner.shared.lost.swap(false, Ordering::Relaxed) && inner.open().is_err() {
                        inner.shared.lost.store(true, Ordering::Relaxed);
                    }
                    drop(inner);
                    std::thread::sleep(Duration::from_millis(250));
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { inner })
    }

    /// Plays a preloaded sample. Returns false if the queue is full (the press is dropped).
    pub fn play(&self, sample: &Arc<Sample>, gain: f32, rate: f32) -> bool {
        let play = Play { sample: sample.clone(), gain, rate, at: Instant::now() };
        self.inner.commands.lock().map(|mut q| q.push(play).is_ok()).unwrap_or(false)
    }

    /// Volume 0–1 on the device knob's scale; the gain follows Terminal's squared curve.
    pub fn set_volume(&self, level: f32) {
        let level = level.clamp(0.0, 1.0);
        self.inner.shared.volume.store((level * level).to_bits(), Ordering::Relaxed);
    }

    pub fn set_muted(&self, muted: bool) {
        self.inner.shared.muted.store(muted, Ordering::Relaxed);
    }

    /// Moves output to a named device, or back to the system default with `None`.
    pub fn set_device(&self, name: Option<String>) -> Result<(), String> {
        *self.inner.device.lock().map_err(|e| e.to_string())? = name;
        self.inner.open()
    }

    pub fn info(&self) -> OutputInfo {
        self.inner.info.lock().map(|i| i.clone()).unwrap_or_default()
    }

    /// Times the system rerouted the default output since start.
    pub fn reroutes(&self) -> u32 {
        self.inner.shared.rerouted.load(Ordering::Relaxed)
    }

    /// Presses the callback has taken from the queue.
    pub fn played(&self) -> u64 {
        self.inner.shared.played.load(Ordering::Relaxed)
    }

    /// Starts recording per-press latency for measurement; read it back from the returned consumer.
    pub fn record_latency(&self, capacity: usize) -> rtrb::Consumer<Latency> {
        let (producer, consumer) = rtrb::RingBuffer::new(capacity);
        if let Ok(mut slot) = self.inner.shared.latencies.lock() {
            *slot = Some(producer);
        }
        consumer
    }

    /// Names of the output devices, for a later preferences menu (#11) and for tests.
    pub fn devices() -> Vec<String> {
        cpal::default_host()
            .output_devices()
            .map(|devices| devices.filter_map(|d| d.description().ok().map(|d| d.name().to_string())).collect())
            .unwrap_or_default()
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.inner.stop.store(true, Ordering::Relaxed);
        if let Ok(mut stream) = self.inner.stream.lock() {
            stream.take();
        }
    }
}

impl Inner {
    fn open(&self) -> Result<(), String> {
        let host = cpal::default_host();
        let wanted = self.device.lock().map_err(|e| e.to_string())?.clone();
        let device = match &wanted {
            Some(name) => host
                .output_devices()
                .map_err(|e| e.to_string())?
                .find(|d| d.description().is_ok_and(|desc| desc.name() == name))
                .ok_or_else(|| format!("no output device named {name}"))?,
            None => host.default_output_device().ok_or("no default output device")?,
        };
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        if supported.sample_format() != SampleFormat::F32 {
            return Err(format!("output format {:?} is not supported", supported.sample_format()));
        }
        let mut config: StreamConfig = supported.config();
        let fixed = match supported.buffer_size() {
            SupportedBufferSize::Range { min, max } => Some(WANTED_BUFFER.clamp(*min, *max)),
            _ => None,
        };
        // Ask for a small fixed buffer; fall back to the device default if it refuses.
        let mut stream = None;
        if let Some(frames) = fixed {
            config.buffer_size = BufferSize::Fixed(frames);
            stream = self.build(&device, config).ok();
        }
        let stream = match stream {
            Some(stream) => stream,
            None => {
                config.buffer_size = BufferSize::Default;
                self.build(&device, config)?
            }
        };
        if let Ok(mut mixer) = self.mixer.lock() {
            mixer.rate = config.sample_rate as f32;
        }
        stream.play().map_err(|e| e.to_string())?;
        if let Ok(mut info) = self.info.lock() {
            *info = OutputInfo {
                device: device.description().map(|d| d.name().to_string()).unwrap_or_default(),
                sample_rate: config.sample_rate,
                channels: config.channels,
                buffer_frames: match config.buffer_size {
                    BufferSize::Fixed(frames) => Some(frames),
                    BufferSize::Default => None,
                },
            };
        }
        // Replacing the stream drops the old one, which stops its callback.
        *self.stream.lock().map_err(|e| e.to_string())? = Some(stream);
        Ok(())
    }

    fn build(&self, device: &cpal::Device, config: StreamConfig) -> Result<cpal::Stream, String> {
        let mixer = self.mixer.clone();
        let shared = self.shared.clone();
        let channels = usize::from(config.channels);
        device
            .build_output_stream::<f32, _, _>(
                config,
                move |data, info| {
                    let stamp = info.timestamp();
                    let delay = stamp.playback.duration_since(stamp.callback);
                    // try_lock: only a stream rebuild holds the mixer, and then silence is fine.
                    match mixer.try_lock() {
                        Ok(mut mixer) => mixer.render(data, channels, Instant::now(), delay),
                        Err(_) => data.fill(0.0),
                    }
                },
                move |error| match error.kind() {
                    ErrorKind::DeviceChanged => {
                        shared.rerouted.fetch_add(1, Ordering::Relaxed);
                    }
                    ErrorKind::DeviceNotAvailable => shared.lost.store(true, Ordering::Relaxed),
                    _ => {}
                },
                None,
            )
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn mixer() -> (rtrb::Producer<Play>, Mixer, Arc<Shared>) {
        let (producer, consumer) = rtrb::RingBuffer::new(64);
        let shared = Arc::new(Shared::new());
        (producer, Mixer::new(consumer, shared.clone(), RATE), shared)
    }

    fn play(q: &mut rtrb::Producer<Play>, sample: &Arc<Sample>) {
        assert!(q.push(Play { sample: sample.clone(), gain: 1.0, rate: 1.0, at: Instant::now() }).is_ok());
    }

    fn render(m: &mut Mixer, frames: usize) -> Vec<f32> {
        let mut out = vec![0.0; frames * 2];
        m.render(&mut out, 2, Instant::now(), Duration::ZERO);
        out.chunks(2).map(|f| f[0]).collect()
    }

    fn constant(level: f32, frames: usize) -> Arc<Sample> {
        Arc::new(Sample::new(vec![level; frames], RATE))
    }

    fn settle(m: &mut Mixer) {
        // Let the start-up gain ramp reach the target before measuring levels.
        render(m, RATE as usize / 10);
    }

    #[test]
    fn overlapping_full_scale_presses_never_clip() {
        let (mut q, mut m, _) = mixer();
        settle(&mut m);
        let loud = constant(1.0, 4_800);
        for _ in 0..MAX_VOICES {
            play(&mut q, &loud);
        }
        let out = render(&mut m, 2_000);
        let peak = out.iter().fold(0.0f32, |p, x| p.max(x.abs()));
        assert!(peak <= 1.0 && peak > 0.95, "peak {peak}");
        assert!(out.iter().all(|x| x.is_finite()));
    }

    #[test]
    fn quiet_signals_pass_unchanged() {
        assert_eq!(limit(0.5), 0.5);
        assert_eq!(limit(-0.8), -0.8);
        assert!(limit(10.0) <= 1.0 && limit(-10.0) >= -1.0 && limit(0.9) < 0.9);
    }

    #[test]
    fn stealing_keeps_the_voice_limit_without_clicks() {
        let (mut q, mut m, _) = mixer();
        settle(&mut m);
        let level = constant(0.1, 48_000);
        for _ in 0..MAX_VOICES {
            play(&mut q, &level);
        }
        let before = render(&mut m, 100);
        // The new presses are silent, so any jump would come from cutting the stolen voices.
        let silent = constant(0.0, 48_000);
        play(&mut q, &silent);
        play(&mut q, &silent);
        let after = render(&mut m, 200);
        assert_eq!(m.sounding(), MAX_VOICES);
        let jump = (after[0] - before[99]).abs();
        assert!(jump < 0.02, "jump {jump}");
        for pair in after.windows(2) {
            assert!((pair[1] - pair[0]).abs() < 0.01);
        }
    }

    #[test]
    fn volume_follows_squared_curve_and_mute_ramps() {
        let (mut q, mut m, shared) = mixer();
        shared.volume.store(0.25f32.to_bits(), Ordering::Relaxed); // knob at 0.5
        settle(&mut m);
        let level = constant(0.5, 48_000);
        play(&mut q, &level);
        render(&mut m, 2_400);
        let steady = render(&mut m, 10)[9];
        assert!((steady - 0.125).abs() < 1e-3, "steady {steady}");
        shared.muted.store(true, Ordering::Relaxed);
        let out = render(&mut m, 2_400);
        assert!((out[0] - steady).abs() < 0.01, "mute must ramp, not cut");
        assert!(out[2_399].abs() < 1e-3, "silent after 50 ms");
    }

    #[test]
    fn muted_presses_are_not_started() {
        let (mut q, mut m, shared) = mixer();
        shared.muted.store(true, Ordering::Relaxed);
        play(&mut q, &constant(0.5, 100));
        render(&mut m, 10);
        assert_eq!(m.sounding(), 0);
        assert_eq!(shared.played.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn samples_are_resampled_to_the_device_rate() {
        let (mut q, mut m, _) = mixer();
        settle(&mut m);
        play(&mut q, &Arc::new(Sample::new(vec![0.5; 441], 44_100))); // 10 ms
        let out = render(&mut m, 1_000);
        let sounding = out.iter().filter(|x| x.abs() > 0.1).count();
        assert!((478..=481).contains(&sounding), "{sounding} frames at 48 kHz");
    }

    #[test]
    fn picker_never_repeats_and_reaches_every_variant() {
        let mut p = Picker::new(7);
        let mut last = None;
        let mut seen = [0usize; 5];
        for _ in 0..1_000 {
            let i = p.variant(5, last);
            assert_ne!(Some(i), last);
            seen[i] += 1;
            last = Some(i);
        }
        assert!(seen.iter().all(|&n| n > 120), "{seen:?}");
        for _ in 0..1_000 {
            let (rate, gain) = p.jitter(0.03, 0.15);
            assert!((0.97..=1.03).contains(&rate) && (0.85..=1.0).contains(&gain));
        }
    }

    #[test]
    fn wav_files_load_as_mono() {
        let path = std::env::temp_dir().join(format!("cw-audio-test-{}.wav", std::process::id()));
        let spec = hound::WavSpec { channels: 2, sample_rate: 44_100, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut w = hound::WavWriter::create(&path, spec).unwrap();
        for _ in 0..100 {
            w.write_sample(16_384i16).unwrap();
            w.write_sample(0i16).unwrap();
        }
        w.finalize().unwrap();
        let s = Sample::load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!((s.data.len(), s.rate), (100, 44_100));
        assert!((s.data[0] - 0.25).abs() < 1e-4);
    }
}
