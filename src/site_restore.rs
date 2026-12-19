//! Site snapshot recovery. Local records are never overwritten; photos and record commit together.
use crate::{common::*, db::*, server::Resp};
use rusqlite::{params, OptionalExtension};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::{Cursor, Read},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, OnceLock,
    },
    time::Duration,
};
static BUSY: AtomicBool = AtomicBool::new(false);
static JOB: Mutex<Option<(String, i64, Value)>> = Mutex::new(None);
pub fn ensure(db: &Db) -> R<()> {
    db.conn.execute_batch("CREATE TABLE IF NOT EXISTS site_recovery(site TEXT NOT NULL,remote_id INTEGER NOT NULL,local_id INTEGER NOT NULL REFERENCES portfolios(id) ON DELETE CASCADE,fingerprint TEXT NOT NULL,payload TEXT NOT NULL,PRIMARY KEY(site,remote_id,local_id));")?;
    Ok(())
}
pub fn site_key(url: &str) -> String {
    let s = url.trim_end_matches('/');
    if matches!(
        s,
        "https://cfgayrimenkul.com"
            | "https://www.cfgayrimenkul.com"
            | "https://sahibindenfethiye.com.tr"
            | "https://www.sahibindenfethiye.com.tr"
    ) {
        "cf-shared-portfolios".into()
    } else {
        s.into()
    }
}
pub fn published_here(db: &Db, id: i64) -> bool {
    db.conn
        .query_row(
            "SELECT web_status='Yayında' FROM portfolios WHERE id=?",
            [id],
            |r| r.get::<_, bool>(0),
        )
        .unwrap_or(false)
}
pub fn remote_id(db: &Db, id: i64) -> i64 {
    let (url, _) = crate::web::site(db);
    db.conn.query_row("SELECT remote_id FROM site_recovery WHERE site=? AND local_id=? ORDER BY remote_id LIMIT 1",params![site_key(&url),id],|r|r.get(0)).unwrap_or(id)
}
pub fn original(db: &Db, id: i64) -> Option<Value> {
    let (url, _) = crate::web::site(db);
    db.conn.query_row("SELECT payload FROM site_recovery WHERE site=? AND local_id=? ORDER BY remote_id LIMIT 1",params![site_key(&url),id],|r|r.get::<_,String>(0)).ok().and_then(|s|serde_json::from_str(&s).ok())
}
fn read(db: &Db, path: &str, limit: u64) -> R<Vec<u8>> {
    let (url, mut token) = crate::web::site(db);
    if path == "/api/recovery/listings" {
        let origin = db.kv_get("web_recovery_origin").unwrap_or_default();
        if site_key(&origin) != site_key(&url) {
            return Err(ApiErr::bad(
                "Portföy okuma bağlantısı bu site adresi için tanımlı değil.",
            ));
        }
        token = db.kv_get("web_recovery_token").unwrap_or_default();
    }
    let public_photo = path.starts_with("/img/l/");
    if public_photo {
        token.clear();
    }
    if !url.starts_with("https://") || (!public_photo && token.is_empty()) {
        return Err(ApiErr::bad(
            "Ayarlar > Web sitesi bölümünde HTTPS site adresini ve bağlantı anahtarını tanımlayın.",
        ));
    }
    static HTTP: OnceLock<ureq::Agent> = OnceLock::new();
    let agent = HTTP.get_or_init(|| {
        ureq::AgentBuilder::new()
            .redirects(0)
            .timeout(Duration::from_secs(25))
            .user_agent(&format!("EmlakOfis/{}", env!("CARGO_PKG_VERSION")))
            .build()
    });
    for attempt in 0..3 {
        let mut request = agent.get(&format!("{url}{path}"));
        if !token.is_empty() {
            request = request.set("Authorization", &format!("Bearer {token}"));
        }
        match request.call() {
            Ok(response) => {
                let mut bytes = Vec::new();
                match response
                    .into_reader()
                    .take(limit + 1)
                    .read_to_end(&mut bytes)
                {
                    Ok(_) => {
                        if bytes.len() as u64 > limit {
                            return Err(ApiErr::bad("Site verisi boyut sınırını aştı."));
                        }
                        return Ok(bytes);
                    }
                    Err(_) if attempt < 2 => {}
                    Err(_) => {
                        return Err(ApiErr::bad(format!(
                            "Site verisi tamamlanamadı: {path}. Yeniden deneyin."
                        )))
                    }
                }
            }
            Err(error) => {
                let retry = matches!(&error, ureq::Error::Transport(_))
                    || matches!(&error,ureq::Error::Status(code,_) if *code==408||*code==429||*code>=500);
                let code = match &error {
                    ureq::Error::Status(code, _) => format!("HTTP {code}"),
                    _ => "Ağ bağlantısı".into(),
                };
                if !retry || attempt == 2 {
                    return Err(ApiErr::bad(format!(
                        "{code}: {path} okunamadı. Bağlantıyı kontrol edip yeniden deneyin."
                    )));
                }
            }
        }
        std::thread::sleep(Duration::from_millis(500 * (attempt + 1)));
    }
    Err(ApiErr::bad("Site okuması tamamlanamadı."))
}
fn snapshot(db: &Db) -> R<Vec<Value>> {
    let endpoint = if db
        .kv_get("web_recovery_token")
        .is_some_and(|s| !s.is_empty())
    {
        "/api/recovery/listings"
    } else {
        "/api/sync/export"
    };
    let v: Value = serde_json::from_slice(&read(db, endpoint, 16 * 1024 * 1024)?)
        .map_err(|_| ApiErr::bad("Site yanıtı okunamadı."))?;
    let rows = v["listings"]
        .as_array()
        .ok_or_else(|| ApiErr::bad("Sitede portföy dışa aktarma listesi bulunamadı."))?;
    if rows.len() > 10000 {
        return Err(ApiErr::bad("Çok fazla site kaydı var."));
    }
    Ok(rows.clone())
}
fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").to_string()
}
fn yes(v: &Value, k: &str) -> bool {
    v[k].as_bool()
        .unwrap_or_else(|| v[k].as_i64().unwrap_or(0) != 0)
}
pub(crate) fn fold(s: &str) -> String {
    s.to_lowercase()
        .replace('ı', "i")
        .replace('ç', "c")
        .replace('ğ', "g")
        .replace('ö', "o")
        .replace('ş', "s")
        .replace('ü', "u")
        .replace('\u{307}', "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn portfolio(v: &Value) -> R<Portfolio> {
    let mut input = v.clone();
    for k in ["furnished", "swap_ok", "credit_ok"] {
        input[k] = json!(yes(v, k));
    }
    if !input["tags"].is_array() {
        input["tags"] =
            serde_json::from_str(v["tags"].as_str().unwrap_or("[]")).unwrap_or(json!([]));
    }

    let mut p: Portfolio =
        serde_json::from_value(input).map_err(|_| ApiErr::bad("Portföy alanları okunamadı."))?;
    p.id = 0;
    p.crm_id = None;
    p.photos.clear();
    p.description = text(v, "desc_tr");
    p.description_en = text(v, "desc_en");
    p.description_ru = text(v, "desc_ru");
    if p.currency == "TRY" {
        p.currency = "TL".into();
    }
    p.status = "Taslak".into();
    p.web_status.clear();
    p.web_home = yes(v, "on_home");
    p.owner_name.clear();
    p.owner_phone.clear();
    p.owner_email.clear();
    p.owner_note.clear();
    p.owner_consent = false;
    p.furnished = yes(v, "furnished");
    p.swap_ok = yes(v, "swap_ok");
    p.credit_ok = yes(v, "credit_ok");
    p.tags = if let Some(a) = v["tags"].as_array() {
        a.iter()
            .filter_map(|x| x.as_str().map(str::to_owned))
            .collect()
    } else {
        serde_json::from_str(v["tags"].as_str().unwrap_or("[]")).unwrap_or_default()
    };
    if p.title.trim().is_empty() || !p.price.is_finite() || p.price < 0. || !p.gross_m2.is_finite()
    {
        return Err(ApiErr::bad("Portföyün başlık/fiyat/alan bilgisi geçersiz."));
    }
    Ok(p)
}
fn canonical(p: &Portfolio) -> Value {
    json!([
        p.title,
        p.listing_type,
        p.category,
        p.district,
        p.neighborhood,
        p.address,
        p.lat,
        p.lon,
        p.price,
        p.currency,
        p.gross_m2,
        p.net_m2,
        p.rooms,
        p.building_age,
        p.floor,
        p.total_floors,
        p.heating,
        p.deed_status,
        p.furnished,
        p.swap_ok,
        p.credit_ok,
        p.description,
        p.description_en,
        p.description_ru,
        p.tags
    ])
}
fn fingerprint(v: &Value) -> String {
    format!("{:x}", Sha256::digest(v.to_string().as_bytes()))
}
fn order(v: &Value) -> R<Vec<i64>> {
    let count = v["photo_count"].as_u64().unwrap_or(0);
    if count > 60 {
        return Err(ApiErr::bad("Fotoğraf sayısı sınırı aşıldı."));
    }
    let raw: Value =
        serde_json::from_str(v["photo_order"].as_str().unwrap_or("[]")).unwrap_or(Value::Null);
    let mut out = Vec::new();
    if let Some(a) = raw.as_array() {
        for n in a {
            let i = n
                .as_i64()
                .filter(|n| *n >= 0 && *n < 60)
                .ok_or_else(|| ApiErr::bad("Fotoğraf sırası geçersiz."))?;
            if !out.contains(&i) {
                out.push(i);
            }
        }
    }
    if out.is_empty() {
        out = (0..count as i64).collect();
    }
    Ok(out)
}
fn local(db: &Db, me: &UserInfo) -> R<Vec<Portfolio>> {
    let ids = db.rows("SELECT id FROM portfolios ORDER BY id", &[])?;
    ids.iter()
        .map(|v| db.get_portfolio(v["id"].as_i64().unwrap_or(0), me))
        .collect()
}
fn compare(db: &Db, me: &UserInfo, rows: &[Value]) -> R<Value> {
    ensure(db)?;
    let locals = local(db, me)?;
    let mut used = std::collections::HashSet::new();
    let mut out = Vec::new();
    for v in rows {
        let id = v["id"]
            .as_i64()
            .filter(|x| *x > 0)
            .ok_or_else(|| ApiErr::bad("Geçersiz site kimliği."))?;
        let p = portfolio(v)?;
        let mut matches = Vec::new();
        let mut same = false;
        for l in &locals {
            let exact = canonical(l) == canonical(&p);
            let similar = fold(&l.title) == fold(&p.title)
                || (fold(&l.district) == fold(&p.district)
                    && fold(&l.neighborhood) == fold(&p.neighborhood)
                    && !p.address.trim().is_empty()
                    && fold(&l.address) == fold(&p.address));
            if similar || exact {
                used.insert(l.id);
                same |= exact;
                matches.push(json!({"id":l.id,"title":l.title}));
            }
        }
        let cover = order(v)?.first().copied();
        out.push(json!({"id":id,"title":p.title,"district":p.district,"neighborhood":p.neighborhood,"price":p.price,"currency":p.currency,"photos":order(v)?.len(),"cover":cover,"description":p.description,"fingerprint":fingerprint(v),"local_only":false,"matches":matches,"state":if same{"Alanlar aynı · fotoğraflar aktarımda karşılaştırılır"}else if !matches.is_empty(){"Benzer · ayrı kayıt olarak alınır"}else{"Sadece sitede / farklı kayıt"}}));
    }
    for p in locals {
        if !used.contains(&p.id) {
            out.push(json!({"id":p.id,"title":p.title,"district":p.district,"neighborhood":p.neighborhood,"price":p.price,"currency":p.currency,"local_cover":p.photos.first(),"photos":p.photos.len(),"local_only":true,"state":"Sadece bu bilgisayarda","description":p.description}));
        }
    }
    let (url, _) = crate::web::site(db);
    Ok(json!({"site":url,"remote_count":rows.len(),"rows":out}))
}
fn decode(bytes: &[u8]) -> R<Vec<u8>> {
    let reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ApiErr::bad("Fotoğraf biçimi okunamadı."))?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(12000);
    limits.max_image_height = Some(12000);
    let mut reader = reader;
    reader.limits(limits);
    let image = reader
        .decode()
        .map_err(|_| ApiErr::bad("Fotoğraf tamamlanamadı; bu portföy kaydedilmedi."))?;
    let mut thumb = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image.thumbnail(360, 240).to_rgb8())
        .write_to(&mut thumb, image::ImageFormat::Jpeg)
        .map_err(|_| ApiErr::bad("Kapak hazırlanamadı."))?;
    Ok(thumb.into_inner())
}
fn save(db: &Db, me: &UserInfo, v: &Value, photos: &[(Vec<u8>, Vec<u8>)]) -> R<Value> {
    ensure(db)?;
    let p = portfolio(v)?;
    let id = v["id"].as_i64().ok_or_else(ApiErr::not_found)?;
    let (url, _) = crate::web::site(db);
    let key = site_key(&url);
    let hash = fingerprint(
        &json!({"record":v,"photos":photos.iter().map(|(full,_)|format!("{:x}",Sha256::digest(full))).collect::<Vec<_>>()}),
    );
    let tx = db.conn.unchecked_transaction()?;
    if let Some(existing) = tx
        .query_row(
            "SELECT local_id FROM site_recovery WHERE site=? AND remote_id=? AND fingerprint=?",
            params![key, id, hash],
            |r| r.get::<_, i64>(0),
        )
        .optional()?
    {
        tx.commit()?;
        return Ok(json!({"id":existing,"skipped":true}));
    }
    for existing in local(db, me)? {
        if canonical(&existing) == canonical(&p) && existing.photos.len() == photos.len() {
            let equal = existing
                .photos
                .iter()
                .zip(photos)
                .all(|(id, (full, _))| db.photo_data(*id, false).is_ok_and(|x| x == *full));
            if equal {
                tx.execute(
                    "INSERT OR REPLACE INTO site_recovery VALUES(?,?,?,?,?)",
                    params![key, id, existing.id, hash, v.to_string()],
                )?;
                tx.commit()?;
                return Ok(json!({"id":existing.id,"skipped":true}));
            }
        }
    }
    let new_id = db.create_portfolio(me, &p)?;
    for (full, thumb) in photos {
        db.add_photo(new_id, full, thumb)?;
    }
    tx.execute(
        "UPDATE portfolios SET tags=?,web_home=? WHERE id=?",
        params![p.tags.join(";"), p.web_home as i64, new_id],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO site_recovery VALUES(?,?,?,?,?)",
        params![key, id, new_id, hash, v.to_string()],
    )?;
    tx.commit()?;
    Ok(json!({"id":new_id,"skipped":false}))
}
fn recover_one(
    db: &Db,
    me: &UserInfo,
    row: &Value,
    mut fetch: impl FnMut(i64) -> R<Vec<u8>>,
) -> R<Value> {
    let mut photos = Vec::new();
    let mut size = 0;
    for n in order(row)? {
        let full = fetch(n)?;
        size += full.len();
        if size > 96 * 1024 * 1024 {
            return Err(ApiErr::bad(
                "Bu portföyün toplam fotoğraf boyutu çok büyük.",
            ));
        }
        let thumb = decode(&full)?;
        photos.push((full, thumb));
    }
    save(db, me, row, &photos)
}
fn run(db: &Db, me: &UserInfo, selected: Vec<Value>, job: &str) {
    let result = (|| -> R<()> {
        let rows = snapshot(db)?;
        for item in selected {
            let id = item["id"].as_i64().unwrap_or(0);
            let result = (|| -> R<Value> {
                let row = rows
                    .iter()
                    .find(|v| v["id"].as_i64() == Some(id))
                    .ok_or_else(ApiErr::not_found)?;
                if item["fingerprint"].as_str() != Some(fingerprint(row).as_str()) {
                    return Err(ApiErr::bad("Site kaydı değişmiş; yeniden kontrol edin."));
                }
                recover_one(db, me, row, |n| {
                    read(db, &format!("/img/l/{id}/{n}.jpg"), 8 * 1024 * 1024)
                })
            })();
            if let Some((key, _, status)) = JOB.lock().unwrap().as_mut() {
                if key == job {
                    status["processed"] = json!(status["processed"].as_u64().unwrap_or(0) + 1);
                    match result {
                        Ok(v) => {
                            let k = if v["skipped"] == true {
                                "skipped"
                            } else {
                                "created"
                            };
                            status[k] = json!(status[k].as_u64().unwrap_or(0) + 1)
                        }
                        Err(e) => status["errors"]
                            .as_array_mut()
                            .unwrap()
                            .push(json!(format!("Site #{id}: {}", e.1))),
                    }
                }
            }
        }
        Ok(())
    })();
    if let Some((key, _, status)) = JOB.lock().unwrap().as_mut() {
        if key == job {
            if let Err(e) = result {
                status["errors"].as_array_mut().unwrap().push(json!(e.1));
            }
            status["done"] = json!(true);
        }
    }
    BUSY.store(false, Ordering::SeqCst);
}
pub fn route(db: &Db, me: &UserInfo, method: &str, segs: &[&str], body: &[u8]) -> R<Option<Resp>> {
    if !segs.starts_with(&["api", "web", "reconcile"]) {
        return Ok(None);
    }
    if !me.is_admin() {
        return Err(ApiErr::forbidden());
    }
    match (method, segs) {
        ("GET", [_, _, _, "check"]) => Ok(Some(Resp::Json(compare(db, me, &snapshot(db)?)?))),
        ("GET", [_, _, _, "cover", id, n]) => {
            let id = id.parse::<i64>().map_err(|_| ApiErr::not_found())?;
            let n = n.parse::<i64>().map_err(|_| ApiErr::not_found())?;
            if id <= 0 || !(0..60).contains(&n) {
                return Err(ApiErr::not_found());
            }
            let bytes = read(db, &format!("/img/l/{id}/{n}.jpg"), 8 * 1024 * 1024)?;
            Ok(Some(Resp::Bytes(decode(&bytes)?, "image/jpeg")))
        }
        ("POST", [_, _, _, "import"]) => {
            let body: Value =
                serde_json::from_slice(body).map_err(|_| ApiErr::bad("Geçersiz seçim."))?;
            let selected = body["selected"]
                .as_array()
                .filter(|x| !x.is_empty() && x.len() <= 1000)
                .ok_or_else(|| ApiErr::bad("En az bir, en fazla 1000 portföy seçin."))?
                .clone();
            if BUSY.swap(true, Ordering::SeqCst) {
                return Err(ApiErr::bad("Bir aktarım zaten sürüyor."));
            }
            let key = format!("{:032x}", rand::random::<u128>());
            *JOB.lock().unwrap() = Some((
                key.clone(),
                me.id,
                json!({"done":false,"processed":0,"total":selected.len(),"created":0,"skipped":0,"errors":[]}),
            ));
            let path = db.path.clone();
            let me = me.clone();
            let job = key.clone();
            std::thread::spawn(move || match Db::open(&path) {
                Ok(db) => run(&db, &me, selected, &job),
                Err(e) => {
                    if let Some((_, _, s)) = JOB.lock().unwrap().as_mut() {
                        s["done"] = json!(true);
                        s["errors"] = json!([e.1]);
                    }
                    BUSY.store(false, Ordering::SeqCst);
                }
            });
            Ok(Some(Resp::Json(json!({"job":key}))))
        }
        ("GET", [_, _, _, "job", key]) => {
            let guard = JOB.lock().unwrap();
            let (id, owner, status) = guard.as_ref().ok_or_else(ApiErr::not_found)?;
            if id != key || *owner != me.id {
                return Err(ApiErr::not_found());
            }
            Ok(Some(Resp::Json(status.clone())))
        }
        _ => Err(ApiErr::not_found()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn db() -> (Db, UserInfo) {
        let db = Db::open(std::path::Path::new(":memory:")).unwrap();
        let id = db
            .create_user(
                "recovery-admin",
                "temporary-test-password",
                "Test",
                "Yönetici",
                "admin",
            )
            .unwrap();
        let me = db.user_by_id(id).unwrap().unwrap();
        db.kv_set("web_url", "https://sahibindenfethiye.com.tr")
            .unwrap();
        (db, me)
    }
    fn row() -> Value {
        json!({"id":1,"title":"Sitedeki villa","category":"Villa","district":"Fethiye","neighborhood":"Foça","price":6000000.0,"gross_m2":120.0,"currency":"TL","desc_tr":"Türkçe tam açıklama","desc_en":"Full description","desc_ru":"Описание","furnished":1,"swap_ok":0,"credit_ok":1,"photo_count":1,"tags":"[\"Deniz Manzaralı\"]","bathrooms":"2"})
    }
    fn image() -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(4, 3)
            .write_to(&mut bytes, image::ImageFormat::Jpeg)
            .unwrap();
        bytes.into_inner()
    }
    #[test]
    fn conflict_and_repeat_keep_local_data_and_all_descriptions() {
        let (db, me) = db();
        let mut old = Portfolio::new_blank();
        old.title = "Bu bilgisayardaki farklı portföy".into();
        let old_id = db.create_portfolio(&me, &old).unwrap();
        assert_eq!(old_id, 1);
        let v = row();
        let result = recover_one(&db, &me, &v, |_| Ok(image())).unwrap();
        let id = result["id"].as_i64().unwrap();
        assert_ne!(id, old_id);
        let p = db.get_portfolio(id, &me).unwrap();
        assert_eq!(p.description, "Türkçe tam açıklama");
        assert_eq!(p.description_en, "Full description");
        assert_eq!(p.description_ru, "Описание");
        assert_eq!(p.photos.len(), 1);
        assert!(p.furnished && p.credit_ok);
        assert_eq!(p.status, "Taslak");
        assert_eq!(p.web_status, "");
        assert_eq!(remote_id(&db, id), 1);
        let outgoing = crate::web::recovery_test_payload(&db, id).unwrap();
        assert_eq!(outgoing.0, 1);
        assert_eq!(outgoing.1["bathrooms"], "2");
        assert_eq!(outgoing.1["desc_en"], "Full description");
        assert_eq!(db.get_portfolio(old_id, &me).unwrap().title, old.title);
        db.conn
            .execute(
                "UPDATE portfolios SET description='Yerel düzenleme' WHERE id=?",
                [id],
            )
            .unwrap();
        assert_eq!(
            recover_one(&db, &me, &v, |_| Ok(image())).unwrap()["skipped"],
            true
        );
        assert_eq!(
            db.get_portfolio(id, &me).unwrap().description,
            "Yerel düzenleme"
        );
        let n: i64 = db
            .conn
            .query_row("SELECT count(*) FROM portfolios", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 2);
        let mut newer = v.clone();
        newer["price"] = json!(6100000.0);
        let next = recover_one(&db, &me, &newer, |_| Ok(image())).unwrap()["id"]
            .as_i64()
            .unwrap();
        assert_ne!(next, id);
        assert_eq!(remote_id(&db, id), 1);
        assert_eq!(remote_id(&db, next), 1);

        let payload: String = db
            .conn
            .query_row("SELECT payload FROM site_recovery", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&payload).unwrap()["bathrooms"],
            "2"
        );
    }
    #[test]
    fn failed_photo_leaves_no_partial_portfolio() {
        let (db, me) = db();
        let mut v = row();
        v["photo_count"] = json!(2);
        assert!(recover_one(&db, &me, &v, |n| Ok(if n == 0 {
            image()
        } else {
            b"broken".to_vec()
        }))
        .is_err());
        let n: i64 = db
            .conn
            .query_row("SELECT count(*) FROM portfolios", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0);
    }
    #[test]
    fn local_draft_deletion_does_not_remove_the_site_listing() {
        let (db, me) = db();
        let v = row();
        let result = recover_one(&db, &me, &v, |_| Ok(image())).unwrap();
        let id = result["id"].as_i64().unwrap();
        assert!(!published_here(&db, id));
        db.conn
            .execute(
                "UPDATE portfolios SET web_status='Yayında' WHERE id=?",
                [id],
            )
            .unwrap();
        assert!(published_here(&db, id));
    }
    #[test]
    fn sparse_cover_order_and_turkish_matching() {
        let mut v = row();
        v["photo_order"] = json!("[4,2,4]");
        assert_eq!(order(&v).unwrap(), vec![4, 2]);
        assert_eq!(fold("İBRAHİM IŞIK FOÇA"), "ibrahim isik foca");
        assert_eq!(
            site_key("https://cfgayrimenkul.com"),
            site_key("https://sahibindenfethiye.com.tr")
        );
    }
    #[test]
    fn reconciliation_requires_admin_before_network() {
        let (db, mut me) = db();
        me.role = "employee".into();
        assert_eq!(
            route(&db, &me, "GET", &["api", "web", "reconcile", "check"], b"")
                .err()
                .unwrap()
                .0,
            403
        );
    }
    #[test]
    fn comparison_does_not_match_by_id_alone() {
        let (db, me) = db();
        let mut p = Portfolio::new_blank();
        p.title = "Başka taşınmaz".into();
        db.create_portfolio(&me, &p).unwrap();
        let result = compare(&db, &me, &[row()]).unwrap();
        assert_eq!(result["rows"].as_array().unwrap().len(), 2);
        assert!(result["rows"][0]["matches"].as_array().unwrap().is_empty());
        assert_eq!(result["rows"][1]["local_only"], true);
    }
}
