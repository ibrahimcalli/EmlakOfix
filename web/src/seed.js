// İlk çalıştırmada varsayılan menü, sayfa, etiket, kategori, banner ve yazıları ekler (tek seferlik, yarışa dayanıklı).
import { run, first, scalar, batch, all } from './env.js';
import { slugify, nowIso } from './util.js';
import { sanitizeHtml } from './sanitize.js';
import POSTS from '../seed/posts.js';

export const SEED_MENU = [
  { label: 'ANA SAYFA', en: 'HOME', ru: 'ГЛАВНАЯ', kind: 'home', target: '', slug: '' },
  { label: 'SATILIK VİLLA', en: 'VILLAS FOR SALE', ru: 'ВИЛЛЫ НА ПРОДАЖУ', kind: 'listings', target: 'Satılık|Villa,Müstakil Ev', slug: 'satilik-villa' },
  { label: 'SATILIK DAİRE', en: 'APARTMENTS FOR SALE', ru: 'КВАРТИРЫ НА ПРОДАЖУ', kind: 'listings', target: 'Satılık|Daire,Dubleks / Tripleks,Rezidans', slug: 'satilik-daire' },
  { label: 'SATILIK ARAZİ', en: 'LAND FOR SALE', ru: 'ЗЕМЕЛЬНЫЕ УЧАСТКИ', kind: 'listings', target: 'Satılık|Arsa,Tarla,Zeytinlik / Bağ-Bahçe,Arazi', slug: 'satilik-arazi' },
  { label: 'KİRALIK VİLLA', en: 'VILLAS FOR RENT', ru: 'ВИЛЛЫ В АРЕНДУ', kind: 'listings', target: 'Kiralık|Villa,Müstakil Ev', slug: 'kiralik-villa' },
  { label: 'KİRALIK DAİRE', en: 'APARTMENTS FOR RENT', ru: 'КВАРТИРЫ В АРЕНДУ', kind: 'listings', target: 'Kiralık|Daire,Dubleks / Tripleks,Rezidans', slug: 'kiralik-daire' },
  { label: 'DİĞER İLANLAR', en: 'OTHER LISTINGS', ru: 'ДРУГИЕ ОБЪЯВЛЕНИЯ', kind: 'listings', target: '*|*', slug: 'diger-ilanlar' },
  { label: 'BLOG', en: 'BLOG', ru: 'БЛОГ', kind: 'blog', target: '', slug: 'blog' },
  { label: 'HAKKIMIZDA', en: 'ABOUT US', ru: 'О НАС', kind: 'page', target: 'hakkimizda', slug: 'hakkimizda' },
  { label: 'İLETİŞİM', en: 'CONTACT', ru: 'КОНТАКТЫ', kind: 'page', target: 'iletisim', slug: 'iletisim' },
];
export const SEED_TAGS = [
  ['Müstakil', 'Detached', 'Отдельный дом', '#2f6f4f'],
  ['Villa', 'Villa', 'Вилла', '#1b2a41'],
  ['Fırsat', 'Bargain', 'Выгодное предложение', '#c0392b'],
  ['Yeni', 'New', 'Новое', '#2980b9'],
  ['Deniz Manzaralı', 'Sea View', 'Вид на море', '#0e86a8'],
  ['Eşyalı', 'Furnished', 'С мебелью', '#8e6b3e'],
  ['Havuzlu', 'With Pool', 'С бассейном', '#17a2b8'],
  ['Yatırımlık', 'Investment', 'Для инвестиций', '#d4af37'],
  ['Takas', 'Swap', 'Обмен', '#7d3c98'],
  ['Krediye Uygun', 'Mortgage Eligible', 'Подходит для ипотеки', '#27ae60'],
];
export const SEED_CATEGORIES = [
  { name: 'ARAZİ ÇEŞİTLERİ VE İMAR DURUMLARI', en: 'LAND TYPES AND ZONING STATUS', ru: 'ВИДЫ ЗЕМЛИ И СТАТУС ЗОНИРОВАНИЯ', kind: 'blog' },
  { name: 'GAYRİMENKUL SATIN ALMA SÜREÇLERİ', en: 'REAL ESTATE PURCHASE PROCESSES', ru: 'ПРОЦЕСС ПОКУПКИ НЕДВИЖИМОСТИ', kind: 'blog' },
  { name: 'HİSSELİ ARAZİLERLE İLGİLİ YAZILAR', en: 'ARTICLES ON SHARED-TITLE LAND', ru: 'СТАТЬИ О ЗЕМЛЕ В ДОЛЕВОЙ СОБСТВЕННОСТИ', kind: 'blog' },
  { name: 'SEKTÖRE DAİR ÇIKAN HABERLER', en: 'INDUSTRY NEWS', ru: 'НОВОСТИ ОТРАСЛИ', kind: 'news' },
];
const PAGES = [
  {
    slug: 'hakkimizda', title: 'Hakkımızda', title_en: 'About Us', title_ru: 'О нас',
    body: '<p>Sahibinden Fethiye, Fethiye ve çevresinde satılık ve kiralık villa, daire ve arazi ilanlarıyla hizmet veren bir gayrimenkul danışmanlık platformudur.</p><h2>Neler yapıyoruz?</h2><ul><li>Satılık ve kiralık portföy danışmanlığı</li><li>Arazi ve imar durumu bilgilendirmesi</li><li>Tapu ve satın alma sürecinde yönlendirme</li></ul><p>Her müşterimize dürüst, şeffaf ve güvenilir bir hizmet sunmayı amaçlıyoruz. Bize telefonla, WhatsApp ile veya iletişim formundan ulaşabilirsiniz.</p>',
    body_en: '<p>Sahibinden Fethiye is a real estate consultancy platform offering villas, apartments and land for sale and rent in Fethiye and its surroundings.</p><h2>What we do</h2><ul><li>Sales and rental portfolio consultancy</li><li>Land and zoning information</li><li>Guidance through the title deed and purchase process</li></ul><p>We aim to provide every client with honest, transparent and reliable service. You can reach us by phone, WhatsApp or the contact form.</p>',
    body_ru: '<p>Sahibinden Fethiye — консультационная платформа по недвижимости: виллы, квартиры и земельные участки на продажу и в аренду в Фетхие и окрестностях.</p><h2>Чем мы занимаемся</h2><ul><li>Консультации по объектам для продажи и аренды</li><li>Информация о земле и зонировании</li><li>Сопровождение оформления права собственности и покупки</li></ul><p>Мы стремимся предоставлять каждому клиенту честный, прозрачный и надёжный сервис. Свяжитесь с нами по телефону, WhatsApp или через форму.</p>',
  },
  {
    slug: 'iletisim', title: 'İletişim', title_en: 'Contact', title_ru: 'Контакты',
    body: '<p>Sorularınız, ilan talepleriniz ve randevu için bize ulaşın. Aşağıdaki formu doldurabilir veya telefon ve WhatsApp ile arayabilirsiniz.</p><p>Adres: Fethiye / Muğla</p>',
    body_en: '<p>Contact us with your questions, listing requests and appointments. Fill in the form below or call us by phone or WhatsApp.</p><p>Address: Fethiye / Muğla, Turkey</p>',
    body_ru: '<p>Свяжитесь с нами по вопросам, заявкам на объекты и для записи на встречу. Заполните форму ниже или позвоните нам по телефону или в WhatsApp.</p><p>Адрес: Фетхие / Мугла, Турция</p>',
  },
];

