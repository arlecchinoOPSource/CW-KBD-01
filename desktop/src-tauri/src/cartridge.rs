//! Cartridge banks (#8) in the format of docs/audio/cartridge-format.md: loading, checks,
//! group fallback and variant choice. Input (#7) hands over only a `Group` and an `Edge`.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::audio::{Picker, Sample};

/// The only keyboard detail that leaves input: which kind of key, never which key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    Key,
    Space,
    Enter,
    Backspace,
    Modifier,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Edge {
    Press,
    Release,
}

impl Group {
    pub const ALL: [Group; 6] = [Group::Key, Group::Space, Group::Enter, Group::Backspace, Group::Modifier, Group::Other];

    fn name(self) -> &'static str {
        match self {
            Group::Key => "key",
            Group::Space => "space",
            Group::Enter => "enter",
            Group::Backspace => "backspace",
            Group::Modifier => "modifier",
            Group::Other => "other",
        }
    }

    /// Where a missing group falls back to. Modifiers fall back to silence.
    fn fallback(self) -> Option<Group> {
        match self {
            Group::Key | Group::Modifier => None,
            _ => Some(Group::Key),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: u32,
    id: String,
    name: String,
    slot: u8,
    #[serde(default)]
    gain_db: f32,
    jitter: Option<Jitter>,
    groups: BTreeMap<String, GroupFiles>,
    samples: BTreeMap<String, SampleRecord>,
    #[serde(default)]
    notices: Vec<String>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(deny_unknown_fields)]
struct Jitter {
    rate: f32,
    gain: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupFiles {
    press: Vec<String>,
    #[serde(default)]
    release: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)] // source and changes are for people and the About view, not for playback.
struct SampleRecord {
    sha256: String,
    source: String,
    license: String,
    attribution: Option<String>,
    changes: Option<String>,
}

/// A loaded, checked cartridge.
pub struct Cartridge {
    pub id: String,
    pub name: String,
    pub slot: u8,
    /// Exact attribution texts the app must show, each once.
    pub attributions: Vec<String>,
    gain: f32,
    jitter: Jitter,
    sounds: HashMap<(Group, Edge), Vec<Arc<Sample>>>,
    last: HashMap<(Group, Edge), usize>,
}

/// Limits from the cartridge format.
const PRESS_MAX_MS: u128 = 300;
const RELEASE_MAX_MS: u128 = 200;
const PRESS_PEAK: f32 = 0.5012; // −6 dBFS
const RELEASE_PEAK: f32 = 0.3548; // −9 dBFS
const ONSET_MS: f32 = 2.0;
const ONSET_LEVEL: f32 = 0.01; // −40 dBFS

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Checks one WAV against the format and returns it decoded.
fn check_wav(path: &Path, edge: Edge) -> Result<Sample, String> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let spec = hound::WavReader::open(path).map_err(|e| format!("{name}: {e}"))?.spec();
    if spec.channels != 1 || spec.bits_per_sample != 16 || spec.sample_format != hound::SampleFormat::Int {
        return Err(format!("{name}: must be 16-bit PCM mono"));
    }
    if spec.sample_rate != 44_100 && spec.sample_rate != 48_000 {
        return Err(format!("{name}: sample rate {} is not 44.1 or 48 kHz", spec.sample_rate));
    }
    let sample = Sample::load(path)?;
    let (max_ms, max_peak) = match edge {
        Edge::Press => (PRESS_MAX_MS, PRESS_PEAK),
        Edge::Release => (RELEASE_MAX_MS, RELEASE_PEAK),
    };
    if sample.duration().as_millis() > max_ms {
        return Err(format!("{name}: longer than {max_ms} ms"));
    }
    let data = sample.data();
    if data.iter().any(|v| v.abs() > max_peak) {
        return Err(format!("{name}: peak above the limit"));
    }
    let onset = data.iter().position(|v| v.abs() > ONSET_LEVEL).ok_or(format!("{name}: silent"))?;
    if onset as f32 * 1000.0 / spec.sample_rate as f32 > ONSET_MS {
        return Err(format!("{name}: sound starts later than {ONSET_MS} ms"));
    }
    Ok(sample)
}

