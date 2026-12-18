import {oak} from './oak.js'
import * as T from 'three'
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js'
import {OrbitControls} from 'three/addons/controls/OrbitControls.js'
async function init(){
const table=oak()
const $=q=>document.querySelector(q),box=$('section'),out=$('output'),buttons=[...document.querySelectorAll('[data-i]')],demo=$('#demo'),power=$('#power')
// Desktop: device-only framing and HTML equivalents of the on-device controls ([data-hit], #volume).
const device=window.cw.frame=='device',keys=[...document.querySelectorAll('[data-hit]')],volume=$('#volume')
const renderer=new T.WebGLRenderer({antialias:true,alpha:true}),canvas=renderer.domElement
box.prepend(canvas);renderer.setPixelRatio(Math.min(devicePixelRatio,1.75));renderer.shadowMap.enabled=true;renderer.shadowMap.autoUpdate=false;renderer.shadowMap.type=T.PCFShadowMap
const world=new T.Scene(),cam=new T.OrthographicCamera(-1,1,1,-1,.01,3),ctrl=new OrbitControls(cam,canvas)
ctrl.enablePan=false;ctrl.enableRotate=ctrl.enableZoom=!device;ctrl.minZoom=.6;ctrl.maxZoom=3.8;ctrl.maxPolarAngle=Math.PI*.483;ctrl.minPolarAngle=.015
function home(){
 if(device){ctrl.target.copy(fit);cam.position.set(fit.x,.56,fit.z+.1)}else{cam.position.set(.006,.56,.152);ctrl.target.set(.035,0,0)}
 cam.zoom=1;ctrl.update();resize()
}
function resize(){
 const w=box.clientWidth,h=box.clientHeight,ratio=w/h,L=device?Math.max(span.z,span.x/ratio)*1.12:Math.max(.218,.247/ratio)
 cam.left=-L*ratio/2;cam.right=-cam.left;cam.top=L*.5;cam.bottom=-cam.top;cam.updateProjectionMatrix()
 renderer.setSize(w,h,false);draw()
}
// Shadows change only when a part moves, so the shadow pass runs only then (draw(true)); orbit, zoom and display frames skip it.
// Nothing draws while the page is hidden; the last request runs when it shows again.
let held=null
function draw(moved){
 if(moved)renderer.shadowMap.needsUpdate=true
 if(document.hidden){held=held||moved||false;return}
 renderer.render(world,cam)
}
document.addEventListener('visibilitychange',()=>{if(!document.hidden&&held!==null){const m=held;held=null;draw(m)}})
const mark=n=>performance.mark('cw:'+n)
// The desktop app passes bundled file URLs. The single-file page embeds gzip as base64: decode natively, stream into gunzip.
const data=window.cw
const plain=data.modelUrl?await (await fetch(data.modelUrl)).arrayBuffer()
 :await new Response((await fetch('data:application/gzip;base64,'+data.model)).body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();mark('unzipped')
const gltf=await new GLTFLoader().parseAsync(plain,''),root=gltf.scene;mark('parsed')
world.add(root)
const names=['Terminal','Mint','Velvet'],get=n=>root.getObjectByName(n),carts=names.map(get),tracks={}
for(let a of gltf.animations)tracks[a.name]=a.tracks.map(t=>{const [name,prop]=t.name.split('.');return {name,prop,fn:t.createInterpolant()}})
// The player body sets the device-only frame; spare cartridges lie outside it.
const body=new T.Box3().setFromObject(get('Chassis')),fit=body.getCenter(new T.Vector3()).setY(0),span=body.getSize(new T.Vector3())
function apply(a,t,target){for(const {name,prop,fn} of tracks[a]) (target||get(name))[prop].fromArray(fn.evaluate(t))}
const atlas=await new T.TextureLoader().loadAsync(data.atlasUrl||'data:image/png;base64,'+data.atlas)
atlas.flipY=false;atlas.colorSpace=T.SRGBColorSpace;atlas.repeat.set(.2,.125);atlas.anisotropy=4
let lamp,screen
root.traverse(o=>{if(!o.isMesh)return;o.castShadow=o.material.name!='Shell';o.receiveShadow=true
 if(o.material.name=='Display'){screen=o.material=new T.MeshBasicMaterial({map:atlas});o.castShadow=false}
 if(o.material.name=='Indicator')lamp=o.material
 if(o.material.name=='Shell'){o.material.depthWrite=false;o.material.opacity=.6}
})
world.add(new T.HemisphereLight(0xfff8ef,0xc3ccde,1.65))
const sun=new T.DirectionalLight(0xfff7ee,2.05);sun.position.set(-.18,.45,-.21);sun.castShadow=true
Object.assign(sun.shadow.camera,{left:-.22,right:.22,top:.22,bottom:-.22,near:.05,far:1});sun.shadow.mapSize.set(1536,1536);sun.shadow.bias=-.00012;sun.shadow.normalBias=.00008;sun.shadow.radius=5;world.add(sun)
const rim=new T.DirectionalLight(0xe1efff,.88);rim.position.set(.6,.3,.45);world.add(rim)
const desk=new T.Mesh(new T.PlaneGeometry(24,24),await table)
desk.rotation.x=-Math.PI/2;desk.position.y=-.01826;world.add(desk);mark('oak')
const floor=new T.Mesh(new T.PlaneGeometry(4,4),new T.ShadowMaterial({opacity:.17}));floor.rotation.x=-Math.PI/2;floor.position.y=-.01823;floor.receiveShadow=true;world.add(floor)
let active=0,on=true,mute=false,vol=10,task=null,token=0,slots=[0,1,-1]
function display(tag,light=true){
 const j=data.states.indexOf(tag);atlas.offset.set((j%5)/5,Math.floor(j/5)/8)
 lamp.color.setHex(light?0xb6f958:0x424729);lamp.emissive.setHex(light?0x416820:0)
 screen.color.setScalar(tag=='empty'?.38:1.26)
}
// Desktop keeps busy controls focusable (aria-disabled) so keyboard focus survives an animation; input is ignored while busy.
const lock=(b,v)=>device?b.setAttribute('aria-disabled',v):b.disabled=v
function panel(){
 power?.setAttribute('aria-pressed',on);if(power)power.disabled=!!task
 buttons.forEach((b,i)=>{b.setAttribute('aria-pressed',active==i);lock(b,!!task||!on)})
 keys.forEach(b=>{const n=b.dataset.hit;lock(b,!!task||!on&&n!='Power');if(n=='Power'||n=='Mute')b.setAttribute('aria-pressed',n=='Power'?on:mute)})
 if(volume){lock(volume,!!task||!on);volume.value=Math.round(vol);volume.setAttribute('aria-valuetext',Math.round(vol*100/16)+'%')}
 out.textContent=task=='demo'?'Motion demo':!on?'Standby':data.input=='Denied'?'Allow Input Monitoring':names[active]+'  /  '+(!loaded(active)?'Empty':mute?'Muted':'Vol '+Math.round(vol*100/16)+'%')
 if(demo){demo.textContent=task=='demo'?'■  Stop demo':'▶  Play demo';demo.disabled=!!task&&task!='demo'}
}
// The app's audio follows this one state; the dock reads empty while a cartridge is out (cw.onState).
const loaded=i=>!data.loaded||data.loaded.includes(i+1)
const report=()=>data.onState?.({slot:task=='exchange'||!loaded(active)?null:active+1,power:on,mute,level:Math.round(vol)})
// Playback activity (#10): the display steps through the cartridge's frames while sound plays, at
// most 10 times a second (the app's feed rate), and settles 400 ms after the last one. Display
// frames only: no shadow pass. Skipped while hidden, busy, off, muted, empty or reduced-motion.
let beat=0,quiet=0
const still=matchMedia('(prefers-reduced-motion: reduce)')
function activity(){
 if(document.hidden||task||!on||mute||!loaded(active)||still.matches)return
 display('cart'+(active+1)+(1+beat++%3));draw()
 clearTimeout(quiet);quiet=setTimeout(()=>{if(!task&&on&&!mute&&loaded(active)){display('cart'+(active+1)+'0');draw()}},400)
}
function idle(){task=null;display(!on?'off':!loaded(active)?'empty':mute?'mute':'cart'+(active+1)+'0',on&&!mute&&loaded(active));panel();draw(true);report()}
function reset(){++token;apply('Demo',101/60);slots=[0,1,-1];on=true;mute=false;vol=10;active=0;idle()}
// Restores saved preferences (cw.initial, #11): seats the saved cartridge without animating, then sets power, mute and dial.
function restore(s){
 if(s.slot>1){swap(s.slot-1);finish?.()}
 on=s.power;mute=s.mute;level(s.level);idle()
}
// finish() jumps a running animation to its end. Frames stop while the window is hidden, so a swap
// interrupted by hiding would otherwise leave the dock empty, and the keyboard silent, until it shows again.
let finish=null
function run(type,dur,update,done=idle){
 if(task||!ctrl.enabled)return
 task=type;panel();let start=performance.now(),id=++token
 finish=()=>{if(id!=token)return;++token;finish=null;update(dur);draw(true);done()}
 function frame(now){if(id!=token)return;let t=Math.min(dur,Math.max(0,(now-start)/1000));update(t);draw(true);if(t<dur)requestAnimationFrame(frame);else{finish=null;done()}}
 frame(start)
}
document.addEventListener('visibilitychange',()=>{if(document.hidden&&task!='demo')finish?.()})
if(demo)demo.onclick=()=>{if(task=='demo')return reset();reset();home()
 run('demo',15,t=>{apply('Demo',t);let f=Math.min(900,Math.floor(t*60)+1),tag=data.events.findLast(e=>e[0]<=f)[1];display(tag,f>=28&&f<864&&!['mute','empty','eject'].includes(tag))},()=>{on=false;idle()})}
function toggle(){let up=!on;run('power',up?1.4:.16,t=>{apply(up?'On':'Off',t);display(up&&t>.15?(t>1?'wordmark':'boot'+Math.min(6,1+Math.floor((t-.15)*7))):'off',up&&t>.15)},()=>{on=up;idle()})}
if(power)power.onclick=toggle
function swap(i,trigger='Eject'){
 if(task||!on)return
 if(i===active)return hit('Preview')
 let side=slots[i],base=side==1?306:578
 run('exchange',100/60,t=>{
  const f=t*60-7
  if(trigger!='Eject')apply(trigger+' press',t)
  for(let {name,prop,fn} of tracks.Demo){
   const obj=name=='Eject'?get(name):name=='Terminal'?carts[active]:name==(side==1?'Mint':'Velvet')?carts[i]:null
   if(obj)obj[prop].fromArray(fn.evaluate((base+f-1)/60))
  }
  if(f>=5)display(f<22?'eject':'empty',false)
 },()=>{slots[active]=side;slots[i]=0;active=i;mute=false;idle()})
 if(task=='exchange')report()
}
function hit(n){
 if(task||!ctrl.enabled)return
 if(n=='Power')return toggle()
 if(!on)return
 if(names.includes(n))return swap(names.indexOf(n))
 if(['Previous','Next','Eject'].includes(n))return swap((active+(n=='Previous'?2:1))%3,n)
 if(n!='Preview'&&n!='Mute')return
 if(n=='Mute')mute=!mute;else data.onPreview?.()
 run('press',n=='Mute'?.29:.5,t=>{apply(n+' press',t);display(mute?'mute':'cart'+(active+1)+Math.floor(t*14)%4,!mute)})
}
buttons.forEach((b,i)=>b.onclick=()=>swap(i))
keys.forEach(b=>b.onclick=()=>hit(b.dataset.hit))
const ray=new T.Raycaster()
function pick(e){
 let r=canvas.getBoundingClientRect();ray.setFromCamera(new T.Vector2(2*(e.clientX-r.left)/r.width-1,1-2*(e.clientY-r.top)/r.height),cam)
 let o=ray.intersectObject(root,true)[0]?.object
 while(o&&o.parent!=root)o=o.parent
 return o?.name
}
let down=null
canvas.addEventListener('pointerdown',e=>{
 let n=pick(e);down={n,x:e.clientX,y:e.clientY,v:vol,id:e.pointerId}
 if(n=='Volume'&&on&&!task){ctrl.enabled=false;canvas.setPointerCapture(e.pointerId)}
},true)
canvas.addEventListener('pointermove',e=>{
 if(!down||ctrl.enabled||down.id!==e.pointerId)return
 level(down.v+(e.clientX-down.x+down.y-e.clientY)/8)
})
function level(v){
 vol=Math.min(16,Math.max(0,v))
 get('Volume').rotation.y=T.MathUtils.degToRad(130*(1-vol/8))
 display('gain'+Math.round(vol),!mute);panel();draw(true);report()
}
if(volume){volume.oninput=()=>{if(!task&&on)level(+volume.value)};volume.onchange=()=>{if(!task)idle()}}
function release(e){
 if(!down||down.id!==e.pointerId)return
 if(!ctrl.enabled){ctrl.enabled=true;idle()}
 else if(e.type=='pointerup'&&Math.hypot(e.clientX-down.x,e.clientY-down.y)<5)hit(down.n)
 down=null
}
canvas.addEventListener('pointerup',release);canvas.addEventListener('pointercancel',release)
if($('#home'))$('#home').onclick=home;for(let id of ['plus','minus'])if($('#'+id))$('#'+id).onclick=()=>{cam.zoom=T.MathUtils.clamp(cam.zoom*(id=='plus'?1.2:1/1.2),.6,3.8);cam.updateProjectionMatrix();draw()}
ctrl.addEventListener('change',draw);new ResizeObserver(resize).observe(box);home();reset();if(data.initial)restore(data.initial);$('#error').remove();mark('ready')
window.player={hit,swap,reset,world,draw,activity,panel,finish:()=>finish?.(),stats:()=>({active,on,mute,vol,task,calls:renderer.info.render.calls,triangles:renderer.info.render.triangles,positions:carts.map(c=>c.position.toArray())})}
}
init().catch(e=>{document.querySelector('#error').textContent=e.message;console.error(e)})