const seeded = new WeakSet(); // env başına: bu izolede kontrol bir kez yapılsın

const BANNERS_V2 = [
  ['/assets/banner/fethiye-evler.jpg', "Fethiye'de hayalinizdeki ev", 'Satılık ve kiralık villa, daire ve arazi ilanları', '/satilik-villa', 'İlanları İncele'],
  ['/assets/banner/arazi-gunbatimi.jpg', 'Arazi ve yatırım fırsatları', 'Fethiye ve çevresinde satılık arazi ilanları', '/satilik-arazi', 'Arazileri Gör'],
  ['/assets/banner/sehir-aksami.jpg', 'Güvenilir emlak danışmanlığı', 'Alım, satım ve kiralamada yanınızdayız', '/iletisim', 'Bize Ulaşın'],
];
// Tek seferlik: ana sayfa banner gorselleri (gorselsiz mevcut banner'a gorsel, eksikler eklenir). Yonetici silerse geri gelmez.
async function ensureV2(env) {
  if (await first(env, "SELECT value FROM settings WHERE key='banners_v2'")) return;
  const claim = await run(env, "INSERT OR IGNORE INTO settings(key,value) VALUES('banners_v2',?)", nowIso());
  if (claim && claim.meta && claim.meta.changes !== 1) return;
  const st = [];
  const n = Number(await scalar(env, 'SELECT COUNT(*) FROM banners')) || 0;
  const bare = await first(env, "SELECT id FROM banners WHERE image='' ORDER BY id LIMIT 1");
  if (bare) st.push(["UPDATE banners SET image=? WHERE id=?", BANNERS_V2[0][0], bare.id]);
  if (n <= 1) BANNERS_V2.slice(bare ? 1 : 0).forEach((b, i) => st.push(['INSERT INTO banners(title,subtitle,image,link,button,sort_key,visible) VALUES(?,?,?,?,?,?,1)', b[1], b[2], b[0], b[3], b[4], 2 + i]));
  if (st.length) await batch(env, st);
}

