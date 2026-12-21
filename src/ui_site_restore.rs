use crate::{
    app::*,
    i18n_ui::ti,
    ui_ext::{jf, ji, js, panel_box},
};
use eframe::egui::{self, vec2, Ui};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};
#[derive(Default)]
pub struct RestoreUi {
    pub rows: Vec<Value>,
    pub selected: BTreeSet<i64>,
    pub check_busy: bool,
    pub job: Option<String>,
    pub polling: bool,
    pub next_poll: Option<Instant>,
    pub status: Option<Value>,
    pub message: String,
    pub query: String,
    pub results_open: bool,
}
impl App {
    fn check_site_portfolios(&mut self) {
        if self.site_restore.check_busy || self.site_restore.job.is_some() {
            return;
        }
        self.site_restore.check_busy = true;
        self.site_restore.message = "Site portföyleri okunuyor…".into();
        self.bg(|api|api.get::<Value>("/api/web/reconcile/check"),|app,result|{
   app.site_restore.check_busy=false;
   match result {Ok(v)=>{app.site_restore.rows=v["rows"].as_array().cloned().unwrap_or_default();app.site_restore.selected.clear();app.site_restore.results_open=true;app.site_restore.status=None;app.site_restore.message=format!("Sitede {} portföy · Yerel kayıtlarla karşılaştırıldı. Ortak site veritabanı bir kez okunur.",v["remote_count"]);},Err(e)=>app.site_restore.message=e}
  });
    }
    pub fn ui_site_restore(&mut self, ui: &mut Ui) {
        if !self.me.is_admin() {
            return;
        }
        if let Some(job) = self.site_restore.job.clone() {
            if !self.site_restore.polling
                && self
                    .site_restore
                    .next_poll
                    .is_none_or(|t| Instant::now() >= t)
            {
                self.site_restore.polling = true;
                self.site_restore.next_poll = Some(Instant::now() + Duration::from_secs(1));
                self.bg(move|api|api.get::<Value>(&format!("/api/web/reconcile/job/{job}")),|app,result|{
     app.site_restore.polling=false;
     match result {Ok(v)=>{if v["done"]==true{app.site_restore.job=None;if v["errors"].as_array().is_some_and(Vec::is_empty){app.site_restore.results_open=false;app.site_restore.selected.clear();}app.site_restore.message=format!("Aktarım tamamlandı: {} yeni · {} zaten kayıtlı · {} hata. Kayıtlar Taslak olarak alındı.",v["created"],v["skipped"],v["errors"].as_array().map_or(0,Vec::len));app.load_portfolios();app.load_dashboard();}app.site_restore.status=Some(v);},Err(e)=>{app.site_restore.message=format!("Durum okunamadı; aktarım sunucuda devam ediyor olabilir. {e}");}}
    });
            }
        }
        let mut check = false;
        let mut import = false;
        panel_box(ui,ti("Repo / site portföy kontrolü"),ti("sahibindenfethiye.com.tr ve cfgayrimenkul.com ortak site kayıtlarını kullanır. Kontrol salt okunurdur; yalnızca seçtikleriniz içeri alınır."),|ui|{
   ui.horizontal_wrapped(|ui|{
    check=ui.add_enabled(!self.site_restore.check_busy&&self.site_restore.job.is_none(),egui::Button::new(ti("Siteyi kontrol et ve karşılaştır"))).clicked();
    if self.ext.github_busy{ui.spinner();ui.label(ti("Açılış güncelleme kontrolü sürüyor…"));}
    if let Some(r)=self.ext.github_release.clone(){if crate::updater::is_newer(r.version(),crate::updater::current_version()) {if ui.button(format!("Yeni program sürümü v{} · İncele",r.version())).clicked(){self.ext.github_prompt=true;}}}
   });
   if !self.ext.github_error && !self.ext.github_message.is_empty(){ui.small(format!("Güncelleme: {}",self.ext.github_message));}
   if !self.site_restore.message.is_empty(){ui.label(&self.site_restore.message);}
   if self.site_restore.check_busy||self.site_restore.job.is_some(){ui.spinner();}
   if let Some(status)=&self.site_restore.status{
    ui.label(format!("İşlenen: {} / {}",status["processed"],status["total"]));
    if let Some(errors)=status["errors"].as_array(){if !errors.is_empty(){egui::CollapsingHeader::new(format!("Aktarım hataları ({})",errors.len())).show(ui,|ui|{egui::ScrollArea::vertical().id_salt("site-restore-errors").max_height(100.).show(ui,|ui|{for e in errors{ui.colored_label(crate::theme::accent(),e.as_str().unwrap_or("Aktarım hatası"));}});});}}
   }
   if self.site_restore.rows.is_empty(){return;}
   let toggle=if self.site_restore.results_open {"Sonuç listesini gizle"}else{"Sonuç listesini göster"};
   if ui.button(format!("{} ({})",ti(toggle),self.site_restore.rows.len())).clicked(){self.site_restore.results_open=!self.site_restore.results_open;}
   if !self.site_restore.results_open{return;}
   ui.label(ti("Mevcut yerel portföylerin üzerine yazılmaz. Açıklamalar ve sitedeki fotoğraflar birlikte alınır; bir fotoğraf eksikse o portföy kaydedilmez. Siteye gönderilmemiş özel CRM kayıtları burada bulunmaz."));
   ui.horizontal_wrapped(|ui|{
    ui.label(ti("Başlık / mahalle / durum ara"));ui.text_edit_singleline(&mut self.site_restore.query);
    if ui.button(ti("Listelenenlerin hepsini seç")).clicked(){for row in &self.site_restore.rows{if row["local_only"]!=true&&crate::site_restore::fold(&format!("{} {} {} {}",js(row,"title"),js(row,"district"),js(row,"neighborhood"),js(row,"state"))).contains(&crate::site_restore::fold(&self.site_restore.query)){self.site_restore.selected.insert(ji(row,"id"));}}}
    if ui.button(ti("Seçimi temizle")).clicked(){self.site_restore.selected.clear();}
   });
   ui.horizontal_wrapped(|ui|{ui.label(format!("{} portföy seçili",self.site_restore.selected.len()));import=ui.add_enabled(!self.site_restore.selected.is_empty()&&!self.site_restore.check_busy&&self.site_restore.job.is_none(),egui::Button::new(ti("Seçilenleri açıklama ve fotoğraflarıyla içeri aktar"))).clicked();});
   recovery_rows(ui,|ui|{
    let query=crate::site_restore::fold(&self.site_restore.query);
    for row in self.site_restore.rows.clone(){
     if !crate::site_restore::fold(&format!("{} {} {} {}",js(&row,"title"),js(&row,"district"),js(&row,"neighborhood"),js(&row,"state"))).contains(&query){continue;}
     let id=ji(&row,"id");let local=row["local_only"]==true;
     ui.push_id((local,id),|ui|{ui.group(|ui|{
      ui.horizontal_top(|ui|{
       let mut selected=self.site_restore.selected.contains(&id)&&!local;
       if ui.add_enabled(!local&&self.site_restore.job.is_none(),egui::Checkbox::new(&mut selected,"")).changed(){if selected{self.site_restore.selected.insert(id);}else{self.site_restore.selected.remove(&id);}}
       let texture=if local {row["local_cover"].as_i64().and_then(|id|self.tex(TexKey::Thumb(id)))}else{row["cover"].as_i64().and_then(|n|self.tex(TexKey::SiteCover(id,n)))};
       if let Some(texture)=texture {ui.add(egui::Image::new((texture.id(),texture.size_vec2())).fit_to_exact_size(vec2(110.,74.)));}else{ui.allocate_ui(vec2(110.,74.),|ui|{ui.label(ti("Kapak yok / yükleniyor"));});}
       ui.vertical(|ui|{ui.strong(js(&row,"title"));ui.label(format!("{} · {} · {} {} · {} fotoğraf",js(&row,"district"),js(&row,"neighborhood"),crate::ui_ext::num_tr(jf(&row,"price")),js(&row,"currency"),ji(&row,"photos")));ui.colored_label(crate::theme::accent(),js(&row,"state"));if let Some(matches)=row["matches"].as_array(){for m in matches{ui.small(format!("Yerel P-{:05} · {}",ji(m,"id"),js(m,"title")));}}egui::CollapsingHeader::new(ti("Açıklama")).show(ui,|ui|{ui.label(js(&row,"description"));});});
      });
     });});
    }
   });
  });
        if check {
            self.check_site_portfolios();
        }
        if import {
            let selected: Vec<Value> = self
                .site_restore
                .rows
                .iter()
                .filter(|v| {
                    v["local_only"] != true && self.site_restore.selected.contains(&ji(v, "id"))
                })
                .map(|v| json!({"id":v["id"],"fingerprint":v["fingerprint"]}))
                .collect();
            self.site_restore.check_busy = true;
            self.site_restore.status = None;
            self.bg(
                move |api| api.post("/api/web/reconcile/import", &json!({"selected":selected})),
                |app, result| {
                    app.site_restore.check_busy = false;
                    match result {
                        Ok(v) => {
                            app.site_restore.job = v["job"].as_str().map(str::to_owned);
                            app.site_restore.next_poll = None;
                            app.site_restore.message = "Seçilen portföyler indiriliyor…".into();
                        }
                        Err(e) => app.site_restore.message = e,
                    }
                },
            );
        }
    }
}

