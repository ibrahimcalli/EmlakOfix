import {first,run} from './env.js';
import {html,htmlResponse,redirect} from './util.js';
import {shell,secured} from './admin_ui.js';

const path='/admin/ayarlar/piyasa';
const table='CREATE TABLE IF NOT EXISTS market_snapshot(id INTEGER PRIMARY KEY, stamp TEXT NOT NULL, payload TEXT NOT NULL, published INTEGER NOT NULL DEFAULT 0)';
const validText=x=>typeof x==='string' && x.trim() && x.length<=500;
const positive=x=>Number.isFinite(x) && x>0;
function clean(data){
  if(data.version!==1 || !Array.isArray(data.markets) || !Array.isArray(data.favorites)) throw Error();
  function location({area,category}){
    if(!validText(area)||!validText(category)) throw Error();
    return {area,category};
  }
  const markets=data.markets.map(x=>{
    const {count,mean,median}=x;
    if(!Number.isSafeInteger(count)||count<1||!positive(mean)||!positive(median)) throw Error();
    return {...location(x),count,mean,median};
  });
  const favorites=data.favorites.map(x=>{
    const {title,price,sqm}=x;
    if(!validText(title)||!positive(price)||!positive(sqm)||!positive(price/sqm)) throw Error();
    return {...location(x),title,price,sqm};
  });
  return JSON.stringify({markets,favorites});
}
const fmt=x=>x.toLocaleString('tr-TR',{maximumFractionDigits:2});
function report(row){
  const {markets,favorites}=JSON.parse(row.payload);
  return html`<p>Son aktarım · ${new Date(row.stamp).toLocaleString('tr-TR',{timeZone:'Europe/Istanbul'})}</p>
  <h2>Mahalle fiyatları</h2><div style="overflow:auto"><table>
  <thead><tr><th>Mahalle</th><th>Tür</th><th>İlan</th><th>Törpülenmiş ortalama TL/m²</th><th>Medyan TL/m²</th></tr></thead>
  <tbody>${markets.map(x=>html`<tr><td>${x.area}</td><td>${x.category}</td><td>${x.count}</td><td>${fmt(x.mean)}</td><td>${fmt(x.median)}</td></tr>`)}</tbody></table></div>
  <h2>Favoriler (${favorites.length})</h2>
  ${favorites.map(x=>html`<article class="card"><h3>${x.title}</h3><p>${x.area} · ${x.category} · ${fmt(x.sqm)} m²</p><strong>${fmt(x.price)} TL · ${fmt(x.price/x.sqm)} TL/m²</strong></article>`)}`;
}
export async function publicMarket(env){
  const exists=await first(env,"SELECT name FROM sqlite_master WHERE type='table' AND name='market_snapshot'");
  const row=exists && await first(env,'SELECT stamp,payload FROM market_snapshot WHERE id=1 AND published=1');
  if(!row) return secured(redirect(path,302));
  return secured(htmlResponse(html`<!doctype html><html lang="tr"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
  <title>Mahalle fiyatları ve favoriler</title><link rel="stylesheet" href="/site.css">
  <style>main{max-width:1100px;margin:auto;padding:24px}th,td{text-align:left;padding:12px;border-bottom:1px solid #aaa6}article{padding:16px;margin:12px 0;border:1px solid #aaa6;border-radius:12px;overflow-wrap:anywhere}</style>
  <main><a href="/">← Ana sayfa</a><h1>Mahalle fiyatları ve favoriler</h1>${report(row)}</main></html>`));
}
export async function handle(ctx,parts){
  if(parts.join('/')!=='ayarlar/piyasa') return;
  const {env,csrf}=ctx;
  await run(env,table);
  const error=(msg)=>shell(ctx,{title:'Piyasa',body:html`<p>${msg}</p><a href="${path}">Geri dön</a>`},400);
  if(ctx.method==='POST'){
    const action=ctx.s('action');
    if(action==='import'){
      const file=ctx.file('snapshot');
      let payload;
      try {
        if(!file || file.size>1000000) throw Error();
        payload=clean(JSON.parse(await file.text()));
      } catch {return error('Geçerli bir piyasa.json seçin. Üst sınır 1 MB.');}
      await run(env,'INSERT OR REPLACE INTO market_snapshot(id,stamp,payload,published) VALUES(1,?,?,0)',new Date().toISOString(),payload);
    } else if(action==='private'){
      await run(env,'UPDATE market_snapshot SET published=0 WHERE id=1');
    } else if(action==='public' && ctx.s('confirm')==='yes'){
      const res=await run(env,'UPDATE market_snapshot SET published=1 WHERE id=1 AND stamp=?',ctx.s('stamp'));
      if(!res.meta.changes) return error('Veriler değişti. Yeni listeyi kontrol edin.');
    } else return error('Paylaşım için onay gerekli.');
    return secured(redirect(path,303));
  }
  const row=await first(env,'SELECT * FROM market_snapshot WHERE id=1');
  const token=html`<input type="hidden" name="_csrf" value="${csrf}">`;
  return shell(ctx,{title:'Piyasa ve favoriler',active:path,body:html`
  <div class="card"><p>Rust Gayrimenkul Web → Favoriler bölümünden indirdiğiniz dosyayı seçin. Her yükleme önceki listeyi değiştirir ve herkese açık paylaşımı kapatır.</p>
  <form method="post" enctype="multipart/form-data">${token}<input type="hidden" name="action" value="import"><input type="file" name="snapshot" accept=".json" required><button class="btn primary">Yükle</button></form></div>
  ${row?html`<div class="card"><form method="post">${token}<input type="hidden" name="stamp" value="${row.stamp}">
    ${row.published?html`<a href="/piyasa">Herkese açık sayfa</a> <button name="action" value="private" class="btn">Yalnızca yönetim kullanıcılarına göster</button>`:
      html`<p>Yalnızca oturum açan yönetim kullanıcıları görebilir.</p><label><input type="checkbox" name="confirm" value="yes" required> Başlıkları kontrol ettim. Ortak siteyi kullanan tüm alan adlarında fiyat ve favorilerin görünmesini onaylıyorum.</label> <button class="btn" name="action" value="public">Herkese aç</button>`}
  </form></div>${report(row)}`:''}`});
}
