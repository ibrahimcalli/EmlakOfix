import {html,htmlResponse} from './util.js';
import {secured} from './admin_ui.js';
const fmt=x=>x.toLocaleString('tr-TR',{maximumFractionDigits:2});
function prices(rows){
  const kinds=[...new Set(rows.map(x=>x.category))].sort((a,b)=>a.localeCompare(b,'tr'));
  return html`<p>${new Set(rows.map(x=>x.area)).size} bölge ve mahalle · ${fmt(rows.reduce((n,x)=>n+x.count,0))} aktif ilan</p>
  <div class="filter"><input id="area" type="search" placeholder="Mahalle ara" aria-label="Mahalle ara"><select id="kind" aria-label="Taşınmaz türü"><option value="">Tüm türler</option>${kinds.map(k=>html`<option>${k}</option>`)}</select><output></output></div>
  <section><table><thead><tr><th>Bölge / Mahalle</th><th>Tür</th><th>İlan</th><th>Ortalama TL/m²</th><th>Medyan TL/m²</th></tr></thead>
  <tbody>${rows.sort((a,b)=>a.area.localeCompare(b.area,'tr')).map(x=>html`<tr><td>${x.area}</td><td>${x.category}</td><td>${x.count}</td><td><strong>${fmt(x.mean)}</strong></td><td>${fmt(x.median)}</td></tr>`)}</tbody></table></section>
  <p>Ortalama, masaüstündeki gibi uç fiyatlar sınırlandırılarak hesaplanır. Bunlar ilan fiyatlarıdır.</p>`;
}
function card(x,id,detail){
  return html`<article><h2>${detail?x.title:html`<a href="/favoriler/${id}">${x.title}</a>`}</h2>
  <p>${x.area} · ${x.category} · ${fmt(x.sqm)} m²</p><strong>${fmt(x.price)} TL · ${fmt(x.price/x.sqm)} TL/m²</strong></article>`;
}
export function renderMarket(row,route,admin){
  const {markets,favorites}=row?JSON.parse(row.payload):{markets:[],favorites:[]};
  let title,body,status=200;
  if(route==='piyasa'){
    title='Mahalle fiyatları';
    body=markets.length?prices(markets):'Henüz fiyat verisi aktarılmadı.';
  }else if(route==='favoriler'){
    title='Favoriler';
    body=favorites.length?favorites.map((x,i)=>card(x,x.id??i+1,false)):'Henüz favori ilan yok. Masaüstünde ilanı açıp Favorilere ekle seçeneğini kullanın.';
  }else{
    const id=Number(route.split('/')[1]);
    const x=favorites.find((x,i)=>(x.id??i+1)===id);
    title='İlan detayı';
    if(!x){status=404;body='İlan favorilerde bulunamadı.';}
    else body=html`${card(x,id,true)}${admin?html`
      <article><h2>Açıklama</h2><div class="text">${x.description||'Açıklama kaydedilmemiş.'}</div>
      <p>${x.rooms||''} ${x.age?' · Bina yaşı '+x.age:''}</p><p>Son gözlem · ${x.last||'—'}</p></article>
      <article><h2>CRM</h2><p>${x.contact||'Kişi kaydı yok.'}</p><p>${x.phones||'Telefon kaydı yok.'}</p></article>`:
      html`<p><a href="/admin/favoriler/${id}">Açıklama ve CRM için yönetici girişi</a></p>`}`;
  }
  return secured(htmlResponse(html`<!doctype html><html lang="tr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
  <title>${title} · CF Gayrimenkul</title><script defer src="/assets/market.js"></script>
  <style>*{box-sizing:border-box}body{margin:0;background:#f1f5f5;color:#132f39;font:16px/1.55 system-ui}nav,.filter{display:flex;align-items:center;gap:18px;flex-wrap:wrap}nav{background:#102f39;padding:20px 5%}nav a{color:white}a,strong{color:#00675e}main{max-width:1100px;margin:auto;padding:24px}section,article{background:white;border-radius:14px;overflow:auto;margin:18px 0;overflow-wrap:anywhere}article{padding:20px}input,select{max-width:100%;border:1px solid #aabfc1;border-radius:8px;padding:12px;font:inherit}table{border-collapse:collapse;width:100%;white-space:nowrap}th,td{text-align:right;padding:13px;border-bottom:1px solid #dae5e5}th{background:#dcebe9}tr>:nth-child(-n+2){text-align:left}h2{margin:0;font-size:20px}.text{white-space:pre-wrap}small{color:#52696f}</style></head>
  <body><nav><a href="/">CF Gayrimenkul</a><a href="/piyasa">Piyasa</a><a href="/favoriler">Favoriler</a>${admin?html`<a href="/admin/ayarlar/piyasa">Ayarlar</a>`:''}</nav>
  <main><h1>${title}</h1>${row?html`<small>Son aktarım · ${new Date(row.stamp).toLocaleString('tr-TR',{timeZone:'Europe/Istanbul'})}</small>`:''}${body}</main></body></html>`,status));
}
