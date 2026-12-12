//! Açılış kontrolü sessizdir; indirme ve kurulum yalnızca kullanıcı onayıyla başlar.
use crate::app::{App, Stage};
use crate::github_update::{self, Release};
use crate::i18n_ui::ti;
use crate::theme::*;
use crate::ui_ext::{panel_box, primary};
use crate::updater;
use eframe::egui::{self, Color32, Ui};

impl App {
    pub fn show_update_success(&mut self, ctx: &egui::Context) -> bool {
        let Some(version) = self.update_notice.clone() else { return false; };
        let mut done = false;
        egui::Modal::new(egui::Id::new("update-completed")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.heading(ti("Güncelleme tamamlandı"));
            ui.label(format!("Emlak Ofis v{version}"));
            ui.label(ti("Yeni sürüm başarıyla açıldı. Verileriniz korunmuştur."));
            if version == updater::current_version() {
                ui.separator();
                ui.label(updater::RELEASE_NOTES);
            }
            done = ui.button(ti("Tamam")).clicked();
        });
        if done {
            self.update_notice = None;
            updater::dismiss_success_notice();
            self.idle.wake(std::time::Instant::now());
        }
        true
    }

    pub fn check_github_update(&mut self, startup: bool) {
        if self.ext.github_busy || self.ext.upd_busy { return; }
        self.ext.github_busy = true;
        self.ext.github_error = false;
        self.ext.github_message = ti("GitHub kontrol ediliyor…").into();
        self.spawn(github_update::check_latest, move |app, result| {
            app.ext.github_busy = false;
            match result {
                Ok(release) => {
                    let newer = updater::is_newer(release.version(), updater::current_version());
                    app.ext.github_message = if newer {
                        format!("Yeni sürüm hazır: v{}", release.version())
                    } else if updater::is_newer(updater::current_version(), release.version()) {
                        format!("Bu bilgisayardaki v{} sürümü, GitHub’daki v{} sürümünden daha yeni.", updater::current_version(), release.version())
                    } else {
                        ti("Programınız güncel.").into()
                    };
                    app.ext.github_prompt = startup && newer && release.package_for(updater::platform(), std::env::consts::ARCH).is_some();
                    app.ext.github_release = Some(release);
                }
                Err(error) => {
                    // Açılışta bağlantı hatası bildirim veya pencere açmaz.
                    app.ext.github_error = true;
                    app.ext.github_message = error;
                }
            }
        });
    }

    fn install_github_release(&mut self, release: Release) {
        if self.ext.github_busy || self.ext.upd_busy { return; }
        if crate::outbox::pending() > 0 {
            self.ext.github_error = true;
            self.ext.github_message = ti("Güncellemeden önce bekleyen kayıtların sunucuya gönderilmesini bekleyin.").into();
            return;
        }
        self.ext.github_prompt = false;
        self.ext.github_busy = true;
        self.ext.upd_busy = true;
        self.ext.github_error = false;
        self.ext.github_message = ti("Güncelleme indiriliyor ve doğrulanıyor…").into();
        self.spawn(move || github_update::download(&release), |app, result| {
            app.ext.github_busy = false;
            app.ext.upd_busy = false;
            match result {
                Ok(package) => {
                    // Onaydan sonra başlayan indirme boyunca yeni bir kayıt birikmiş olabilir.
                    if crate::outbox::pending() > 0 {
                        app.ext.github_error = true;
                        app.ext.github_message = ti("Güncellemeden önce bekleyen kayıtların sunucuya gönderilmesini bekleyin.").into();
                        return;
                    }
                    app.ext.github_message = ti("Kuruluyor… Program yeniden açılacak.").into();
                    app.run_install(package);
                }
                Err(error) => {
                    app.ext.github_error = true;
                    app.ext.github_message = error.clone();
                    app.err(error);
                }
            }
        });
    }

    pub fn github_update_section(&mut self, ui: &mut Ui) {
        let mut check = false;
        let mut approve = false;
        panel_box(ui, ti("GitHub’dan güncelleme"), ti("Yeni sürümler açılışta sessizce kontrol edilir. İndirme ve kurulum için onayınız gerekir."), |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("Bu bilgisayar: v{} · {} ({})", updater::current_version(), updater::platform(), std::env::consts::ARCH));
                ui.hyperlink_to("ibrahimcalli/EmlakOfix", github_update::REPOSITORY_URL);
            });
            let mut automatic = !self.cfg.github_auto_check_disabled;
            if ui.checkbox(&mut automatic, ti("Açılışta güncellemeleri sessizce kontrol et")).changed() {
                self.cfg.github_auto_check_disabled = !automatic;
                self.cfg.save();
            }
            ui.horizontal(|ui| {
                ui.add_enabled_ui(!self.ext.github_busy && !self.ext.upd_busy, |ui| {
                    check = primary(ui, ti("Güncellemeleri kontrol et"));
                });
                if self.ext.github_busy { ui.spinner(); }
            });
            if !self.ext.github_message.is_empty() {
                let color = if self.ext.github_error { Color32::from_rgb(190, 55, 55) } else { accent() };
                ui.colored_label(color, &self.ext.github_message);
            }
            if let Some(release) = &self.ext.github_release {
                ui.hyperlink_to(format!("GitHub sürümü: v{}", release.version()), release.page_url());
                if let Some(notes) = &release.body {
                    egui::ScrollArea::vertical().id_salt("github-notes").max_height(150.0).show(ui, |ui| { ui.label(notes); });
                }
                if updater::is_newer(release.version(), updater::current_version()) {
                    if release.package_for(updater::platform(), std::env::consts::ARCH).is_some() {
                        ui.add_enabled_ui(!self.ext.github_busy && !self.ext.upd_busy, |ui| {
                            approve = primary(ui, ti("Güncellemeyi incele ve onayla"));
                        });
                    } else {
                        ui.label(ti("Bu bilgisayara uygun güncelleme paketi henüz yayımlanmamış."));
                    }
                }
            }
        });
        if check { self.check_github_update(false); }
        if approve { self.ext.github_prompt = true; }
    }

    pub fn github_update_prompt(&mut self, ctx: &egui::Context) {
        if self.stage != Stage::Main || !self.ext.github_prompt || self.ext.upd_busy { return; }
        let Some(release) = self.ext.github_release.clone() else { return; };
        let mut install = false;
        let mut later = false;
        let response = egui::Modal::new(egui::Id::new("github-update-approval")).show(ctx, |ui| {
            ui.set_width(430.0);
            ui.heading(ti("Yeni sürüm hazır"));
            ui.label(format!("v{} → v{}", updater::current_version(), release.version()));
            if let Some(notes) = &release.body {
                egui::ScrollArea::vertical().id_salt("github-prompt-notes").max_height(180.0).show(ui, |ui| { ui.label(notes); });
            }
            ui.add_space(8.0);
            ui.label(ti("Onaylarsanız güncelleme GitHub’dan indirilir, doğrulanır ve program yeniden başlatılır. Kaydetmediğiniz çalışmalarınızı önce kaydedin."));
            let pending = crate::outbox::pending() > 0;
            if pending { ui.label(ti("Güncellemeden önce bekleyen kayıtların sunucuya gönderilmesini bekleyin.")); }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                later = ui.button(ti("Daha sonra")).clicked();
                ui.add_enabled_ui(!pending, |ui| { install = primary(ui, ti("Şimdi güncelle")); });
            });
        });
        if later || response.should_close() { self.ext.github_prompt = false; }
        if install { self.install_github_release(release); }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::Config;

    #[test]
    fn existing_installations_check_at_startup_and_remember_opt_out() {
        let mut config: Config = serde_json::from_str(r#"{"mode":"server"}"#).unwrap();
        assert!(!config.github_auto_check_disabled);
        config.github_auto_check_disabled = true;
        let saved = serde_json::to_string(&config).unwrap();
        let loaded: Config = serde_json::from_str(&saved).unwrap();
        assert!(loaded.github_auto_check_disabled);
    }
}
