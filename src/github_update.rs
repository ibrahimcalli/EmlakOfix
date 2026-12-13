//! Resmî GitHub sürümlerini kontrol eder; indirilen paket mevcut kurucuya verilir.
use crate::updater::{self, Package};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::time::Duration;

pub const REPOSITORY_URL: &str = "https://github.com/ibrahimcalli/EmlakOfix";
const API_URL: &str = "https://api.github.com/repos/ibrahimcalli/EmlakOfix/releases?per_page=100";
const MAX_METADATA: u64 = 4 * 1024 * 1024;
const MAX_DOWNLOAD: u64 = 128 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
    #[serde(default)]
    pub digest: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

fn version_key(tag: &str) -> Option<(u64, u64, u64)> {
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.');
    let mut next = || {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) { return None; }
        part.parse::<u64>().ok()
    };
    let version = (next()?, next()?, next()?);
    if parts.next().is_some() { return None; }
    Some(version)
}

impl Release {
    pub fn version(&self) -> &str { self.tag_name.strip_prefix('v').unwrap_or(&self.tag_name) }

    pub fn page_url(&self) -> String { format!("{REPOSITORY_URL}/releases/tag/{}", self.tag_name) }

    pub fn package_for(&self, platform: &str, arch: &str) -> Option<&Asset> {
        let base = format!("EmlakOfis-Guncelleme-{}", self.version());
        // Platform ve mimarisi belirtilen paket her zaman ortak paketten önce gelir.
        [format!("{base}-{platform}-{arch}.zip"), format!("{base}.zip")]
            .iter().find_map(|name| self.assets.iter().find(|asset| asset.name == *name))
    }
}

fn latest_from_json(bytes: &[u8]) -> Result<Release, String> {
    let releases: Vec<Release> = serde_json::from_slice(bytes)
        .map_err(|_| "GitHub sürüm bilgisi okunamadı. Biraz sonra yeniden deneyin.".to_string())?;
    releases.into_iter()
        .filter(|r| !r.draft && !r.prerelease && version_key(&r.tag_name).is_some())
        .max_by_key(|r| version_key(&r.tag_name))
        .ok_or_else(|| "GitHub’da yayımlanmış kararlı bir sürüm bulunamadı.".into())
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .https_only(true)
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(120))
        .user_agent(&format!("EmlakOfis/{}", updater::current_version()))
        .build()
}

fn request_error(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(403 | 429, _) => "GitHub istek sınırına ulaşıldı veya erişim reddedildi. Bir süre sonra yeniden deneyin.".into(),
        ureq::Error::Status(404, _) => "GitHub sürümü veya paket dosyası bulunamadı. Güncellemeleri yeniden kontrol edin.".into(),
        ureq::Error::Status(code, _) => format!("GitHub şu anda yanıt veremiyor (HTTP {code}). Daha sonra yeniden deneyin."),
        ureq::Error::Transport(_) => "GitHub’a bağlanılamadı. İnternet bağlantınızı kontrol edip yeniden deneyin.".into(),
    }
}

pub fn check_latest() -> Result<Release, String> {
    let response = agent().get(API_URL)
        .set("Accept", "application/vnd.github+json")
        .set("X-GitHub-Api-Version", "2022-11-28")
        .call().map_err(request_error)?;
    let mut bytes = Vec::new();
    response.into_reader().take(MAX_METADATA + 1).read_to_end(&mut bytes)
        .map_err(|_| "GitHub yanıtı tamamlanamadı. Yeniden deneyin.".to_string())?;
    if bytes.len() as u64 > MAX_METADATA { return Err("GitHub sürüm yanıtı beklenenden büyük.".into()); }
    latest_from_json(&bytes)
}

fn expected_digest(release: &Release, asset: &Asset) -> Result<String, String> {
    if version_key(&release.tag_name).is_none() || release.draft || release.prerelease {
        return Err("Yalnızca yayımlanmış kararlı sürümler indirilebilir.".into());
    }
    if asset.size == 0 || asset.size > MAX_DOWNLOAD {
        return Err("Güncelleme paketinin boyutu geçersiz veya izin verilen sınırdan büyük.".into());
    }
    if !asset.name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) {
        return Err("GitHub paket dosyasının adı geçersiz.".into());
    }
    let expected_url = format!("{REPOSITORY_URL}/releases/download/{}/{}", release.tag_name, asset.name);
    if asset.browser_download_url != expected_url {
        return Err("Paket bağlantısı resmî EmlakOfix deposuna ait değil.".into());
    }
    let hash = asset.digest.as_deref().and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| "GitHub paketinin doğrulama bilgisi eksik. Yayıncının paketi yeniden yüklemesi gerekiyor.".to_string())?;
    Ok(hash.to_ascii_lowercase())
}