// Tek seferlik: listings.on_home sutunu + menu hedeflerini programdaki kategori adlarina (Arsa, Tarla...) uyumlu hale getirir.
const MENU_V3 = {
  'satilik-arazi': ['Satılık|Arazi', 'Satılık|Arsa,Tarla,Zeytinlik / Bağ-Bahçe,Arazi'],
  'satilik-villa': ['Satılık|Villa', 'Satılık|Villa,Müstakil Ev'],
  'satilik-daire': ['Satılık|Daire', 'Satılık|Daire,Dubleks / Tripleks,Rezidans'],
  'kiralik-villa': ['Kiralık|Villa', 'Kiralık|Villa,Müstakil Ev'],
  'kiralik-daire': ['Kiralık|Daire', 'Kiralık|Daire,Dubleks / Tripleks,Rezidans'],
};
async function ensureV3(env) {
  if (await first(env, "SELECT value FROM settings WHERE key='menu_v3'")) return;
  const cols = await all(env, 'PRAGMA table_info(listings)');
  if (!cols.some((c) => c.name === 'on_home')) await run(env, 'ALTER TABLE listings ADD COLUMN on_home INTEGER NOT NULL DEFAULT 1');
  const st = Object.entries(MENU_V3).map(([slug, [from, to]]) => ['UPDATE menu_items SET target=? WHERE slug=? AND target=?', to, slug, from]);
  st.push(["INSERT OR IGNORE INTO settings(key,value) VALUES('menu_v3',?)", nowIso()]);
  await batch(env, st);
}

