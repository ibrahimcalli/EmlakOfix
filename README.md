# Emlak Ofis (EmlakOfix)

Rust (egui + SQLite + tiny_http) ile yazılmış, Windows ve Linux'ta çalışan emlak ofisi masaüstü programı.
Yalnızca ofis içi kullanım içindir; tek bir ana bilgisayar sunucu olur, diğer bilgisayarlar ağdan bağlanır.

## Sürüm 1.9.6

- Yıldız tarlası ve renkli dalgalar yerine çevrimdışı, gömülü Hubble Jüpiter ve Baloncuk Bulutsusu video sahneleri.
- Işık parçacıkları ve bağlantıları iki kat, yörünge görünümü 1,5 kat büyütüldü.
- Güneş sistemi gerçek Güneş ve sekiz gezegen fotoğrafını kullanır. Boyutlar ve hareketler temsilidir.
- Aurora yerine son açık ekran üzerinde birleşen, mercek etkisi yapan ve aşağı süzülen yağmur damlaları. Ekran görüntüsü yalnızca bellekte tutulur, uyanınca bırakılır.
- Eski efekt seçim numaraları ve 5/10/15/30 saniye ayarları korunur. Varsayılan bekleme 10 saniyedir.
- [Görüntü kaynakları, krediler ve kullanım notları](assets/idle/SOURCES.md).

## Sürüm 1.9.5

- Güncelleme başarı bildirimi açılıştan sonra görünür; kullanıcı kapatana kadar saklanır.
- **Ayarlar → Görünüm → Bekleme efektleri**: Yıldız tarlası, Renkli dalgalar, Işık parçacıkları, Yörüngeler ve Aurora. Bekleme 5/10/15/30 saniye; varsayılan 10 saniye. İşlem veya form düzenleme sırasında başlamaz; uyandıran tıklama alttaki düğmeye iletilmez.
- Haritada koordinat, girilen mahalle sınırıyla birlikte değerlendirilir. Uyumlu ve doğrulanabilen koordinat kullanılır; koordinat yoksa, dışarıdaysa veya sınır verisiyle doğrulanamıyorsa **yaklaşık mahalle merkezi** gösterilir. Ham kayıt değiştirilmez.
- Muğla’da 567 mahalle için merkez verisi, 49 mahalle için sınır poligonu vardır. Sınırı olmayan bir mahallede koordinatın içeride olduğu iddia edilmez. Merkez verisi de yoksa bunun eksik olduğu açıkça gösterilir. [Veri kaynakları ve lisans](assets/MUGLA-KONUM-KAYNAKLARI.md).
- Aynı merkezdeki portföylerin sayısı işaret üzerinde görünür; tekrar tıklanarak diğer portföy seçilir.
- Koordinat çözümleme açıkça **Koordinatı çöz** düğmesiyle yapılır. Türkçe ondalık virgüllü çiftler boşluk veya noktalı virgülle desteklenir; tamamlanmamış giriş otomatik konuma çevrilmez.

## GitHub güncelleme akışı

- Açılışta GitHub’daki en güncel kararlı sürüm arka planda kontrol edilir. İnternet yoksa açılış devam eder; hata penceresi açılmaz.
- Yeni sürüm varsa girişten sonra onay istenir. **Daha sonra** seçildiğinde indirme veya kurulum yapılmaz. **Şimdi güncelle** onayından sonra uygun paket indirilir, GitHub SHA-256 özeti ve paket içeriği doğrulanır; mevcut yeniden başlatma ve geri alma akışı kullanılır.
- **Ayarlar → Hakkında ve güncelleme → GitHub’dan güncelleme** bölümünden elle kontrol yapılabilir ve açılış kontrolü kapatılabilir. Herkese açık depo için GitHub hesabı veya erişim anahtarı gerekmez.
- Linux paketinin bulunmadığı, ağ bağlantısının kesildiği veya dosya doğrulamasının başarısız olduğu durumlarda program güncellenmez. Güvenilir yayıncı anahtarı tanımlıysa dijital imza zorunluluğu korunur.
- Yönetici güncellemesinde yedek alınamazsa kurulum durdurulur. Sunucuya gönderilmeyi bekleyen çevrimdışı kayıtlar varken GitHub güncellemesi başlatılmaz.

