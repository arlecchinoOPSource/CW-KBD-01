// Desktop entry. The viewer reads window.cw; here it gets bundled file URLs instead of the
// base64 blobs the single-file prototype embeds, and the device-only frame (#3).
import model from '../../viewer/CW-01.glb?url';
import atlas from '../../viewer/atlas.png?url';
import timeline from '../../motion/timeline.json';
import matrix from '../../motion/matrix.json';

declare global {
  interface Window { cw: { frame: 'device'; modelUrl: string; atlasUrl: string; events: unknown; states: string[] } }
}

window.cw = { frame: 'device', modelUrl: model, atlasUrl: atlas, events: timeline.display, states: matrix.states };
await import('../../viewer/viewer.js');
