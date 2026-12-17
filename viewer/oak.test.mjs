// The worker bake must match the approved oak texture exactly. Run: node oak.test.mjs
import {createHash} from 'node:crypto'
import {bake,W,H} from './oak.js'
const hash=createHash('sha256').update(bake(W,H)).digest('hex')
if(hash!=='e932ebea30c075366101f8424061d83db2c85872b04f616e0878bbe0e244c2ab')throw new Error('oak texture changed: '+hash)
console.log('oak texture unchanged')
