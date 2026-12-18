const sharp=require('sharp'),fs=require('fs')
const device='<image x="706" y="73" width="494" height="494" href="data:image/png;base64,'+fs.readFileSync('desktop/src-tauri/icons/icon.png').toString('base64')+'"/>'
const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="640">
<rect width="1280" height="640" fill="#232629"/>
<g transform="translate(107 117) skewX(-24)">${['#ed5441','#ed8134','#eeba43','#58ad7c','#478ed0','#a080d6'].map((c,i)=>'<rect x="'+i*16+'" width="16" height="25" fill="'+c+'"/>').join('')}</g>
<g font-family="Helvetica Neue,Arial,sans-serif" fill="#fff4df">
<text x="221" y="142" font-weight="bold" font-size="34" letter-spacing="-1">Candid Wonder</text>
<text x="92" y="327" font-weight="bold" font-size="111" letter-spacing="-6">CW-KBD-01</text>
<text x="99" y="394" font-size="40" fill="#ddd6c9">Keyboard Sound System</text>
<g font-family="Menlo,monospace" font-size="22">${['Terminal','Mint','Velvet'].map((n,i)=>'<circle cx="'+(112+i*190)+'" cy="505" r="10" fill="'+['#ff9236','#6cd5ae','#bb98f6'][i]+'"/><text x="'+(136+i*190)+'" y="513">'+n+'</text>').join('')}</g></g>${device}</svg>`
sharp(Buffer.from(svg)).png().toFile('docs/identity/banner.png')