fn copy_verified(mut reader: impl Read, mut file: impl Write, asset: &Asset, digest: &str) -> Result<(), String> {
    let mut buffer = [0u8; 65536];
    let mut hash = Sha256::new();
    let mut size = 0u64;
    loop {
        let count = reader.read(&mut buffer).map_err(|_| "Paket indirilirken bağlantı kesildi. Yeniden deneyin.".to_string())?;
        if count == 0 { break; }
        size += count as u64;
        if size > asset.size || size > MAX_DOWNLOAD { return Err("İndirilen paketin boyutu beklenenle uyuşmuyor.".into()); }
        file.write_all(&buffer[..count]).map_err(|e| format!("Güncelleme dosyası kaydedilemedi: {e}"))?;
        hash.update(&buffer[..count]);
    }
    if size != asset.size || format!("{:x}", hash.finalize()) != digest {
        return Err("İndirilen paket GitHub dosya özetiyle uyuşmuyor. Kurulmadı; yeniden indirin.".into());
    }
    Ok(())
}

fn binary_arch(bytes: &[u8], platform: &str) -> Option<&'static str> {
    let machine = if platform == "linux" && bytes.starts_with(b"\x7fELF") && bytes.get(5) == Some(&1) {
        u16::from_le_bytes(bytes.get(18..20)?.try_into().ok()?)
    } else if platform == "windows" && bytes.starts_with(b"MZ") {
        let offset = u32::from_le_bytes(bytes.get(60..64)?.try_into().ok()?) as usize;
        if bytes.get(offset..offset.checked_add(4)?)? != b"PE\0\0" { return None; }
        u16::from_le_bytes(bytes.get(offset.checked_add(4)?..offset.checked_add(6)?)?.try_into().ok()?)
    } else { return None; };
    match (platform, machine) {
        ("linux", 62) | ("windows", 0x8664) => Some("x86_64"),
        ("linux", 183) | ("windows", 0xaa64) => Some("aarch64"),
        ("linux", 3) | ("windows", 0x14c) => Some("x86"),
        _ => None,
    }
}

fn validate_package(package: &Package, release: &Release, platform: &str, arch: &str) -> Result<(), String> {
    if package.version != release.version() {
        return Err("Paketin sürümü GitHub sürümüyle uyuşmuyor. Kurulum iptal edildi.".into());
    }
    match package.bins.iter().find(|(p, _)| p == platform) {
        None => return Err(format!("Bu sürüm için {platform} güncelleme paketi henüz yayımlanmamış. Sürüm sayfasını kontrol edin.")),
        Some((_, bytes)) if binary_arch(bytes, platform) != Some(arch) => return Err("Paketin işlemci mimarisi bu bilgisayarla uyuşmuyor. Kurulmadı.".into()),
        _ => {}
    }
    Ok(())
}

pub fn download(release: &Release) -> Result<Package, String> {
    if !updater::is_newer(release.version(), updater::current_version()) {
        return Err("Bu sürüm mevcut programdan daha yeni değil.".into());
    }
    fetch_package(release)
}