GitHub kontrolü yalnızca yayımlanan sürümleri kullanır; `main` dalından kaynak kod indirmez veya uygulama içinde derleme yapmaz. Yeni sürüm için `Cargo.toml` ve `Cargo.lock` sürümünü artırıp `vX.Y.Z` etiketiyle Release yayımlayın. `build.yml`, sürüm yayımlandığında Windows ve Linux testlerini çalıştırır; Linux ZIP paketini ve iki platformu içeren ortak ZIP paketini aynı Release’e ekler. Önceden yayımlanan bir sürümde eksik Linux paketini tamamlamak için `linux-release.yml` iş akışı etiket girilerek elle çalıştırılabilir. Windows kurulum sihirbazı ayrı iş akışında üretilir. İmzalı paket gerektiren kurulumlar için yayıncı imzasını taşıyan paket yayımlanmalıdır.

Güncellemenin algılanması için yalnızca kaynak kodu push etmek yeterli değildir; sürüm etiketi ve uygun güncelleme ZIP paketi GitHub Release içinde yayımlanır.

## Sürüm 1.9.1

- İlanın ana sayfada gösterilmesini masaüstünden ve web yönetiminden seçme.
- Arsa/Tarla gibi kategorileri doğru ilan sayfalarında birlikte listeleme.
- Blog için varsayılan liste/kart görünümü ve elle görünüm değiştirme.
- Mevcut kayıtlara `web_home` / `on_home` alanlarını ekleyen şema geçişleri.
- GitHub Actions üzerinden Windows kurulum sihirbazı üretme iş akışı.

Cloudflare D1 bağlantısının mevcut kimliği korunur. `web/schema_sifirla.sql`
yalnızca verileri silerek temiz kurulum yapmak içindir; normal güncellemede
çalıştırılmaz.

## Özellikler
- Kullanıcı girişi, roller (yönetici / müdür / çalışan); CRM kayıtları yalnızca yöneticiye görünür
- Portföy formu (fotoğraf, konum), küçük resim / liste görünümü (boyutlanabilir), Muğla ilçe-mahalle verisi
- Harita: kendi portföylerim / hepsi, satılık-kiralık-arazi renkleri, kısa etiketler
- PDF / DOCX tanıtım çıktısı (TR / EN / DE / RU), WhatsApp paylaşımı
- Mesai, görev ve bildirimler, hedefler, takvim, izin/puantaj, komisyon, denetim kaydı
- Ağ üzerinden ortak kullanım (otomatik keşif, isteğe bağlı HTTPS + sertifika sabitleme), şifreli yedek
- Uygulama içi güncelleme + geri alma, ed25519 imzalı güncelleme paketleri
- Gerçek harita altlığı (OpenStreetMap sokak, Esri uydu; önbellekli), arayüz Türkçe / English

## Derleme
Linux (Mint/Ubuntu): `./derle_linux.sh` — Windows: `derle_windows.bat`

Programda Ayarlar > Testler sekmesi tüm otomatik testleri çalıştırır (sonuçlar kopyalanabilir veya DOCX olarak kaydedilir).
Elle: `cargo build --release` ; test: `cargo test --release`
Linux için gerekli paketler: `build-essential pkg-config libxkbcommon-dev libwayland-dev`

## Güncelleme paketi
`python3 arac/paketle_guncelleme.py --surum X.Y.Z --linux target/release/emlak-ofis`
Programda: Ayarlar > Hakkında ve güncelleme > "Güncelleme paketi seç (.zip)".

## Güvenlik notu
Veritabanı (`emlak.db`), yedekler ve ayar dosyaları müşteri bilgisi içerir; bu depoya **eklenmez** (`.gitignore`).
Bağlantı şifreli değildir (HTTP); yalnızca güvendiğiniz ofis ağında kullanın, dışarıya açmayın.
