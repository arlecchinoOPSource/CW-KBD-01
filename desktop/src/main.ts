// Desktop entry. The viewer reads window.cw; here it gets bundled file URLs instead of the
// base64 blobs the single-file prototype embeds, and the device-only frame (#3).
import { invoke } from '@tauri-apps/api/core';
import model from '../../viewer/CW-01.glb?url';
import atlas from '../../viewer/atlas.png?url';
import timeline from '../../motion/timeline.json';
import matrix from '../../motion/matrix.json';

declare global {
  interface Window { cw: { frame: 'device'; modelUrl: string; atlasUrl: string; events: unknown; states: string[]; loaded: number[]; onState(s: State): void; onPreview(): void } }
}
// Mirrors State in src-tauri/src/lib.rs.
type State = { slot: number | null; power: boolean; mute: boolean; level: number };
type Device = { state: State; loaded: number[]; input: string; played: number };

const device = await invoke<Device>('device');
window.cw = {
  frame: 'device', modelUrl: model, atlasUrl: atlas, events: timeline.display, states: matrix.states,
  loaded: device.loaded,
  onState: (state) => void invoke('set_state', { state }),
  onPreview: () => void invoke('preview'),
};
await import('../../viewer/viewer.js');
