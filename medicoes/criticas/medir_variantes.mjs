// Mede variantes em blocos de ordem sorteada e guarda o tempo de cada passo.
// Uso: node medir_variantes.mjs PASTA_DAS_VARIANTES saida.jsonl visual zumbis passos bloco0 bloco1 variantes...
// Precisa do Playwright. CHROME pode indicar o navegador.
import {createRequire} from 'module';import http from 'http';import fs from 'fs';
const {chromium}=createRequire(import.meta.url)('playwright');
const [,,pasta,sai,visual,z,med,b0,b1,...vs]=process.argv,W=new URL('../../web/',import.meta.url).pathname,V=pasta.replace(/\/*$/,'/');
const pag=`<!DOCTYPE html><canvas id=c width=960 height=540></canvas><script type=module>
const q=new URLSearchParams(location.search),v=q.get('v'),N=+q.get('m');
const w=v.endsWith('.js')?await import('/v/'+v):(await WebAssembly.instantiate(await(await fetch('/v/'+v)).arrayBuffer())).instance.exports;
const som=q.get('visual')==='sombrio';if(som){const a=new Uint8Array(await(await fetch('/w/arte.bin')).arrayBuffer()),d=w.reservar_arte(a.length);new Uint8Array(w.memory.buffer,d,a.length).set(a);if(w.usar_arte()!==1)throw 1}
const e=new Uint8Array(await(await fetch('/w/entradas.bin')).arrayBuffer()),A=[],D=[],ctx=c.getContext('2d',{alpha:false});
w.iniciar(42,1,+q.get('z'));let p=0;while(p<300+N){const f=performance.now()+50;while(p<300+N&&performance.now()<f){const a=performance.now();w.atualizar(e[p]);const b=performance.now();if(som)w.animar();w.desenhar();const d=performance.now();if(p>=300){A.push(b-a);D.push(d-b)}p++}
ctx.putImageData(new ImageData(new Uint8ClampedArray(w.memory.buffer,w.ponteiro_buffer(),960*540*4),960,540),0,0);await new Promise(requestAnimationFrame)}
window.R={a:A,d:D,hash:(w.hash_estado()>>>0).toString(16),iso:crossOriginIsolated}</script>`;
const srv=http.createServer((q,r)=>{const p=q.url.split('?')[0],h={'cross-origin-opener-policy':'same-origin','cross-origin-embedder-policy':'require-corp','content-type':p==='/'?'text/html':p.endsWith('.js')?'text/javascript':'application/wasm'};let b;try{b=p==='/'?pag:fs.readFileSync(p.replace(/^\/v\//,V).replace(/^\/w\//,W))}catch{r.writeHead(404);return r.end()}r.writeHead(200,h);r.end(b)}).listen(0);
const port=srv.address().port;
for(let bl=+b0;bl<+b1;bl++){const o=vs.map(v=>[Math.random(),v]).sort((a,b)=>a[0]-b[0]).map(x=>x[1]);
for(const v of o){const br=await chromium.launch({executablePath:process.env.CHROME}),p=await br.newPage();p.on('pageerror',e=>console.log(v,e.message));
await p.goto(`http://localhost:${port}/?v=${v}&visual=${visual}&z=${z}&m=${med}`);await p.waitForFunction('window.R',null,{timeout:180000});const R=await p.evaluate('R');await br.close();
fs.appendFileSync(sai,JSON.stringify({bl,v,visual,z:+z,hash:R.hash,iso:R.iso,a:R.a.map(x=>+x.toFixed(3)),d:R.d.map(x=>+x.toFixed(3))})+'\n')}}
srv.close();process.exit();