// Marka ve içerik güncellemesi: mevcut sitelerde yalnızca bir kez uygulanır;
// yönetim panelinden yapılan sonraki düzenlemeler bu geçiş tarafından ezilmez.
const BRAND_MIGRATION = 'cf_brand_refresh_20261201';
const BRAND_FOOTER_MIGRATION = 'cf_brand_footer_20261201';
const ABOUT_BODY = `<p><img src="/assets/cf-logo.png" alt="CF Gayrimenkul logosu" width="360"></p>
<p><strong>Geleceğe Değer Katar</strong></p>
<p>CF Gayrimenkul olarak gayrimenkul danışmanlığını karşılıklı saygı, güven ve şeffaflık üzerine kuruyoruz. İhtiyaçlarınızı dikkatle dinliyor, tavsiyeye dayalı bir çalışma modeliyle size uygun seçenekleri açık ve anlaşılır biçimde sunuyoruz.</p>
<h2>Misyonumuz</h2>
<p>Alıcı, satıcı ve yatırımcıların kararlarını güvenilir bilgiyle verebilmesine destek olmak; kanunlara ve mesleki kurallara bağlı kalarak doğru taşınmazı, doğru koşullarla buluşturmaktır. Her işlemde şeffaflığı, dürüst iletişimi ve karşılıklı saygıyı gözetir; en iyi ürünü en doğru fiyatla buluşturmak için çalışırız.</p>
<h2>Vizyonumuz</h2>
<p>Muğla’da güvenilirliği ve bölge bilgisiyle öne çıkan, müşterileriyle uzun süreli ilişki kuran bir gayrimenkul danışmanlık ekibi olmak. Tavsiyeye dayalı yaklaşımımızı, güncel piyasa bilgisi ve nitelikli portföy çalışmasıyla sürekli geliştirmeyi hedefliyoruz.</p>
<h2>Hizmet bölgemiz ve uzmanlık alanlarımız</h2>
<p>Muğla genelinde; özellikle Fethiye ve Seydikemer ilçelerinde, Göcek dâhil çevre yerleşimlerde ve köylerde taşınmaz ticareti alanında çalışıyoruz. Talebinize ve yatırım hedefinize göre kişiye özel portföy araştırması yapabiliriz.</p>
<p>Ekibimiz; konut ve arazi portföylerinin yanı sıra ticari taşınmazlar, turizm tesisi alanları, kamp alanları, limanlar ve işletmelerin gayrimenkul ticareti konularında birikim sahibidir. Her taşınmazı konumu, kullanım amacı, hukuki ve ticari koşullarıyla birlikte değerlendirerek süreci açık biçimde yürütürüz.</p>
<h2>Ekibimiz</h2>
<ul>
<li><strong>Cüneyt Günal — Şirket sahibi:</strong> <a href="tel:05335199330">0533 519 93 30</a> · <a href="mailto:cfgayrimenkul@gmail.com">cfgayrimenkul@gmail.com</a></li>
<li><strong>İbrahim Çallı — Ofis müdürü:</strong> <a href="tel:05324021434">0532 402 14 34</a> · <a href="mailto:cfgayrimenkul@hotmail.com">cfgayrimenkul@hotmail.com</a></li>
<li><strong>Kenan Arslan — Broker:</strong> <a href="tel:05394472300">0539 447 23 00</a> · <a href="mailto:kenanarslan651@gmail.com">kenanarslan651@gmail.com</a></li>
</ul>
<p>Portföy ve danışmanlık talepleriniz için <a href="/iletisim">iletişim sayfamızdan</a> bize ulaşabilirsiniz.</p>`;
const SAFE_PAYMENT_BODY = `<p>Taşınmaz satışlarında alıcı ve satıcının ödeme sürecini daha güvenli yürütmek amacıyla Güvenli Ödeme Sistemi 1 Aralık 2026 tarihinde uygulamaya alındı. Ticaret Bakanlığının başlangıç duyurusuna göre sistem ilk aşamada isteğe bağlı kullanılacak; güncel uygulama ayrıntılarının işlem öncesinde resmî kaynaklardan kontrol edilmesi gerekiyor.</p>
<h2>Sistem nasıl çalışıyor?</h2>
<ol>
<li>Satıcı, Web Tapu üzerinden satış başvurusunu başlatır; satış bedeli ve güvenli sistem üzerinden ödenecek tutarı, alıcı ve satıcı bilgilerini ve aktarılacak IBAN bilgilerini girer. Havuz hesabı işleticisi banka da başvuru sırasında seçilir.</li>
<li>Başvuru tamamlanınca TKGM bir referans numarası oluşturup alıcı ve satıcıya SMS ile iletir.</li>
<li>Alıcı, katılımcı bankasının mobil/internet bankacılığındaki taşınmaz güvenli ödeme ekranına referans numarasını girer; ekranda çıkan taşınmaz ve işlem bilgilerini kontrol ederek tutarı havuz hesabına gönderir.</li>
<li>Para, tapu devri tamamlanıncaya kadar havuz hesabında bloke edilir. Tutarın bloke edildiği görülmeden tapu satış işlemi tamamlanmaz.</li>
<li>Tapuda devir tamamlandıktan sonra banka tutarı satıcıya veya satıcılara aktarır. Devir gerçekleşmeden işlem iptal edilirse, sistemdeki tutar alıcıya iade edilir.</li>
</ol>
<h2>Başvuru öncesi bilinmesi gerekenler</h2>
<p>Başvuru Web Tapu üzerinden satıcı tarafından başlatılır; alıcı ödemeyi bankasının ilgili ekranından referans numarasıyla yapar. Referans numarası ve ödeme adımı dışında telefonla veya mesajla gönderilen bağlantılara itibar etmeyin; banka uygulamasında görünen taşınmaz ve alıcı bilgilerini dikkatle doğrulayın. İlk duyuruda havuz hesabı işleticisi olarak Ziraat Bankası, VakıfBank ve Halkbank belirtilmiştir. Katılımcı banka listesi ve işlem koşulları zaman içinde güncellenebileceğinden satış gününde resmî rehberi kontrol edin.</p>
<p>Bu yazı genel bilgilendirme amaçlıdır; somut işlemde Web Tapu, ilgili banka ve resmî kurumların güncel yönlendirmeleri esas alınmalıdır.</p>
<p><strong>Resmî kaynaklar:</strong> <a href="https://ticaret.gov.tr/haberler/tasinmaz-satislarinda-guvenli-odeme-sistemi-1-aralik-2026-tarihinde-uygulamaya-aliniyor" target="_blank" rel="noopener">Ticaret Bakanlığı duyurusu</a> · <a href="https://ticaret.gov.tr/duyurular/tasinmaz-satislarinda-guvenli-odeme-sistemi-rehberi" target="_blank" rel="noopener">Kullanım rehberi</a></p>`;
async function ensureBrandRefresh(env) {
  if (await first(env, 'SELECT value FROM settings WHERE key=?', BRAND_MIGRATION)) return;
  const now = nowIso();
  const categorySlug = 'sektore-dair-cikan-haberler';
  const articleSlug = 'tasinmaz-guvenli-odeme-sistemi-baslangic-isleyis';
  const statements = [
    ...Object.entries({
      site_name: 'CF Gayrimenkul', site_tagline: 'Geleceğe Değer Katar',
      logo_url: '/assets/cf-logo.png', favicon_url: '/assets/cf-logo.png',
      seo_title_suffix: ' | CF Gayrimenkul',
      seo_description: 'Muğla, Fethiye, Göcek ve Seydikemer’de güvenilir gayrimenkul danışmanlığı; satılık ve kiralık villa, daire, arazi ve ticari taşınmazlar.',
      phone: '05324021434', whatsapp: '905324021434',
      email: 'cfgayrimenkul@hotmail.com',
      address: 'Cumhuriyet Mahallesi, Çarşı Caddesi No: 85, Fethiye / Muğla',
      banner_autoplay: '0',
    }).map(([k, v]) => ['INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value', k, v]),
    ['UPDATE pages SET title=?, body=?, body_en=?, body_ru=?, updated_at=? WHERE slug=?', 'Hakkımızda', sanitizeHtml(ABOUT_BODY), '', '', now, 'hakkimizda'],
    ['UPDATE pages SET body=?, body_en=?, body_ru=?, updated_at=? WHERE slug=?', sanitizeHtml('<p>CF Gayrimenkul’e ilan, portföy ve danışmanlık talepleriniz için ulaşabilirsiniz. Telefon, WhatsApp veya aşağıdaki iletişim formunu kullanabilirsiniz.</p><p>Adres: Cumhuriyet Mahallesi, Çarşı Caddesi No: 85, Fethiye / Muğla.</p>'), '', '', now, 'iletisim'],
    ['INSERT OR IGNORE INTO blog_categories(slug,name,name_en,name_ru,kind,sort_key) VALUES(?,?,?,?,?,?)', categorySlug, 'SEKTÖRE DAİR ÇIKAN HABERLER', 'INDUSTRY NEWS', 'НОВОСТИ ОТРАСЛИ', 'news', 40],
    ['INSERT OR IGNORE INTO posts(slug,category_id,title,excerpt,body,image,status,author,source,published_at,updated_at) VALUES(?,(SELECT id FROM blog_categories WHERE slug=?),?,?,?,?,\'yayinda\',?,\'admin\',?,?)', articleSlug, categorySlug, 'Taşınmaz Satışlarında Güvenli Ödeme Sistemi: Başlangıç ve İşleyiş', '1 Aralık 2026’da uygulamaya alınan Güvenli Ödeme Sistemi’nde Web Tapu başvurusundan havuz hesabına ödeme ve tapu devri sonrası aktarım adımlarına kısa bakış.', sanitizeHtml(SAFE_PAYMENT_BODY), '/assets/cf-brand-banner.png', 'CF Gayrimenkul', now, now],
    ['UPDATE banners SET title=\'\',subtitle=\'\',image=?,link=\'\',button=\'\',visible=CASE WHEN id=(SELECT id FROM banners ORDER BY sort_key,id LIMIT 1) THEN 1 ELSE 0 END', '/assets/cf-brand-banner.png'],
    ['INSERT OR REPLACE INTO settings(key,value) VALUES(?,?)', BRAND_MIGRATION, now],
  ];
  await batch(env, statements);
}
async function ensureBrandFooter(env) {
  if (await first(env, 'SELECT value FROM settings WHERE key=?', BRAND_FOOTER_MIGRATION)) return;
  await batch(env, [
    ['INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=CASE WHEN settings.value=? THEN excluded.value ELSE settings.value END', 'footer_text', '© {yıl} CF Gayrimenkul — Tüm hakları saklıdır.', '© {yıl} Sahibinden Fethiye — Tüm hakları saklıdır.'],
    ['INSERT OR IGNORE INTO settings(key,value) VALUES(?,?)', BRAND_FOOTER_MIGRATION, nowIso()],
  ]);
}

