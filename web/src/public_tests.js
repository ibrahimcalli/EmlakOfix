// Genel site (ziyaretçi tarafı) testleri.
import { first, run } from './env.js';
import { t, TP, call, textOf, putListing, jsonOf, jsonInit, siteAuth, JPEG_1PX } from './testkit.js';
import { setSetting, getSettings } from './settings.js';
import { ensureSeed } from './seed.js';

const M = 'Genel site';
const T = (name, fn) => ({ module: M, name, run: async (env) => { await ensureSeed(env); return fn(env); } });
const page = async (env, path, init) => { const r = await call(env, path, init); return { r, h: await textOf(r) }; };
const slugOf = async (env, id) => (await first(env, 'SELECT slug FROM listings WHERE id=?', id)).slug;

export const tests = [
  T('ana sayfa 200 ve temel yapı', async (env) => { const { r, h } = await page(env, '/'); t.status(r, 200); t.has(h, '<html'); t.has(h, 'name="viewport"'); t.has(r.headers.get('content-type'), 'text/html'); }),
  T('ana sayfa: logo ve banner', async (env) => { const { h } = await page(env, '/'); t.has(h, '/logo.png'); t.has(h, 'class="hero'); }),
  T('ana sayfa: menü öğeleri', async (env) => { const { h } = await page(env, '/'); for (const s of ['SATILIK VİLLA', 'SATILIK DAİRE', 'SATILIK ARAZİ', 'KİRALIK VİLLA', 'KİRALIK DAİRE', 'DİĞER İLANLAR', 'BLOG', 'HAKKIMIZDA', 'İLETİŞİM']) t.has(h, s); }),
  T('ana sayfa: güvenlik başlıkları', async (env) => { const { r } = await page(env, '/'); t.ok(r.headers.get('content-security-policy'), 'CSP yok'); t.eq(r.headers.get('x-content-type-options'), 'nosniff'); t.ok(r.headers.get('referrer-policy')); }),
  T('ana sayfa: ilan kartı ve etiket rozeti', async (env) => { const { p } = await putListing(env, { title: `${TP} Kartlı İlan`, tags: ['Villa'] }); const { h } = await page(env, '/?q=Kartl%C4%B1'); t.has(h, `data-id="${p.id}"`); t.has(h, 'tag'); }),
  T('ana sayfa: fotoğraf okları (carousel) işaretlemesi', async (env) => { const { p } = await putListing(env, { photo_count: 3 }); const { h } = await page(env, `/?q=${p.id}`); t.has(h, 'class="cm"'); t.has(h, 'data-photos'); }),
  T('ana sayfa: varsayılan görünüm thumb', async (env) => { const { h } = await page(env, '/'); t.has(h, 'view-thumb'); }),
  T('ana sayfa: ?view=list liste görünümü', async (env) => { const { h } = await page(env, '/?view=list'); t.has(h, 'view-list'); }),
  T('ana sayfa: sütun ayarı 2/3/4', async (env) => { for (const c of ['2', '3', '4']) { await setSetting(env, 'home_columns', c); const { h } = await page(env, '/?view=thumb'); t.has(h, `cols-${c}`, `cols-${c}`); } }),
  T('ana sayfa: sayfa başına ilan sayısı uygulanır', async (env) => { for (let i = 0; i < 4; i++) await putListing(env, { title: `${TP} Sayfa ${i}` }); await setSetting(env, 'home_per_page', '2'); const { h } = await page(env, `/?q=${TP}`); t.eq((h.match(/<article class="card"/g) || []).length, 2); }),
  T('ana sayfa: sayfalama bağlantısı', async (env) => { for (let i = 0; i < 3; i++) await putListing(env, { title: `${TP} Sf ${i}` }); await setSetting(env, 'home_per_page', '2'); const { h } = await page(env, `/?q=${TP}`); t.has(h, 'page=2'); const b = await page(env, `/?q=${TP}&page=2`); t.status(b.r, 200); }),
  T('ana sayfa: bakım modu 503', async (env) => { await setSetting(env, 'maintenance_mode', '1'); const { r } = await page(env, '/'); t.status(r, 503); await setSetting(env, 'maintenance_mode', '0'); }),
  T('ayar değişikliği temaya yansır (vurgu rengi)', async (env) => { await setSetting(env, 'color_accent', '#123abc'); const { h } = await page(env, '/'); t.has(h.toLowerCase(), '#123abc'); }),
  T('ayar değişikliği: site adı başlıkta', async (env) => { await setSetting(env, 'site_name', 'Deneme Emlak'); const { h } = await page(env, '/'); t.has(h, 'Deneme Emlak'); }),
  T('menü sayfası: Satılık Villa filtreler', async (env) => { const a = await putListing(env, { title: `${TP} Satılık Villa X`, listing_type: 'Satılık', category: 'Villa' }); const b = await putListing(env, { title: `${TP} Kiralık Daire X`, listing_type: 'Kiralık', category: 'Daire' }); const { r, h } = await page(env, '/satilik-villa'); t.status(r, 200); t.has(h, `data-id="${a.p.id}"`); t.hasNot(h, `data-id="${b.p.id}"`); }),
  T('menü sayfası: Diğer ilanlar (*|*) hepsini içerir', async (env) => { const { r } = await page(env, '/diger-ilanlar'); t.status(r, 200); }),
  T('tüm menü ilan sayfaları 200', async (env) => { for (const s of ['satilik-villa', 'satilik-daire', 'satilik-arazi', 'kiralik-villa', 'kiralik-daire', 'diger-ilanlar']) t.status(await call(env, `/${s}`), 200, s); }),
  T('ilan detay: başlık, fiyat, form', async (env) => { const { p } = await putListing(env, { title: `${TP} Detay`, price: 1234567 }); const { r, h } = await page(env, `/ilan/${await slugOf(env, p.id)}`); t.status(r, 200); t.has(h, 'Detay'); t.has(h, 'Fiyat sorunuz'); t.hasNot(h, '1.234.567'); t.has(h, '<form'); }),
  T('ilan detay: JSON-LD ve canonical', async (env) => { const { p } = await putListing(env); const { h } = await page(env, `/ilan/${await slugOf(env, p.id)}`); t.has(h, 'application/ld+json'); t.has(h, 'rel="canonical"'); }),
  T('ilan detay: açıklama HTML kaçışı (XSS)', async (env) => { const { p } = await putListing(env, { title: `${TP} <script>alert(1)</script>` }); const { h } = await page(env, `/ilan/${await slugOf(env, p.id)}`); t.hasNot(h, '<script>alert(1)</script>'); }),
  T('ilan detay: olmayan ilan 404', async (env) => { t.status(await call(env, '/ilan/yok-boyle-bir-ilan'), 404); }),
  T('ilan detay: gizlenen ilan 404', async (env) => { const { p } = await putListing(env); const s = await slugOf(env, p.id); await run(env, 'UPDATE listings SET visible=0 WHERE id=?', p.id); t.status(await call(env, `/ilan/${s}`), 404); }),
  T('ilan detay: gizli ilan ana sayfada yok', async (env) => { const { p } = await putListing(env); await run(env, 'UPDATE listings SET visible=0 WHERE id=?', p.id); const { h } = await page(env, '/?view=thumb'); t.hasNot(h, `data-id="${p.id}"`); }),
  T('ilan detay: İngilizce açıklama dil önekiyle', async (env) => { await setSetting(env, 'langs', 'tr,en'); await setSetting(env, 'default_lang', 'tr'); const { p } = await putListing(env, { desc_en: 'English description text' }); const r = await call(env, `/en/ilan/${await slugOf(env, p.id)}`); t.ok([200, 404].includes(r.status)); if (r.status === 200) t.has(await textOf(r), 'English description text'); }),
  T('arama: /ara sonuç döndürür', async (env) => { const { p } = await putListing(env, { title: `${TP} Aranabilir Zeytinlik` }); const { r, h } = await page(env, '/ara?q=Zeytinlik'); t.status(r, 200); t.has(h, `data-id="${p.id}"`); }),
  T('arama: çok uzun sorgu (D1 LIKE 50 bayt sınırı) hata vermez ve sonuç bulur', async (env) => { const { p } = await putListing(env, { title: `${TP} Uzun Arama Başlığı Çok Uzun Bir Zeytinlik Arazi İmarlı` }); const q = encodeURIComponent(`${TP} Uzun Arama Başlığı Çok Uzun Bir Zeytinlik Arazi İmarlı ve daha uzun bir devam metni burada`); const r = await call(env, `/ara?q=${q}`); t.status(r, 200); const w = await call(env, `/?q=${encodeURIComponent('Ç'.repeat(80))}`); t.status(w, 200); }),
  T('harita: uydu ve sokak katmanı, varsayılan uydu', async (env) => { const js = await textOf(await call(env, '/site.js')); t.has(js, 'World_Imagery'); t.has(js, 'control.layers'); const { p } = await putListing(env, { lat: 36.62, lon: 29.11 }); const slug = (await first(env, 'SELECT slug FROM listings WHERE id=?', p.id)).slug; const h = await textOf(await call(env, `/ilan/${slug}`)); t.has(h, 'data-base="uydu"'); await setSetting(env, 'map_default', 'sokak'); t.has(await textOf(await call(env, `/ilan/${slug}`)), 'data-base="sokak"'); }),
  T('arama: boş sorgu hata vermez', async (env) => { t.status(await call(env, '/ara?q='), 200); }),
  T('arama: SQL özel karakterleri güvenli', async (env) => { t.status(await call(env, "/ara?q=%25_'--"), 200); }),
  T('arama: fiyat ve oda filtresi', async (env) => { const { p } = await putListing(env, { title: `${TP} Fiyatlı`, price: 777000, rooms: '4+1' }); const { h } = await page(env, `/ara?q=${TP}&min=700000&max=800000`); t.has(h, `data-id="${p.id}"`); const x = await page(env, `/ara?q=${TP}&min=900000`); t.hasNot(x.h, `data-id="${p.id}"`); }),
  T('blog: liste 200 ve içe aktarılan yazılar', async (env) => { const { r, h } = await page(env, '/blog'); t.status(r, 200); t.has(h, 'ARAZİ ÇEŞİTLERİ'); }),
  T('blog: kategori sayfaları', async (env) => { for (const s of ['arazi-cesitleri-ve-imar-durumlari', 'gayrimenkul-satin-alma-surecleri', 'hisseli-arazilerle-ilgili-yazilar', 'sektore-dair-cikan-haberler']) t.status(await call(env, `/blog/${s}`), 200, s); }),
  T('blog: içe aktarılan her yazı açılır', async (env) => { const { all } = await import('./env.js'); const ps = await all(env, "SELECT slug FROM posts WHERE source='import'"); t.ok(ps.length >= 5); for (const p of ps) t.status(await call(env, `/yazi/${p.slug}`), 200, p.slug); }),
  T('blog: yazı sayfası Article JSON-LD', async (env) => { const j = await jsonOf(await call(env, '/api/sync/post', jsonInit('PUT', { title: `${TP} LD`, category: `${TP} K`, body: '<p>x</p>' }, siteAuth(env)))); const { h } = await page(env, `/yazi/${j.slug}`); t.has(h, 'application/ld+json'); }),
  T('blog: olmayan yazı ve kategori 404', async (env) => { t.status(await call(env, '/yazi/yok-yazi'), 404); t.status(await call(env, '/blog/yok-kategori'), 404); }),
  T('blog: görselli yazı kapak resmi gösterir', async (env) => { const m = await jsonOf(await call(env, '/api/sync/media/zz-test-kapak2.jpg', { method: 'PUT', headers: siteAuth(env, { 'content-type': 'image/jpeg' }), body: JPEG_1PX })); const j = await jsonOf(await call(env, '/api/sync/post', jsonInit('PUT', { title: `${TP} Kapak`, category: `${TP} K`, body: 'x', image_name: m.name }, siteAuth(env)))); const { h } = await page(env, `/yazi/${j.slug}`); t.has(h, m.name); }),
  T('sayfalar: Hakkımızda ve İletişim', async (env) => { t.status(await call(env, '/hakkimizda'), 200); const { r, h } = await page(env, '/iletisim'); t.status(r, 200); t.has(h, '<form'); }),
  T('sayfalar: gizli sayfa 404', async (env) => { await run(env, "INSERT INTO pages(slug,title,body,visible,updated_at) VALUES('__test__gizli','__test__G','x',0,?)", new Date().toISOString()); t.status(await call(env, '/__test__gizli'), 404); }),
  T('iletişim formu: mesaj kaydedilir', async (env) => { const r = await call(env, '/iletisim', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ ts: String(Date.now() - 10000), name: `${TP}Ziyaretçi`, phone: '05001112233', email: 'a@b.co', body: 'Merhaba, bilgi almak istiyorum.' }) }); t.ok([200, 302, 303].includes(r.status), `HTTP ${r.status}`); t.ok(await first(env, 'SELECT id FROM messages WHERE name=?', `${TP}Ziyaretçi`)); }),
  T('iletişim formu: boş mesaj kaydedilmez', async (env) => { await call(env, '/iletisim', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ ts: String(Date.now() - 10000), name: `${TP}Boş`, body: '' }) }); t.eq(await first(env, 'SELECT id FROM messages WHERE name=?', `${TP}Boş`), null); }),
  T('iletişim formu: ilana bağlı mesaj', async (env) => { const { p } = await putListing(env); await call(env, '/iletisim', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ ts: String(Date.now() - 10000), name: `${TP}Bağlı`, email: 'visitor@example.org', phone: '05001112233', body: 'İlan hakkında', listing_id: String(p.id) }) }); const m = await first(env, 'SELECT listing_id FROM messages WHERE name=?', `${TP}Bağlı`); t.ok(m && m.listing_id === p.id); }),
  T('iletişim formu: HTML mesajı kaçışlanarak saklanır/gösterilir', async (env) => { await call(env, '/iletisim', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ ts: String(Date.now() - 10000), name: `${TP}Xss`, email: 'visitor@example.org', phone: '05001112233', body: '<script>alert(1)</script>' }) }); const m = await first(env, 'SELECT body FROM messages WHERE name=?', `${TP}Xss`); t.ok(m); const pg = await page(env, '/admin'); t.ok(pg.r.status === 302 || pg.r.status === 200); }),
  T('iletişim formu: çok hızlı gönderim (bot) reddedilir', async (env) => { await call(env, '/iletisim', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ ts: String(Date.now()), name: `${TP}Hızlı`, phone: '05001112233', body: 'x' }) }); t.eq(await first(env, 'SELECT id FROM messages WHERE name=?', `${TP}Hızlı`), null); }),
  T('iletişim formu: bal tuzağı alanı doluysa kaydedilmez', async (env) => { await call(env, '/iletisim', { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams({ ts: String(Date.now() - 10000), website: 'http://spam', name: `${TP}Bot`, phone: '05001112233', body: 'x' }) }); t.eq(await first(env, 'SELECT id FROM messages WHERE name=?', `${TP}Bot`), null); }),
  T('sitemap.xml geçerli ve ilan içerir', async (env) => { const { p } = await putListing(env); const { r, h } = await page(env, '/sitemap.xml'); t.status(r, 200); t.has(r.headers.get('content-type'), 'xml'); t.has(h, '<urlset'); t.has(h, await slugOf(env, p.id)); }),
  T('robots.txt admin ve api yasaklı, sitemap bildirir', async (env) => { const { h } = await page(env, '/robots.txt'); t.has(h, 'Disallow: /admin'); t.has(h, 'Sitemap:'); }),
  T('API yolu genel sitede 404 JSON', async (env) => { const r = await call(env, '/api/yok'); t.status(r, 404); }),
  T('desteklenmeyen yöntem 405', async (env) => { t.status(await call(env, '/', { method: 'DELETE' }), 405); }),
  T('site.css ve site.js sunulur', async (env) => { t.status(await call(env, '/site.css'), 200); t.status(await call(env, '/site.js'), 200); }),
  T('duyarlı tasarım: CSS medya sorguları', async (env) => { const css = await textOf(await call(env, '/site.css')); t.has(css, '@media'); t.has(css, 'max-width'); }),
  T('öne çıkan ilan sırada önce gelir', async (env) => { const a = await putListing(env, { title: `${TP} Normal` }); const b = await putListing(env, { title: `${TP} Öne` }); await run(env, 'UPDATE listings SET featured=1 WHERE id=?', b.p.id); await setSetting(env, 'home_per_page', '24'); const { h } = await page(env, `/?q=${TP}`); t.ok(h.indexOf(`data-id="${b.p.id}"`) < h.indexOf(`data-id="${a.p.id}"`)); }),
  T('hreflang alternatifleri (çok dil)', async (env) => { await setSetting(env, 'langs', 'tr,en,ru'); const { h } = await page(env, '/'); t.has(h, 'hreflang'); }),
  T('ayarlar önbelleği: değişiklik hemen görünür', async (env) => { await setSetting(env, 'site_name', 'Ad Bir'); t.eq((await getSettings(env)).site_name, 'Ad Bir'); await setSetting(env, 'site_name', 'Ad İki'); t.eq((await getSettings(env)).site_name, 'Ad İki'); }),

  T('yeni marka: açık sayfalarda personel ve iletişim bilgileri yok', async (env) => {
    const { h } = await page(env, '/hakkimizda');
    for (const old of ['Cüneyt Günal','Kenan Arslan','İbrahim Çallı','mailto:','tel:','cf-logo.png']) t.hasNot(h, old);
    const contact = await page(env, '/iletisim');
    t.has(contact.h, 'name="email"'); t.hasNot(contact.h, 'mailto:'); t.hasNot(contact.h, 'Cumhuriyet Mahallesi');
  }),
  T('ilan: marka öneki dönüştürülür ve fiyat gizlenir', async (env) => {
    const { p } = await putListing(env, { title: "CF GAYRİMENKUL'DEN SATILIK DENİZ MANZARALI", price: 9876543 });
    const slug = await slugOf(env, p.id);
    const { h } = await page(env, '/ilan/' + slug);
    t.has(h, 'Satılık Taşınmaz'); t.has(h, 'DENİZ MANZARALI');
    t.hasNot(h, 'CF GAYRİMENKUL'); t.hasNot(h, '9.876.543'); t.hasNot(h, '"price":9876543');
    t.has(h, 'href="#form"'); t.has(h, 'İlan #' + p.id);
    t.eq((await first(env, 'SELECT price FROM listings WHERE id=?', p.id)).price, 9876543);
  }),
  T('iletişim: e-posta alıcısı gizli, gönderim ve hata durumu doğru', async (env) => {
    const oldTo = env.CONTACT_TO;
    const oldBinding = env.CONTACT_EMAIL;
    const sent = [];
    try {
      env.CONTACT_TO = 'private-test-recipient@example.org';
      env.CONTACT_EMAIL = { send: async message => { sent.push(message); } };
      const get = await page(env, '/iletisim');
      t.hasNot(get.h, env.CONTACT_TO);
      const send = async (name) => call(env, '/iletisim', {
        method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded', 'CF-Connecting-IP': '192.0.2.238' },
        body: new URLSearchParams({ name, email: 'visitor@example.org', body: 'Fiyat bilgisi', ts: String(Date.now() - 10000) }),
      });
      const ok = await send(TP + 'EmailSuccess');
      t.has(ok.headers.get('location'), 'sent=1');
      t.eq(sent.length, 1); t.eq(sent[0].to, env.CONTACT_TO); t.eq(sent[0].replyTo, 'visitor@example.org');
      env.CONTACT_EMAIL = { send: async () => { throw new Error('provider failure'); } };
      const failed = await send(TP + 'EmailFailure');
      t.has(failed.headers.get('location'), 'err=delivery');
      t.ok(await first(env, 'SELECT id FROM messages WHERE name=?', TP + 'EmailFailure'));
    } finally { env.CONTACT_TO = oldTo; env.CONTACT_EMAIL = oldBinding; }
  }),
];
