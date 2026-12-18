// Desktop entry. The viewer reads window.cw; here it gets bundled file URLs instead of the
// base64 blobs the single-file prototype embeds, and the device-only frame (#3).
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import model from '../../viewer/CW-01.glb?url';
import atlas from '../../viewer/atlas.png?url';
import timeline from '../../motion/timeline.json';
import matrix from '../../motion/matrix.json';

declare global {
  interface Window { cw: { frame: 'device'; modelUrl: string; atlasUrl: string; events: unknown; states: string[]; initial: State; loaded: number[]; input: string; onState(s: State): void; onPreview(): void } }
}
// Mirrors State in src-tauri/src/lib.rs.
type State = { slot: number | null; power: boolean; mute: boolean; level: number };
type Device = { state: State; loaded: number[]; input: string; played: number };

const device = await invoke<Device>('device');
// Numbered so the app can drop updates that arrive out of order (each invoke is its own request).
let seq = 0;
window.cw = {
  frame: 'device', modelUrl: model, atlasUrl: atlas, events: timeline.display, states: matrix.states,
  initial: device.state, loaded: device.loaded, input: device.input,
  onState: (state) => void invoke('set_state', { state, seq: ++seq }),
  onPreview: () => void invoke('preview'),
};
await import('../../viewer/viewer.js');

// The viewer sets window.player once its model has loaded.
type Player = { activity(): void; panel(): void };
const player = () => (window as unknown as { player?: Player }).player;
await listen('activity', () => player()?.activity());
await listen<string>('input', (e) => { window.cw.input = e.payload; player()?.panel(); });
