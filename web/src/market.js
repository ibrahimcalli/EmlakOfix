import {renderMarket} from './market_view.js';
import {safeEqual,sha256Hex} from './crypto.js';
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
    const item={...location(x),title,price,sqm};
    if(Number.isSafeInteger(x.id)&&x.id>0) item.id=x.id;
    for(const key of ['description','contact','phones','rooms','age','last']){
      if(typeof x[key]==='string') item[key]=x[key].slice(0,key==='description'?20000:500);
    }
    return item;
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
export async function publicMarket(env,route){
  const exists=await first(env,"SELECT name FROM sqlite_master WHERE type='table' AND name='market_snapshot'");
  const row=exists && await first(env,'SELECT stamp,payload FROM market_snapshot WHERE id=1 AND published=1');
  if(!row) return secured(redirect('/admin/'+route,302));
  return renderMarket(row,route,false);
}

// This token only replaces the private snapshot. It cannot read CRM or publish.
export async function syncMarket(request,env){
  if(request.method!=='POST') return new Response(null,{status:405});
  const token=request.headers.get('authorization')||'';
  if(!/^Bearer [a-f0-9]{64}$/.test(token)) return new Response(null,{status:401});
  const key=await first(env,'SELECT digest FROM market_writer WHERE id=1');
  if(!key || !await safeEqual(key.digest,await sha256Hex(token.slice(7)))) return new Response(null,{status:403});
  const len=Number(request.headers.get('content-length'));
  if(!(len>0&&len<=1000000)) return new Response(null,{status:413});
  let payload;
  try { payload=clean(await request.json()); } catch { return new Response(null,{status:400}); }
  await run(env,table);
  await run(env,'INSERT INTO market_snapshot(id,stamp,payload,published) VALUES(1,?,?,0) ON CONFLICT(id) DO UPDATE SET stamp=excluded.stamp,payload=excluded.payload,published=0 WHERE payload<>excluded.payload',new Date().toISOString(),payload);
  return new Response(null,{status:204});
}
export async function handle(ctx,parts){
  const route=parts.join('/');
  if(/^(piyasa|favoriler(?:\/\d+)?)$/.test(route)){
    await run(ctx.env,table);
    return renderMarket(await first(ctx.env,'SELECT stamp,payload FROM market_snapshot WHERE id=1'),route,true);
  }
  if(route!=='ayarlar/piyasa') return;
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
  <div class="card"><p><a href="/admin/piyasa">Mahalle fiyatları</a> · <a href="/admin/favoriler">Favoriler</a></p><p>Masaüstü değişiklikleri otomatik aktarılır. Açıklama ve CRM her zaman yönetim kullanıcılarına özeldir. Elle aktarım için dosya seçin. Her yükleme önceki listeyi değiştirir ve herkese açık paylaşımı kapatır.</p>
  <form method="post" enctype="multipart/form-data">${token}<input type="hidden" name="action" value="import"><input type="file" name="snapshot" accept=".json" required><button class="btn primary">Yükle</button></form></div>
  ${row?html`<div class="card"><form method="post">${token}<input type="hidden" name="stamp" value="${row.stamp}">
    ${row.published?html`<a href="/piyasa">Herkese açık sayfa</a> <button name="action" value="private" class="btn">Yalnızca yönetim kullanıcılarına göster</button>`:
      html`<p>Yalnızca oturum açan yönetim kullanıcıları görebilir.</p><label><input type="checkbox" name="confirm" value="yes" required> Başlıkları kontrol ettim. Ortak siteyi kullanan tüm alan adlarında fiyat ve favorilerin görünmesini onaylıyorum.</label> <button class="btn" name="action" value="public">Herkese aç</button>`}
  </form></div>${report(row)}`:''}`});
}