fn fetch_package(release: &Release) -> Result<Package, String> {
    let asset = release.package_for(updater::platform(), std::env::consts::ARCH)
        .ok_or_else(|| "Bu bilgisayara uygun bir güncelleme paketi yayımlanmamış.".to_string())?;
    let digest = expected_digest(release, asset)?;
    let response = agent().get(&asset.browser_download_url).call().map_err(request_error)?;
    let dir = directories::ProjectDirs::from("tr", "Ofis", "EmlakOfis")
        .ok_or_else(|| "Güncelleme önbellek klasörü bulunamadı.".to_string())?
        .cache_dir().join("github-updates");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Güncelleme klasörü açılamadı: {e}"))?;
    let path = dir.join(format!("paket-{}-{}.zip", std::process::id(), rand::random::<u64>()));
    let mut options = std::fs::OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let result = (|| {
        let mut file = options.open(&path).map_err(|e| format!("Güncelleme dosyası oluşturulamadı: {e}"))?;
        copy_verified(response.into_reader(), &mut file, asset, &digest)?;
        file.sync_all().map_err(|e| format!("Güncelleme dosyası kaydedilemedi: {e}"))?;
        let package = updater::read_package_from_file(file, &updater::trusted_key())?;
        validate_package(&package, release, updater::platform(), std::env::consts::ARCH)?;
        Ok(package)
    })();
    let _ = std::fs::remove_file(path);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn release() -> Release {
        serde_json::from_value(json!({"tag_name":"v2.0.0","assets":[
            {"name":"EmlakOfis-Guncelleme-2.0.0.zip","size":3,"browser_download_url":"https://github.com/ibrahimcalli/EmlakOfix/releases/download/v2.0.0/EmlakOfis-Guncelleme-2.0.0.zip","digest":format!("sha256:{:x}",Sha256::digest(b"abc"))},
            {"name":"EmlakOfis-Guncelleme-2.0.0-linux-x86_64.zip","size":3,"browser_download_url":"https://github.com/ibrahimcalli/EmlakOfix/releases/download/v2.0.0/EmlakOfis-Guncelleme-2.0.0-linux-x86_64.zip","digest":format!("sha256:{:x}",Sha256::digest(b"abc"))}
        ]})).unwrap()
    }

    #[test]
    fn chooses_highest_stable_version_and_ignores_prereleases() {
        let bytes = serde_json::to_vec(&json!([
            {"tag_name":"v1.9.9"}, {"tag_name":"v1.10.0"},
            {"tag_name":"v8.0.0","draft":true}, {"tag_name":"v9.0.0","prerelease":true},
            {"tag_name":"v10.0.0-rc1"}, {"tag_name":"v3.0.0.1"}
        ])).unwrap();
        assert_eq!(latest_from_json(&bytes).unwrap().version(), "1.10.0");
        assert!(latest_from_json(b"[]").is_err());
        assert!(latest_from_json(b"invalid").is_err());
    }

    #[test]
    fn prefers_native_asset_and_never_chooses_another_architecture() {
        let mut r = release();
        assert!(r.package_for("linux", "x86_64").unwrap().name.ends_with("linux-x86_64.zip"));
        assert_eq!(r.package_for("windows", "x86_64").unwrap().name, "EmlakOfis-Guncelleme-2.0.0.zip");
        r.assets.remove(0);
        assert!(r.package_for("linux", "aarch64").is_none());
        assert!(r.package_for("windows", "x86_64").is_none());
    }

    #[test]
    fn refuses_foreign_links_missing_hashes_and_oversized_assets() {
        let r = release();
        let mut a = r.assets[0].clone();
        assert!(expected_digest(&r, &a).is_ok());
        a.browser_download_url = a.browser_download_url.replace("github.com/", "github.com.evil.example/");
        assert!(expected_digest(&r, &a).is_err());
        a = r.assets[0].clone(); a.digest = None;
        assert!(expected_digest(&r, &a).is_err());
        a = r.assets[0].clone(); a.size = MAX_DOWNLOAD + 1;
        assert!(expected_digest(&r, &a).is_err());
    }

    #[test]
    fn rejects_corrupt_truncated_and_oversized_downloads() {
        let r = release(); let a = &r.assets[0]; let hash = expected_digest(&r, a).unwrap();
        let mut out = Vec::new();
        copy_verified(&b"abc"[..], &mut out, a, &hash).unwrap();
        assert_eq!(out, b"abc");
        for bytes in [&b"abd"[..], &b"ab"[..], &b"abcd"[..]] {
            assert!(copy_verified(bytes, Vec::new(), a, &hash).is_err());
        }
    }

    #[test]
    fn rejects_wrong_platform_or_manifest_version() {
        let r = release();
        let mut binary = vec![0; 128];
        binary[..2].copy_from_slice(b"MZ"); binary[60..64].copy_from_slice(&64u32.to_le_bytes());
        binary[64..68].copy_from_slice(b"PE\0\0"); binary[68..70].copy_from_slice(&0x8664u16.to_le_bytes());
        let mut p = Package { version:"2.0.0".into(), notes:String::new(), bins:vec![("windows".into(),binary)], sigs:Default::default(), signed:false };
        assert!(validate_package(&p, &r, "linux", "x86_64").is_err());
        assert!(validate_package(&p, &r, "windows", "x86_64").is_ok());
        assert!(validate_package(&p, &r, "windows", "aarch64").is_err());
        p.version = "9.0.0".into();
        assert!(validate_package(&p, &r, "windows", "x86_64").is_err());
        assert_eq!(binary_arch(b"MZ", "windows"), None);
        let mut elf = vec![0; 20]; elf[..4].copy_from_slice(b"\x7fELF"); elf[5]=1; elf[18]=62;
        assert_eq!(binary_arch(&elf, "linux"), Some("x86_64"));
    }

    #[test]
    #[ignore = "Gerçek GitHub bağlantısı gerektirir; elle çalıştırılır"]
    fn live_github_check_returns_a_stable_release_without_installing() {
        let release = check_latest().unwrap();
        assert!(version_key(&release.tag_name).is_some());
        assert!(!release.draft && !release.prerelease);
        println!("GitHub: {}", release.tag_name);
    }
}

#[cfg(test)]
mod live_package_test {
    use super::*;
    #[test]
    #[ignore = "Yayımlanan gerçek GitHub paketini indirir; uygulamayı kurmaz"]
    fn published_linux_package_downloads_and_verifies() {
        let release=check_latest().unwrap();
        let package=fetch_package(&release).unwrap();
        assert_eq!(package.version,release.version());
        assert!(package.for_this_platform().is_some());
        println!("GitHub paketi indirildi ve doğrulandı: {}",package.version);
    }
}
