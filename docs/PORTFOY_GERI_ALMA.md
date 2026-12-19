# Panel üzerinden site portföylerini geri alma

Yönetici hesabıyla Panel → **Repo / site portföy kontrolü** → **Siteyi kontrol et ve karşılaştır**.

- sahibindenfethiye.com.tr ve cfgayrimenkul.com aynı site veritabanını kullanır. Kayıtlar GitHub kaynak dosyalarında tutulmaz.
- Sitedeki kayıtlar ve yalnız bu bilgisayardaki kayıtlar kapaklarıyla gösterilir. Başlık/mahalle/durum araması kullanılabilir.
- Benzerlik ilan numarasına göre belirlenmez. Aynı numaralı farklı ilanlar ayrı tutulur.
- İstenen kayıtları işaretleyin veya **Listelenenlerin hepsini seç** seçeneğini kullanın. **Seçilenleri açıklama ve fotoğraflarıyla içeri aktar** ile aktarımı başlatın.
- Açıklamaların Türkçe/İngilizce/Rusça sürümleri, desteklenen alanlar, etiketler ve tüm sıralı site fotoğrafları alınır. Ek site alanları kaynak kayıtta saklanır ve sonraki eşitlemede korunur.
- Her portföyün fotoğrafları eksiksiz hazırlandıktan sonra tek veritabanı işlemiyle kaydedilir. Hatalı kayıtlar sonuçta ayrıca belirtilir; mevcut yerel kayıtlar silinmez veya değiştirilmez.
- İçe gelen kayıtlar Taslak olur. Site kimlikleri ayrı saklanır; yerel numara farkı başka bir site ilanını değiştirmeye yol açmaz.
- Siteye hiç gönderilmemiş özel CRM ve yerel fiyat geçmişi site veritabanından geri üretilemez.

## Bağlantı ve güncelleme

Mevcut web eşitleme anahtarı değişmez. Ayrı `PORTFOLIO_READ_TOKEN` yalnızca `GET /api/recovery/listings` üzerinden portföy okur; ayar, kullanıcı, ekleme/silme işlemlerinde kullanılamaz. Laptop veritabanında bağlantı site adresine bağlı tutulur. Anahtarlar GitHub'a gönderilmez.

Ayarlar → Hakkında ve güncelleme altında açılışta sessiz kontrol açık olmalıdır. Yeni, bu platforma uygun sürüm bulunduğunda girişten sonra onay istenir; kendiliğinden kurulmaz. Kontrol sonucu Panel'de de görünür.