impl Cartridge {
    /// Loads the cartridge in `dir` and checks it against the format. Any failure refuses the
    /// whole cartridge; the error names only a file of the cartridge and the rule.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(dir.join("cartridge.json")).map_err(|e| format!("cartridge.json: {e}"))?;
        let m: Manifest = serde_json::from_str(&text).map_err(|e| format!("cartridge.json: {e}"))?;
        if m.format != 1 {
            return Err(format!("format {} is not supported", m.format));
        }
        let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if m.id != folder || m.id.is_empty() || !m.id.chars().all(|c| c.is_ascii_lowercase()) {
            return Err(format!("id {:?} must be lowercase letters matching the folder", m.id));
        }
        if !(1..=3).contains(&m.slot) {
            return Err(format!("slot {} must be 1, 2 or 3", m.slot));
        }
        if !(-12.0..=0.0).contains(&m.gain_db) {
            return Err(format!("gain_db {} must be -12 to 0", m.gain_db));
        }
        let jitter = m.jitter.unwrap_or(Jitter { rate: 0.03, gain: 0.15 });
        if !(0.0..=0.05).contains(&jitter.rate) || !(0.0..=0.3).contains(&jitter.gain) {
            return Err("jitter out of range".into());
        }
        let mut used = Vec::new();
        let mut sounds = HashMap::new();
        for (group_name, files) in &m.groups {
            let group = Group::ALL.into_iter().find(|g| g.name() == group_name).ok_or(format!("unknown group {group_name:?}"))?;
            if files.press.is_empty() {
                return Err(format!("group {group_name} has no press samples"));
            }
            for (edge, list) in [(Edge::Press, &files.press), (Edge::Release, &files.release)] {
                let mut loaded = Vec::new();
                for file in list {
                    if file.contains('/') || file.contains('\\') {
                        return Err(format!("{file}: samples must sit next to cartridge.json"));
                    }
                    let record = m.samples.get(file).ok_or(format!("{file}: missing from samples"))?;
                    let path = dir.join(file);
                    let bytes = std::fs::read(&path).map_err(|e| format!("{file}: {e}"))?;
                    if hex(&Sha256::digest(&bytes)) != record.sha256 {
                        return Err(format!("{file}: sha256 does not match"));
                    }
                    loaded.push(Arc::new(check_wav(&path, edge)?));
                    used.push(file.clone());
                }
                if !loaded.is_empty() {
                    sounds.insert((group, edge), loaded);
                }
            }
        }
        if !sounds.contains_key(&(Group::Key, Edge::Press)) {
            return Err("group key needs press samples".into());
        }
        used.sort();
        used.dedup();
        if let Some(extra) = m.samples.keys().find(|k| used.binary_search(k).is_err()) {
            return Err(format!("{extra}: listed in samples but not used"));
        }
        for notice in &m.notices {
            if notice.contains("..") || !dir.join(notice).is_file() {
                return Err(format!("notice {notice} is missing"));
            }
        }
        if m.samples.values().any(|s| s.license.starts_with("CC-BY")) && m.notices.is_empty() {
            return Err("CC BY samples need their licence text in notices".into());
        }
        let mut attributions: Vec<String> = m.samples.values().filter_map(|s| s.attribution.clone()).collect();
        attributions.sort();
        attributions.dedup();
        Ok(Self {
            id: m.id,
            name: m.name,
            slot: m.slot,
            attributions,
            gain: 10f32.powf(m.gain_db / 20.0),
            jitter,
            sounds,
            last: HashMap::new(),
        })
    }

    /// Loads every cartridge folder in `dir`, in slot order. A broken one is reported and the rest still load.
    pub fn load_all(dir: &Path) -> (Vec<Cartridge>, Vec<(String, String)>) {
        let mut folders: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("cartridge.json").is_file()).collect();
        folders.sort();
        let (mut ok, mut failed) = (Vec::new(), Vec::new());
        for folder in folders {
            match Cartridge::load(&folder) {
                Ok(c) => ok.push(c),
                Err(e) => failed.push((folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), e)),
            }
        }
        ok.sort_by_key(|c| c.slot);
        (ok, failed)
    }

    /// The sample, gain and rate for one key event after fallback, or None for silence.
    pub fn pick(&mut self, group: Group, edge: Edge, picker: &mut Picker) -> Option<(Arc<Sample>, f32, f32)> {
        let mut source = Some(group);
        let key = loop {
            let g = source?;
            if self.sounds.contains_key(&(g, edge)) {
                break (g, edge);
            }
            source = g.fallback();
        };
        let list = &self.sounds[&key];
        let index = picker.variant(list.len(), self.last.get(&key).copied());
        self.last.insert(key, index);
        let (rate, gain) = picker.jitter(self.jitter.rate, self.jitter.gain);
        Some((list[index].clone(), gain * self.gain, rate))
    }

    /// Number of samples for a group and edge (no fallback).
    pub fn variants(&self, group: Group, edge: Edge) -> usize {
        self.sounds.get(&(group, edge)).map_or(0, Vec::len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::render_offline;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn bundled() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sounds")
    }

    fn all() -> Vec<Cartridge> {
        let (ok, failed) = Cartridge::load_all(&bundled());
        assert!(failed.is_empty(), "{failed:?}");
        ok
    }

    #[test]
    fn three_bundled_cartridges_load_in_slot_order() {
        let c = all();
        let names: Vec<_> = c.iter().map(|c| (c.slot, c.name.as_str())).collect();
        assert_eq!(names, [(1, "Terminal"), (2, "Mint"), (3, "Velvet")]);
        assert_eq!([8, 5, 8], [0, 1, 2].map(|i| c[i].variants(Group::Key, Edge::Press)));
        assert!(c[1].attributions.len() == 1 && c[1].attributions[0].contains("CC BY 3.0"), "Mint carries the Clicky credit");
        assert!(c[0].attributions.is_empty() && c[2].attributions.is_empty());
    }

    #[test]
    fn groups_fall_back_as_specified() {
        let mut c = all().remove(0);
        let mut p = Picker::new(3);
        for g in [Group::Key, Group::Space, Group::Enter, Group::Backspace, Group::Other] {
            assert!(c.pick(g, Edge::Press, &mut p).is_some(), "{g:?} press");
        }
        assert!(c.pick(Group::Modifier, Edge::Press, &mut p).is_none(), "modifiers stay silent");
        for g in Group::ALL {
            assert!(c.pick(g, Edge::Release, &mut p).is_none(), "no release samples yet: {g:?}");
        }
    }

    #[test]
    fn key_variants_never_repeat_back_to_back() {
        for mut c in all() {
            let mut p = Picker::new(11);
            let mut previous: Option<Arc<Sample>> = None;
            for _ in 0..500 {
                let (s, gain, rate) = c.pick(Group::Key, Edge::Press, &mut p).unwrap();
                assert!(previous.as_ref().is_none_or(|prev| !Arc::ptr_eq(prev, &s)), "{} repeated", c.id);
                assert!((0.97..=1.03).contains(&rate) && gain <= c.gain + 1e-6);
                previous = Some(s);
            }
        }
    }

    #[test]
    fn cartridges_are_within_one_db_of_each_other() {
        // Same measure as sounds/build.py: RMS of the loudest 30 ms of each key variant, after gain_db.
        let level = |c: &Cartridge| {
            let list = &c.sounds[&(Group::Key, Edge::Press)];
            let total: f32 = list
                .iter()
                .map(|s| {
                    let d = s.data();
                    let n = (s.rate() as usize * 3 / 100).min(d.len());
                    let best = (0..=d.len() - n).step_by(64).map(|i| d[i..i + n].iter().map(|v| v * v).sum::<f32>()).fold(0.0, f32::max);
                    10.0 * (best / n as f32 * c.gain * c.gain).log10()
                })
                .sum();
            total / list.len() as f32
        };
        let levels: Vec<f32> = all().iter().map(level).collect();
        let spread = levels.iter().cloned().fold(f32::MIN, f32::max) - levels.iter().cloned().fold(f32::MAX, f32::min);
        assert!(spread < 1.0, "levels {levels:?}");
    }

    #[test]
    fn rapid_typing_stays_clean() {
        // 12 keys a second for 20 s with every group mixed in, rendered offline at 48 kHz.
        let groups = [Group::Key, Group::Key, Group::Key, Group::Space, Group::Key, Group::Backspace, Group::Key, Group::Enter, Group::Modifier, Group::Other];
        for mut c in all() {
            let mut p = Picker::new(5);
            let events: Vec<_> = (0..240).filter_map(|i| c.pick(groups[i % groups.len()], Edge::Press, &mut p).map(|(s, g, r)| (i * 4_000, s, g, r))).collect();
            assert_eq!(events.len(), 216, "modifier presses are silent");
            let out = render_offline(&events, 48_000, 240 * 4_000 + 24_000, 1.0);
            let peak = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(out.iter().all(|v| v.is_finite()) && peak <= 1.0, "{} peak {peak}", c.id);
            assert!(peak > 0.2, "{} is audible, peak {peak}", c.id);
        }
    }

    /// Copies the Terminal bank, edits its manifest, and returns the load error ("" if it loads).
    fn broken(edit: impl Fn(&mut serde_json::Value)) -> String {
        static N: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!("cw-cart-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let dir = root.join("terminal");
        std::fs::create_dir_all(dir.join("LICENSES")).unwrap();
        for sub in ["", "LICENSES"] {
            for entry in std::fs::read_dir(bundled().join("terminal").join(sub)).unwrap().flatten() {
                if entry.path().is_file() {
                    std::fs::copy(entry.path(), dir.join(sub).join(entry.file_name())).unwrap();
                }
            }
        }
        let mut m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("cartridge.json")).unwrap()).unwrap();
        edit(&mut m);
        std::fs::write(dir.join("cartridge.json"), m.to_string()).unwrap();
        let err = Cartridge::load(&dir).err().unwrap_or_default();
        std::fs::remove_dir_all(root).unwrap();
        err
    }

    #[test]
    fn bad_cartridges_are_refused() {
        assert_eq!(broken(|_| {}), "", "an unchanged copy loads");
        assert!(broken(|m| m["format"] = 2.into()).contains("format"));
        assert!(broken(|m| m["samples"]["key-01.wav"]["sha256"] = "00".into()).contains("sha256"));
        assert!(broken(|m| m["groups"]["shift"] = serde_json::json!({"press": ["key-01.wav"]})).contains("unknown group"));
        assert!(broken(|m| m["groups"]["key"]["press"] = serde_json::json!(["../mint/key-01.wav"])).contains("next to"));
        assert!(broken(|m| m["gain_db"] = 3.into()).contains("gain_db"));
        assert!(broken(|m| {
            m["groups"].as_object_mut().unwrap().remove("key");
        })
        .contains("key"));
        assert!(broken(|m| m["groups"]["key"]["release"] = serde_json::json!(["space.wav"])).contains("longer than 200 ms"));
    }
}
