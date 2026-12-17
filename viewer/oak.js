// Rift and flat sawn white oak. Bake once in a worker, alongside model decoding, then use mipmaps.
import * as T from 'three'
export const W=2048,H=1536
// Serialised into the worker, so it must not reference anything outside itself.
export function bake(w,h){
 const pixels=new Uint8ClampedArray(w*h*4)
 let seed=731
 const rand=()=>((seed=Math.imul(1664525,seed)+1013904223>>>0)/4294967296)-.5
 const tab=Float32Array.from({length:65536},rand)
 function n(x,y){
  let i=Math.floor(x),j=Math.floor(y),u=x-i,v=y-j
  u*=u*(3-2*u);v*=v*(3-2*v)
  let k=(i+257*j)&65535
  return (tab[k]*(1-u)+tab[k+1&65535]*u)*(1-v)+(tab[k+257&65535]*(1-u)+tab[k+258&65535]*u)*v
 }
 let p=0
 for(let j=0;j<h;j++)for(let i=0;i<w;i++){
  const x=i/4,y=j/4,board=Math.floor(y/96),u=y%96,b=board*213
  const f=x+b,t=u+12*n(f*.008,b+u*.012)+2*n(f*.024,u*.055)+.42*n(f*.073,u*.15)
  const a=t-48+18*n(f*.005,b),r=Math.hypot(a,13+board*3+8*Math.sin(f*.017)+.024*(x-256))
  const ph=r*.49+1.7*n(r*.12,b)+.12*n(f*.08,r*.4)
  const ring=Math.pow(.5+.5*Math.cos(6.283*ph),6)
  const pores=Math.max(0,n(f*.52,t*3.6)-.18)
  const tone=17*n(f*.012,t*.053)+11*n(f*.011,t*.36)+12*n(f*.072,t*2.1)+7*n(f*.35,t*5)+9*rand()
    -ring*(5+9*n(f*.12,t))-(35+65*ring)*pores+6*Math.cos(ph*1.57)+[3,-5,2,-2][board]-(u===0?21:0)
  pixels[p++]=198+tone;pixels[p++]=157+tone;pixels[p++]=113+tone*.92;pixels[p++]=255
 }
 return pixels
}
// Starts baking at once and resolves to the tabletop material. Bakes on the main thread if workers are unavailable.
export function oak(){
 let pixels
 try{
  const url=URL.createObjectURL(new Blob([`onmessage=e=>{const p=(${bake})(${W},${H});postMessage(p,[p.buffer])}`],{type:'text/javascript'}))
  const worker=new Worker(url)
  pixels=new Promise((ok,fail)=>{worker.onmessage=e=>ok(e.data);worker.onerror=fail;worker.postMessage(0)})
   .finally(()=>{worker.terminate();URL.revokeObjectURL(url)})
   .catch(()=>bake(W,H))
 }catch{pixels=Promise.resolve(bake(W,H))}
 return pixels.then(data=>{
  const c=document.createElement('canvas');c.width=W;c.height=H
  c.getContext('2d').putImageData(new ImageData(data,W,H),0,0)
  const map=new T.CanvasTexture(c);map.colorSpace=T.SRGBColorSpace;map.wrapS=map.wrapT=T.MirroredRepeatWrapping
  map.anisotropy=8;map.center.set(.5,.5);map.repeat.set(24/.512,24/.384);map.rotation=-.27
  return new T.MeshBasicMaterial({map})
 })
}