async function ensureIndependentBrand(env) {
  const key = 'independent_brand_20261221';
  if (await first(env, 'SELECT value FROM settings WHERE key=?', key)) return;
  const values = {
    site_name: 'Sahibinden Fethiye', seo_title_suffix: ' | Sahibinden Fethiye',
    site_tagline: 'Fethiye ve Seydikemer taşınmazları', phone: '', whatsapp: '', email: '', address: '',
    logo_url: '/logo.png', favicon_url: '/favicon.png',
    footer_text: '© {yıl} Sahibinden Fethiye', banner_autoplay: '0',
  };
  await batch(env, [
    ...Object.entries(values).map(([k,v]) => ['INSERT INTO settings(key,value) VALUES(?,?) ON CONFLICT(key) DO UPDATE SET value=excluded.value',k,v]),
    ["UPDATE banners SET visible=0"],
    ["UPDATE banners SET image='/assets/independent-banner.jpg',title='',subtitle='',link='',button='',visible=1 WHERE id=(SELECT id FROM banners ORDER BY sort_key,id LIMIT 1)"],
    ["UPDATE pages SET body='',body_en='',body_ru='' WHERE slug IN ('hakkimizda','iletisim')"],
    ["UPDATE posts SET image='/assets/independent-banner.jpg' WHERE image IN ('/assets/cf-brand-banner.png','/assets/brand-banner.png')"],
    ["UPDATE posts SET author='' WHERE author IN ('CF Gayrimenkul','İbrahim Çallı')"],
    ['INSERT OR IGNORE INTO settings(key,value) VALUES(?,?)', key, nowIso()],
  ]);
}
export async function ensureSeed(env) {
  if (seeded.has(env)) return { seeded: false };
  const done = await first(env, "SELECT value FROM settings WHERE key='seeded'");
  if (done) { await ensureV2(env); await ensureV3(env); await ensureBrandRefresh(env); await ensureBrandFooter(env); await ensureIndependentBrand(env); seeded.add(env); return { seeded: false }; }
  // Yarış: yalnız 'seeded' satırını ilk ekleyen (changes=1) tohumlar.
  const claim = await run(env, "INSERT OR IGNORE INTO settings(key,value) VALUES('seeded',?)", nowIso());
  const won = claim && claim.meta ? claim.meta.changes === 1 : true;
  seeded.add(env);
  if (!won) return { seeded: false };
  try {
    const now = nowIso();
    const st = [];
    if (!Number(await scalar(env, 'SELECT COUNT(*) FROM menu_items'))) {
      SEED_MENU.forEach((m, i) => st.push(['INSERT INTO menu_items(menu,parent_id,label,label_en,label_ru,kind,target,slug,sort_key,visible) VALUES(\'main\',0,?,?,?,?,?,?,?,1)', m.label, m.en, m.ru, m.kind, m.target, m.slug, (i + 1) * 10]));
    }
    for (const p of PAGES) st.push(['INSERT OR IGNORE INTO pages(slug,title,title_en,title_ru,body,body_en,body_ru,visible,updated_at) VALUES(?,?,?,?,?,?,?,1,?)', p.slug, p.title, p.title_en, p.title_ru, sanitizeHtml(p.body), sanitizeHtml(p.body_en), sanitizeHtml(p.body_ru), now]);
    SEED_TAGS.forEach(([n, en, ru, c], i) => st.push(['INSERT OR IGNORE INTO tags(name,name_en,name_ru,color,sort_key) VALUES(?,?,?,?,?)', n, en, ru, c, i + 1]));
    SEED_CATEGORIES.forEach((c, i) => st.push(['INSERT OR IGNORE INTO blog_categories(slug,name,name_en,name_ru,kind,sort_key) VALUES(?,?,?,?,?,?)', slugify(c.name, 80), c.name, c.en, c.ru, c.kind, i + 1]));
    if (!Number(await scalar(env, 'SELECT COUNT(*) FROM banners'))) {
      st.push(['INSERT INTO banners(title,subtitle,image,link,button,sort_key,visible) VALUES(?,?,?,?,?,1,1)', "Fethiye'de hayalinizdeki ev", 'Satılık ve kiralık villa, daire ve arazi ilanları', '', '/satilik-villa', 'İlanları İncele']);
    }
    for (const p of POSTS) {
      const cat = SEED_CATEGORIES.find((c) => c.name === p.category);
      const body = sanitizeHtml(p.body);
      st.push(['INSERT OR IGNORE INTO posts(slug,category_id,title,excerpt,body,image,status,author,source,published_at,updated_at) VALUES(?,COALESCE((SELECT id FROM blog_categories WHERE slug=?),0),?,?,?,\'\',\'yayinda\',?,\'import\',?,?)', p.slug, slugify(cat ? cat.name : p.category, 80), p.title, p.excerpt, body, 'İbrahim Çallı', p.published_at || now, now]);
    }
    await batch(env, st);
    await ensureV2(env); await ensureV3(env); await ensureBrandRefresh(env); await ensureBrandFooter(env); await ensureIndependentBrand(env);
    return { seeded: true };
  } catch (e) {
    try { await run(env, "DELETE FROM settings WHERE key='seeded'"); } catch { /* yoksay */ }
    seeded.delete(env);
    throw e;
  }
}

