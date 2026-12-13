# EmlakOfix güvenlik kontrolleri • 13 Aralık 2026

Başlangıç `3da908c`. Linux, geçici veriler. `cargo test --release --locked --offline -j 2` ile 44 geçti, 0 başarısız, 4 atlandı.

## G1 • Onaylanan güncelleme — Geçti

İndirilen ZIP dosyası özet kontrolünden sonra yeniden açılıyordu. Paket artık aynı açık dosyadan okunuyor. Sürüm, mimari ve SHA-256 kontrolleri korunuyor.

src/github_update.rs, src/updater.rs

- `chooses_highest_stable_version_and_ignores_prereleases` — geçti

- `refuses_foreign_links_missing_hashes_and_oversized_assets` — geçti

- `rejects_corrupt_truncated_and_oversized_downloads` — geçti

- `rejects_wrong_platform_or_manifest_version` — geçti

- `prefers_native_asset_and_never_chooses_another_architecture` — geçti

- `existing_installations_check_at_startup_and_remember_opt_out` — geçti

- `surum_karsilastirma` — geçti

- `temporary_zip_manifest_limit_and_verified_handle_reuse` — geçti

- `paket_okuma_ve_ozet_dogrulama` — geçti

## G2 • Yedekten dönüş — Geçti

Tutarlı yedek oluşturulamıyorsa işlem duruyor. Dosya değişimi başarısız olursa eski veritabanı ve SQLite günlükleri geri taşınıyor.

src/restore.rs

- `temporary_restore_install_failure_preserves_database_and_sidecars` — geçti

- `temporary_restore_vacuum_failure_leaves_existing_database_untouched` — geçti

- `geri_yukleme_dogrular_ve_eskiyi_saklar` — geçti

## G3 • Yayıncı anahtarı — Geçti

Yeni gizli anahtar Unix sistemlerde baştan yalnızca sahibine okuma ve yazma izniyle oluşturuluyor. Mevcut gizli anahtarın üzerine yazılmıyor.

src/sign.rs

- `generated_temporary_key_is_private_and_never_overwritten` — geçti

## G4 • Bekleme modu — Geçti

GitHub kontrolü sürerken ekran koruyucu engelleniyor. İşlem koşulu kodda incelendi. Zamanlayıcı testi dört bekleme süresini ve çalışma sırasında durmayı kapsıyor.

src/idle.rs

- `starts_only_after_selected_delay_and_never_during_work` — geçti

## Ek doğrulama

İlk koşu 40 geçti, 0 başarısız, 4 atlandı. Yeni dört regresyon testi son koşuya dahil edildi.

- test github_update::tests::live_github_check_returns_a_stable_release_without_installing ... ok

- test github_update::live_package_test::published_linux_package_downloads_and_verifies ... ok

## Sınırlar

Doğrulanamadı — Windows davranışı, gerçek masaüstünde yeniden başlatma ve elektrik kesintisi sonrası kurtarma. İmza kontrolü güvenilir anahtar tanımlandığında zorunlu. GitHub’a kod gönderimi ayrı bir sürüm paketi oluşturmaz.

Standart koşuda atlanan testler

- test api::tests::ag_taramasi_sunucuyu_bulur ... ignored

- test github_update::live_package_test::published_linux_package_downloads_and_verifies ... ignored, Yayımlanan gerçek GitHub paketini indirir; uygulamayı kurmaz

- test github_update::tests::live_github_check_returns_a_stable_release_without_installing ... ignored, Gerçek GitHub bağlantısı gerektirir; elle çalıştırılır

- test idle::renderer_preview::export_five_native_renderer_previews ... ignored, Gerçek grafik görüntüleyici ve geçici çıktı klasörü gerektirir
