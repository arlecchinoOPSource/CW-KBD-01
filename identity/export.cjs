// Run from repo root with sharp 0.35.4 available.
const sharp=require('sharp'),fs=require('fs'),dir='desktop/src-tauri/icons/'
const {execFileSync}=require('node:child_process')
const inkscape=process.env.INKSCAPE || (process.platform==='darwin'?'/Applications/Inkscape.app/Contents/MacOS/inkscape':'inkscape')
const cache=new Map()
async function raster(name,n){
  if(!cache.has(name))cache.set(name,execFileSync(inkscape,['identity/'+name+'.svg','--export-type=png','--export-filename=-','--export-width='+({device:1024,small:128,tray:36}[name])],{maxBuffer:4194304}))
  return sharp(cache.get(name)).resize(n,n).ensureAlpha().png().toBuffer()
}
async function build(){
const sizes=[16,20,24,32,40,48,64,128,256,512,1024],png={}
for(const n of sizes)png[n]=await raster(n<=32?'small':'device',n)
for(const [name,n] of Object.entries({'icon':1024,'32x32':32,'128x128':128,'128x128@2x':256}))fs.writeFileSync(dir+name+'.png',png[n])
fs.writeFileSync(dir+'tray.png',await raster('tray',36))
const win=sizes.filter(n=>n<=256),head=Buffer.alloc(6+win.length*16)
head.writeUInt16LE(1,2);head.writeUInt16LE(win.length,4)
let offset=head.length
win.forEach((n,i)=>{let j=6+i*16;head[j]=head[j+1]=n%256;head.writeUInt16LE(1,j+4);head.writeUInt16LE(32,j+6);head.writeUInt32LE(png[n].length,j+8);head.writeUInt32LE(offset,j+12);offset+=png[n].length})
fs.writeFileSync(dir+'icon.ico',Buffer.concat([head,...win.map(n=>png[n])]))
const block=(type,data)=>{const h=Buffer.alloc(8);h.write(type);h.writeUInt32BE(data.length+8,4);return Buffer.concat([h,data])}
const mac={icp4:16,icp5:32,icp6:64,ic07:128,ic08:256,ic09:512,ic10:1024,ic11:32,ic12:64,ic13:256,ic14:512}
fs.writeFileSync(dir+'icon.icns',block('icns',Buffer.concat(Object.entries(mac).map(([k,n])=>block(k,png[n])))))
await sharp(png[16]).resize(160,160,{kernel:'nearest'}).toFile('docs/identity/16px.png')
}
build()