// The page owns dashboard scrolling. Only the comparison cards get a bounded viewport.
fn recovery_rows<R>(
    ui: &mut Ui,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::scroll_area::ScrollAreaOutput<R> {
    let height = (ui.ctx().screen_rect().height() * 0.30).clamp(140.0, 280.0);
    egui::ScrollArea::vertical()
        .id_salt("site-restore-rows")
        .max_height(height)
        .auto_shrink([false, true])
        .show(ui, add)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_comparison_leaves_dashboard_in_page_scroll() {
        for height in [600.0, 800.0, 1080.0] {
            let ctx = egui::Context::default();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(1000.0, height),
                )),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let page = egui::ScrollArea::vertical().show(ui, |ui| {
                        let cards = recovery_rows(ui, |ui| {
                            for _ in 0..24 {
                                ui.allocate_space(vec2(600.0, 110.0));
                            }
                        });
                        assert!(cards.inner_rect.height() <= (height * 0.30).min(280.0) + 1.0);
                        assert!(cards.content_size.y > 2400.0);
                        let dashboard = ui.vertical(|ui| {
                            ui.label("Panel istatistikleri");
                            ui.allocate_space(vec2(600.0, 900.0));
                        });
                        assert!(dashboard.response.rect.height() >= 900.0);
                    });
                    assert!(
                        page.content_size.y > page.inner_rect.height() + 100.0,
                        "dashboard must remain reachable through page scrolling"
                    );
                });
            });
        }
    }
}
