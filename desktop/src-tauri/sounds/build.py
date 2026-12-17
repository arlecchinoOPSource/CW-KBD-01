"""Builds the three cartridge banks (#8) from a checkout of Arlecchino's Terminal Journal.

    python3 build.py /path/to/Arlecchino-s-Terminal-Journal

Terminal = Thock (CC0), Mint = Clicky (CC BY 3.0), Velvet = Thock made darker and softer
here (CC0 derivative). Writes terminal/, mint/ and velvet/ next to this file, each with
cartridge.json in the format of docs/audio/cartridge-format.md. Loudness is balanced with
each cartridge's gain_db so all three sound equally loud. Standard library only.
"""
import hashlib, json, math, shutil, struct, sys, wave
from pathlib import Path

HERE = Path(__file__).resolve().parent
RATE = 44100
GROUPS = ['key', 'space', 'enter', 'backspace']

THOCK_SOURCE = 'https://opengameart.org/node/122745 (unicaegames, Keyboard Soundpack #1)'
CLICKY_SOURCE = 'https://opengameart.org/content/single-key-press-sounds (eklee, extracted by qubodup)'
CLICKY_CREDIT = ('Copyright 2012 eklee (freesound.org/people/eklee) · Copyright 2012 qubodup '
                 '(freesound.org/people/qubodup), extraction of single sounds · CC BY 3.0. '
                 'Modified: trimmed and levelled.')
# Terminal's record of which original clip each file came from (docs/audio/inventory.md).
ORIGIN = {
    'thock': {'key-01': 'keypress-001', 'key-02': 'keypress-004', 'key-03': 'keypress-013', 'key-04': 'keypress-017',
              'key-05': 'keypress-019', 'key-06': 'keypress-029', 'key-07': 'keypress-007', 'key-08': 'keypress-027',
              'space': 'keypress-012', 'enter': 'keypress-006', 'backspace': 'keypress-030'},
    'clicky': {'key-01': 'eklee-KeyPressMac01', 'key-02': 'eklee-KeyPressMac03', 'key-03': 'eklee-KeyPressMac04',
               'key-04': 'eklee-KeyPressMac05', 'key-05': 'eklee-KeyPressMac07', 'space': 'eklee-KeyPressMac02',
               'enter': 'eklee-KeyPressOld04', 'backspace': 'eklee-KeyPressMac06'},
}
VELVET_CHANGES = 'Velvet: 8 % slower, low-passed at 2.2 kHz (12 dB/oct), 1 ms fade-in, 12 ms fade-out, peak −6 dBFS, lead-in trimmed to 0.5 ms. '
TERMINAL_CHANGES = 'Terminal Journal: trimmed to the keystroke, 12 ms fade-out, peak −6 dBFS, mono.'


def read(path):
    with wave.open(str(path)) as w:
        assert (w.getnchannels(), w.getsampwidth(), w.getframerate()) == (1, 2, RATE), path
        data = w.readframes(w.getnframes())
    return [v / 32768 for v in struct.unpack('<%dh' % (len(data) // 2), data)]


def write(path, samples):
    with wave.open(str(path), 'wb') as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(RATE)
        w.writeframes(struct.pack('<%dh' % len(samples), *(max(-32768, min(32767, round(v * 32768))) for v in samples)))


def lowpass(x, hz):
    a = 1 - math.exp(-2 * math.pi * hz / RATE)
    y, out = 0.0, []
    for v in x:
        y += a * (v - y)
        out.append(y)
    return out


def velvet(x):
    """Darker and softer: 8 % slower, two one-pole low-passes at 2.2 kHz, 1 ms fade-in, 12 ms fade-out,
    peak −6 dBFS, lead-in trimmed to 0.5 ms."""
    step, slow = 0.92, []
    for i in range(min(int((len(x) - 1) / step), int(0.3 * RATE))):
        p = i * step
        j, t = int(p), p - int(p)
        slow.append(x[j] * (1 - t) + x[j + 1] * t)
    y = lowpass(lowpass(slow, 2200), 2200)
    fade_in, fade_out = int(0.001 * RATE), int(0.012 * RATE)
    for i in range(fade_in):
        y[i] *= i / fade_in
    for i in range(fade_out):
        y[-1 - i] *= i / fade_out
    peak = max(abs(v) for v in y)
    y = [v * 10 ** (-6 / 20) / peak for v in y]
    # The filter delays the click: start 0.5 ms before it reaches −40 dBFS, as the format requires.
    onset = next(i for i, v in enumerate(y) if abs(v) > 0.01)
    return y[max(0, onset - int(0.0005 * RATE)):]


def loudness(x):
    """Level of the click in dB: RMS of its loudest 30 ms window."""
    n = int(0.03 * RATE)
    best = max(sum(v * v for v in x[i:i + n]) for i in range(0, max(1, len(x) - n), 64))
    return 10 * math.log10(best / n)


def main(terminal):
    sounds = Path(terminal) / 'src/assets/sounds/keys'
    licences = Path(terminal) / 'docs/licenses'
    banks = {'terminal': (1, 'Terminal', 'thock', None), 'mint': (2, 'Mint', 'clicky', None), 'velvet': (3, 'Velvet', 'thock', velvet)}
    level = {}
    for cid, (slot, name, pack, make) in banks.items():
        out = HERE / cid
        if out.exists():
            shutil.rmtree(out)
        (out / 'LICENSES').mkdir(parents=True)
        samples, keys = {}, []
        for src in sorted((sounds / pack).glob('*.wav')):
            x = read(src)
            if make:
                x = make(x)
            write(out / src.name, x)
            if src.stem.startswith('key-'):
                keys.append(loudness(x))
            clicky = pack == 'clicky'
            samples[src.name] = {
                'sha256': hashlib.sha256((out / src.name).read_bytes()).hexdigest(),
                'source': f'{CLICKY_SOURCE if clicky else THOCK_SOURCE}, {ORIGIN[pack][src.stem]}; via Terminal Journal keys/{pack}/{src.name}',
                'license': 'CC-BY-3.0' if clicky else 'CC0-1.0',
                'attribution': CLICKY_CREDIT if clicky else None,
                'changes': (VELVET_CHANGES if make else '') + TERMINAL_CHANGES,
            }
        level[cid] = sum(keys) / len(keys)
        notice = 'CC-BY-3.0-eklee-key-presses.txt' if pack == 'clicky' else 'unicaegames-keyboard-soundpack-readme.txt'
        shutil.copy(licences / notice, out / 'LICENSES' / notice)
        manifest = {
            'format': 1, 'id': cid, 'name': name, 'slot': slot, 'gain_db': 0,
            'jitter': {'rate': 0.03, 'gain': 0.15},
            'groups': {g: {'press': [f for f in samples if f.startswith(g)]} for g in GROUPS},
            'samples': samples,
            'notices': [f'LICENSES/{notice}'],
        }
        (out / 'cartridge.json').write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + '\n')
    # Only cut: the quietest cartridge sets the level for the others.
    quiet = min(level.values())
    for cid in banks:
        path = HERE / cid / 'cartridge.json'
        manifest = json.loads(path.read_text())
        manifest['gain_db'] = round(quiet - level[cid], 1)
        path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + '\n')
        print(f'{cid}: key loudness {level[cid]:.1f} dB, gain_db {manifest["gain_db"]}')


if __name__ == '__main__':
    main(sys.argv[1])
