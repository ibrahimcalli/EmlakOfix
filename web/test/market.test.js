import test from 'node:test';
import assert from 'node:assert/strict';
import {makeEnv} from './shim.js';
import {adminSession} from '../src/admin_kit.js';
import {call} from '../src/testkit.js';
import {ensureSeed} from '../src/seed.js';

test('Piyasa yayını oturum, onay ve yeni aktarım',async()=>{
 const env=makeEnv();
 await ensureSeed(env);
 const a=await adminSession(env);
 const path='/admin/ayarlar/piyasa';
 const file=new Blob([JSON.stringify({version:1,markets:[{area:'Foça',category:'Villa',mean:1234,median:1234,count:2}],favorites:[{area:'Foça',category:'Villa',price:123400,sqm:100,title:'Özel <b>ilan</b>',phone:'secret-info'}]})]);
 const upload=()=>a.post(path,{action:'import',snapshot:file});
 assert.equal((await call(env,path)).status,302);
 assert.equal((await upload()).status,303);
 assert.equal((await call(env,'/piyasa')).status,302);
 const preview=await (await a.get(path)).text();
 assert.match(preview,/Özel &lt;b&gt;/);
 const stamp=preview.match(/name="stamp" value="([^"]+)"/)[1];
 const publish={action:'public',stamp,confirm:'yes'};
 assert.equal((await a.post(path,publish,{csrfToken:'wrong'})).status,403);
 assert.equal((await a.post(path,{action:'public',stamp})).status,400);
 assert.equal((await a.post(path,publish)).status,303);
 const page=await call(env,'/piyasa');
 assert.equal(page.status,200);
 assert.equal(page.headers.get('cache-control'),'no-store');
 const body=await page.text();
 assert.match(body,/1\.234/);
 assert.doesNotMatch(body,/secret-info/);
 assert.equal((await a.post(path,{action:'private'})).status,303);
 assert.equal((await call(env,'/piyasa')).status,302);
 await a.post(path,publish);
 await upload();
 assert.equal((await call(env,'/piyasa')).status,302);
 assert.equal((await a.post(path,publish)).status,400);
});

test('Özel raporlar, aktarım ve CRM gizliliği',async()=>{
 const env=makeEnv();
 await ensureSeed(env);
 const a=await adminSession(env);
 const {run}=await import('../src/env.js');
 const {sha256Hex}=await import('../src/crypto.js');
 const secret='a'.repeat(64);
 await run(env,'CREATE TABLE market_writer(id INTEGER PRIMARY KEY,digest TEXT)');
 await run(env,'INSERT INTO market_writer VALUES(1,?)',await sha256Hex(secret));
 const body=JSON.stringify({version:1,markets:[{area:'Göcek',category:'Villa',mean:100,median:110,count:3}],favorites:[{id:17,title:'Bahçeli ev',area:'Göcek',category:'Villa',price:12000,sqm:100,description:'Özel açıklama',contact:'Özel kişi',phones:'555123'}]});
 const send=k=>call(env,'/api/market-sync',{method:'POST',body,headers:{authorization:'Bearer '+k,'content-length':String(new TextEncoder().encode(body).length)}});
 assert.equal((await send('b'.repeat(64))).status,403);
 assert.equal((await send(secret)).status,204);
 for(const url of ['/piyasa','/favoriler','/favoriler/17']){
   assert.equal((await call(env,url)).headers.get('location'),'/admin'+url);
   assert.equal((await call(env,'/admin'+url)).status,302);
 }
 assert.match(await (await a.get('/admin/piyasa')).text(),/Göcek/);
 assert.match(await (await a.get('/admin/favoriler')).text(),/favoriler\/17/);
 const detail=await (await a.get('/admin/favoriler/17')).text();
 for(const value of ['Özel açıklama','Özel kişi','555123']) assert.ok(detail.includes(value));
 assert.equal((await a.get('/admin/favoriler/18')).status,404);
 await run(env,'UPDATE market_snapshot SET published=1');
 await send(secret);
 for(const url of ['/piyasa','/favoriler','/favoriler/17']){
   const r=await call(env,url);
   assert.equal(r.status,200);
   assert.doesNotMatch(await r.text(),/Özel|555123/);
 }
});
