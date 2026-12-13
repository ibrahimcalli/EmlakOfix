//! Yedekten geri yükleme. Çalışan program veritabanını değiştirmez: program kapanır,
//! bu modül (aynı ikili, `--geri-yukle` kipinde) dosyayı doğrulayıp yerine koyar ve programı yeniden açar.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

fn result_file() -> PathBuf {
    std::env::temp_dir().join("emlakofis_geri_yukleme_sonuc.txt")
}

/// Açılışta: son geri yükleme sonucunu verir (ve dosyayı siler). (başarılı mı, mesaj)
pub fn take_notice() -> Option<(bool, String)> {
    let p = result_file();
    let t = std::fs::read_to_string(&p).ok()?;
    let _ = std::fs::remove_file(&p);
    let (k, m) = t.split_once('|')?;
    Some((k == "tamam", m.trim().to_string()))
}

struct Staging(PathBuf);
impl Drop for Staging {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn staging(dir: &Path) -> Result<Staging, String> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    loop {
        let name = format!(".restore-{}-{}-{}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed));
        let path = dir.join(name);
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)] {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => return Ok(Staging(path)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
}

// Move the entire old SQLite file set aside before installing. Never discard a
// sidecar before success; a failed rename must leave the original set usable.
fn install(staged: &Path, dir: &Path, rollback: &Path) -> Result<(), String> {
    let mut moved = Vec::new();
    let result = (|| -> std::io::Result<()> {
        for name in ["emlak.db", "emlak.db-wal", "emlak.db-shm", "emlak.db-journal"] {
            let from = dir.join(name);
            match std::fs::symlink_metadata(&from) {
                Ok(meta) if meta.is_file() => {
                    std::fs::rename(&from, rollback.join(name))?;
                    moved.push(name);
                }
                Ok(_) => return Err(std::io::Error::other("SQLite yolu normal dosya değil")),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
                Err(e) => return Err(e),
            }
        }
        std::fs::rename(staged, dir.join("emlak.db"))
    })();
    if let Err(e) = result {
        for name in moved.into_iter().rev() {
            if let Err(rollback_error) = std::fs::rename(rollback.join(name), dir.join(name)) {
                return Err(format!("Yedek yerine konamadı: {e}; önceki veri {} altında korundu: {rollback_error}", rollback.display()));
            }
        }
        return Err(format!("Yedek yerine konamadı: {e}"));
    }
    Ok(())
}

/// Yedek dosyasını doğrular ve `data_dir/emlak.db` yerine koyar. Mevcut veri `yedekler/` altına saklanır.
pub fn restore(data_dir: &Path, src: &Path, pw: &str) -> Result<String, String> {
    let raw = std::fs::read(src).map_err(|e| format!("Yedek okunamadı: {e}"))?;
    let plain = if raw.starts_with(b"EOBK1") {
        crate::ext_db::decrypt_bytes(&raw, pw).map_err(|e| format!("Şifre çözülemedi (parola yanlış olabilir): {e}"))?
    } else {
        raw
    };
    if !plain.starts_with(b"SQLite format 3\0") {
        return Err("Bu dosya bir Emlak Ofis yedeği (SQLite) değil.".into());
    }
    std::fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
    let stage = staging(data_dir)?;
    let tmp = stage.0.join("incoming.db");
    {
        use std::io::Write;
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)] {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        options.open(&tmp).and_then(|mut f| { f.write_all(&plain)?; f.sync_all() }).map_err(|e| e.to_string())?;
    }
    let check = (|| -> Result<(), String> {
        let c = rusqlite::Connection::open_with_flags(&tmp, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| e.to_string())?;
        let ic: String = c.query_row("PRAGMA integrity_check", [], |r| r.get(0)).map_err(|e| e.to_string())?;
        if ic != "ok" {
            return Err(format!("Yedek bozuk: {ic}"));
        }
        let ver: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(|e| e.to_string())?;
        if ver > crate::ext_db::DB_VERSION {
            return Err(format!("Bu yedek daha yeni bir program sürümüne ait (şema {ver}); önce programı güncelleyin."));
        }
        c.query_row("SELECT COUNT(*) FROM portfolios", [], |r| r.get::<_, i64>(0)).map_err(|_| "Yedekte portföy tablosu yok.".to_string())?;
        Ok(())
    })();
    if let Err(e) = check {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let db = data_dir.join("emlak.db");
    let mut saved = String::new();
    if db.exists() {
        let dir = data_dir.join("yedekler");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let backup_stage = staging(&dir)?;
        let target = backup_stage.0.join("previous.db");
        // A raw copy is not a valid fallback: committed data may still be in WAL.
        rusqlite::Connection::open_with_flags(&db, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
            .and_then(|c| c.execute("VACUUM INTO ?1", [target.to_string_lossy().to_string()]).map(|_| ()))
            .map_err(|e| format!("Mevcut veri saklanamadı, geri yükleme iptal edildi: {e}"))?;
        #[cfg(unix)] {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
        }
        let target_name = format!("emlak_geri_yukleme_oncesi_{}.db", backup_stage.0.file_name().unwrap().to_string_lossy());
        let final_backup = dir.join(target_name);
        std::fs::rename(&target, &final_backup).map_err(|e| e.to_string())?;
        saved = final_backup.display().to_string();
    }
    let rollback = stage.0.join("previous");
    std::fs::create_dir(&rollback).map_err(|e| e.to_string())?;
    if let Err(e) = install(&tmp, data_dir, &rollback) {
        // If rollback itself failed, keep every remaining old file for recovery.
        if std::fs::read_dir(&rollback).map(|mut it| it.next().is_some()).unwrap_or(true) {
            std::mem::forget(stage);
        }
        return Err(e);
    }
    Ok(saved)
}

/// `emlak-ofis --geri-yukle <dosya> [--veri <klasör>] [--sonra-ac]`; parola EMLAK_YEDEK_PAROLA ortam değişkeninden.
pub fn run_cli(args: &[String]) -> ! {
    let get = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let src = PathBuf::from(get("--geri-yukle").unwrap_or_default());
    let dir = get("--veri").map(PathBuf::from).unwrap_or_else(crate::app::default_data_dir);
    let reopen = args.iter().any(|a| a == "--sonra-ac");
    if reopen {
        std::thread::sleep(Duration::from_millis(2500)); // programın kapanmasını bekle
    }
    let pw = std::env::var("EMLAK_YEDEK_PAROLA").unwrap_or_default();
    let r = restore(&dir, &src, &pw);
    match &r {
        Ok(saved) => {
            println!("Geri yükleme tamamlandı. Önceki veri: {}", if saved.is_empty() { "(yoktu)" } else { saved });
            let _ = std::fs::write(result_file(), format!("tamam|Yedekten geri yüklendi. Önceki veri saklandı: {saved}"));
        }
        Err(e) => {
            eprintln!("Geri yükleme başarısız: {e}");
            let _ = std::fs::write(result_file(), format!("hata|{e}"));
        }
    }
    if reopen {
        if let Ok(exe) = std::env::current_exe() {
            let _ = crate::updater::spawn_detached(&mut Command::new(exe));
        }
    }
    std::process::exit(if r.is_ok() { 0 } else { 1 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporary_restore_install_failure_preserves_database_and_sidecars() {
        let dir = std::env::temp_dir().join(format!("eo-restore-failure-{}", rand::random::<u64>()));
        std::fs::create_dir(&dir).unwrap();
        let stage = staging(&dir).unwrap();
        let rollback = stage.0.join("rollback");
        std::fs::create_dir(&rollback).unwrap();
        for name in ["emlak.db", "emlak.db-wal", "emlak.db-shm", "emlak.db-journal"] {
            std::fs::write(dir.join(name), name).unwrap();
        }
        assert!(install(&stage.0.join("missing.db"), &dir, &rollback).is_err());
        for name in ["emlak.db", "emlak.db-wal", "emlak.db-shm", "emlak.db-journal"] {
            assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), name);
        }
        drop(stage);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn temporary_restore_vacuum_failure_leaves_existing_database_untouched() {
        let dir = std::env::temp_dir().join(format!("eo-restore-vacuum-{}", rand::random::<u64>()));
        std::fs::create_dir(&dir).unwrap();
        let backup = dir.join("backup.db");
        { let c = rusqlite::Connection::open(&backup).unwrap(); c.execute_batch("CREATE TABLE portfolios(id INTEGER)").unwrap(); }
        let live = dir.join("live");
        std::fs::create_dir(&live).unwrap();
        std::fs::write(live.join("emlak.db"), b"broken existing database").unwrap();
        assert!(restore(&live, &backup, "").is_err());
        assert_eq!(std::fs::read(live.join("emlak.db")).unwrap(), b"broken existing database");
        assert!(!std::fs::read_dir(&live).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with(".restore-")));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn geri_yukleme_dogrular_ve_eskiyi_saklar() {
        let dir = std::env::temp_dir().join(format!("eo_restore_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // "yedek": gerçek şema + bir kayıt
        let bak = dir.join("yedek.db");
        {
            let db = crate::db::Db::open(&bak).unwrap();
            db.conn.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
            db.conn.execute("INSERT INTO portfolios(title,creator_id,created_at,updated_at) VALUES('YEDEKTEKI',0,'2026-01-01 00:00:00','2026-01-01 00:00:00')", []).unwrap();
            db.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
        }
        // mevcut veri
        let live = dir.join("veri");
        std::fs::create_dir_all(&live).unwrap();
        {
            let db = crate::db::Db::open(&live.join("emlak.db")).unwrap();
            db.conn.execute_batch("PRAGMA foreign_keys=OFF").unwrap();
            db.conn.execute("INSERT INTO portfolios(title,creator_id,created_at,updated_at) VALUES('GUNCEL',0,'2026-02-02 00:00:00','2026-02-02 00:00:00')", []).unwrap();
        }
        let saved = restore(&live, &bak, "").unwrap();
        assert!(saved.contains("geri_yukleme_oncesi"));
        let c = rusqlite::Connection::open(live.join("emlak.db")).unwrap();
        let t: String = c.query_row("SELECT title FROM portfolios", [], |r| r.get(0)).unwrap();
        assert_eq!(t, "YEDEKTEKI");
        let c2 = rusqlite::Connection::open(&saved).unwrap();
        let t2: String = c2.query_row("SELECT title FROM portfolios", [], |r| r.get(0)).unwrap();
        assert_eq!(t2, "GUNCEL");
        // bozuk dosya mevcut veriye dokunmaz
        let junk = dir.join("cop.db");
        std::fs::write(&junk, b"bu bir yedek degil").unwrap();
        assert!(restore(&live, &junk, "").is_err());
        let c3 = rusqlite::Connection::open(live.join("emlak.db")).unwrap();
        let t3: String = c3.query_row("SELECT title FROM portfolios", [], |r| r.get(0)).unwrap();
        assert_eq!(t3, "YEDEKTEKI");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
