//! NASA/ESA video sahneleri ve yalnızca bellekte tutulan ekran üzerinde yağmur.
mod media;
mod rain;
mod space;

use crate::app::{App, Stage, View};
use crate::i18n_ui::ti;
use eframe::egui::{self, pos2, Color32, FontId, Rect};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub const EFFECTS: [&str; 5] = [
    "Hubble · Jüpiter",
    "Hubble · Baloncuk Bulutsusu",
    "Işık parçacıkları",
    "Güneş sistemi",
    "Ekranda yağmur",
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub enabled: bool,
    pub delay_seconds: u64,
    pub effect: u8,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            enabled: true,
            delay_seconds: 10,
            effect: 0,
        }
    }
}

impl Preferences {
    pub fn delay(&self) -> Duration {
        Duration::from_secs(match self.delay_seconds {
            5 | 10 | 15 | 30 => self.delay_seconds,
            _ => 10,
        })
    }
}

#[derive(Clone, Debug)]
struct CaptureTicket(u64);
struct PendingCapture {
    ticket: u64,
    at: Instant,
}

pub struct State {
    pub active: bool,
    last_input: Instant,
    started: Instant,
    generation: u64,
    pending: Option<PendingCapture>,
    snapshot: Option<egui::TextureHandle>,
    capture_error: Option<String>,
    media: media::Media,
    rain: rain::Rain,
}
impl Default for State {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            active: false,
            last_input: now,
            started: now,
            generation: 0,
            pending: None,
            snapshot: None,
            capture_error: None,
            media: Default::default(),
            rain: Default::default(),
        }
    }
}
impl State {
    pub fn wake(&mut self, now: Instant) {
        self.last_input = now;
        self.active = false;
        self.generation = self.generation.wrapping_add(1);
        self.pending = None;
        self.snapshot = None;
        self.rain.reset();
    }
    pub fn input(&mut self, raw: &mut egui::RawInput) {
        let activity = raw.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::PointerMoved(_)
                    | egui::Event::MouseMoved(_)
                    | egui::Event::PointerButton { .. }
                    | egui::Event::MouseWheel { .. }
                    | egui::Event::Key { .. }
                    | egui::Event::Text(_)
                    | egui::Event::Paste(_)
                    | egui::Event::Cut
                    | egui::Event::Touch { .. }
                    | egui::Event::WindowFocused(true)
            )
        });
        if activity {
            let was_active = self.active;
            self.wake(Instant::now());
            self.capture_error = None;
            if was_active {
                raw.events.clear();
            }
        }
    }
    pub fn capture_events(&mut self, ctx: &egui::Context, events: &[egui::Event]) {
        for event in events {
            let egui::Event::Screenshot {
                user_data, image, ..
            } = event
            else {
                continue;
            };
            let Some(ticket) = user_data
                .data
                .as_ref()
                .and_then(|d| d.downcast_ref::<CaptureTicket>())
            else {
                continue;
            };
            if self.pending.as_ref().is_none_or(|p| p.ticket != ticket.0) {
                continue;
            }
            if image.size[0] == 0 || image.size[1] == 0 || image.pixels.len() > 16 * 1024 * 1024 {
                continue;
            }
            self.snapshot = Some(ctx.load_texture(
                "idle-last-screen",
                image.as_ref().clone(),
                egui::TextureOptions::LINEAR,
            ));
            self.pending = None;
            self.active = true;
            self.started = Instant::now();
            self.rain.reset();
        }
    }
    pub fn update(&mut self, now: Instant, preferences: &Preferences, eligible: bool) -> bool {
        if !preferences.enabled || !eligible {
            self.wake(now);
            return false;
        }
        if !self.active && now.duration_since(self.last_input) >= preferences.delay() {
            self.active = true;
            self.started = now;
        }
        self.active
    }
    fn prepare_rain(&mut self, ctx: &egui::Context, effect: u8) {
        if effect != 4 {
            self.pending = None;
            self.snapshot = None;
            return;
        }
        if self.active && self.snapshot.is_none() {
            self.active = false;
            if self.pending.is_none() && self.capture_error.is_none() {
                self.generation = self.generation.wrapping_add(1);
                self.pending = Some(PendingCapture {
                    ticket: self.generation,
                    at: Instant::now(),
                });
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::new(
                    CaptureTicket(self.generation),
                )));
                ctx.request_repaint();
            }
        }
        if let Some(pending) = &self.pending {
            self.active = false;
            if pending.at.elapsed() > Duration::from_secs(2) {
                self.pending = None;
                self.capture_error =
                    Some(ti("Ekran görüntüsü alınamadı. Yağmur efektini yeniden deneyin.").into());
                self.last_input = Instant::now();
            } else {
                ctx.request_repaint_after(Duration::from_millis(16));
            }
        }
    }
}

fn cover_uv(rect: Rect, aspect: f32) -> Rect {
    let target = rect.width() / rect.height().max(1.0);
    if target > aspect {
        let height = aspect / target;
        Rect::from_min_max(
            pos2(0.0, (1.0 - height) / 2.0),
            pos2(1.0, (1.0 + height) / 2.0),
        )
    } else {
        let width = target / aspect;
        Rect::from_min_max(
            pos2((1.0 - width) / 2.0, 0.0),
            pos2((1.0 + width) / 2.0, 1.0),
        )
    }
}
fn caption(p: &egui::Painter, rect: Rect, effect: u8) {
    let margin = 28.0;
    if effect == 4 {
        let message = ti("Devam etmek için fareyi hareket ettirin veya bir tuşa basın.");
        let galley = p.layout_no_wrap(
            message.into(),
            FontId::proportional(12.0),
            Color32::from_gray(230),
        );
        let point = pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.bottom() - 30.0,
        );
        p.rect_filled(
            Rect::from_min_size(
                point - egui::vec2(10.0, 5.0),
                galley.size() + egui::vec2(20.0, 10.0),
            ),
            6.0,
            Color32::from_black_alpha(110),
        );
        p.galley(point, galley, Color32::WHITE);
        return;
    }
    p.text(
        rect.left_top() + egui::vec2(margin, margin),
        egui::Align2::LEFT_TOP,
        ti(EFFECTS[effect.min(4) as usize]),
        FontId::proportional(20.0),
        Color32::from_gray(235),
    );
    p.text(
        rect.right_top() + egui::vec2(-margin, margin),
        egui::Align2::RIGHT_TOP,
        chrono::Local::now().format("%H:%M").to_string(),
        FontId::proportional(32.0),
        Color32::from_gray(235),
    );
    let credit = match effect {
        0 => format!("NASA/ESA Hubble — {}", media::JUPITER_CREDIT),
        1 => "ESA/Hubble · esahubble.org/videos/heic1608c/ · CC BY 4.0 (creativecommons.org/licenses/by/4.0/) · Sessiz kesit; yeniden boyutlandırılmış, ileri/geri döngü."
            .into(),
        3 => format!(
            "{} · {}. {}",
            ti("Boyutlar, mesafeler ve hızlar temsilidir"),
            media::PHOTO_CREDIT,
            media::JUPITER_CREDIT
        ),
        _ => String::new(),
    };
    if !credit.is_empty() {
        let text = p.layout(
            credit,
            FontId::proportional(9.0),
            Color32::from_gray(175),
            rect.width() - margin * 2.0,
        );
        let y = rect.bottom() - text.size().y - 42.0;
        p.rect_filled(
            Rect::from_min_max(pos2(rect.left(), y - 10.0), rect.right_bottom()),
            0.0,
            Color32::from_black_alpha(150),
        );
        p.galley(pos2(rect.left() + margin, y), text, Color32::from_gray(175));
    }
    p.text(
        pos2(rect.center().x, rect.bottom() - 18.0),
        egui::Align2::CENTER_CENTER,
        ti("Devam etmek için fareyi hareket ettirin veya bir tuşa basın."),
        FontId::proportional(12.0),
        Color32::from_gray(195),
    );
}
fn scene(
    p: &egui::Painter,
    rect: Rect,
    effect: u8,
    time: f32,
    media: &mut media::Media,
    rain: &mut rain::Rain,
    snapshot: Option<egui::TextureId>,
) -> Result<(), String> {
    let effect = effect.min(4);
    match effect {
        0 | 1 => {
            let (texture, aspect) = media.video(p.ctx(), effect, time)?;
            p.image(texture, rect, cover_uv(rect, aspect), Color32::WHITE);
        }
        2 => space::particles(p, rect, time),
        3 => space::solar_system(p, rect, time, media)?,
        _ => {
            if let Some(texture) = snapshot {
                rain.draw(p, rect, texture, time);
            } else {
                p.rect_filled(rect, 0.0, Color32::from_rgb(15, 23, 35));
            }
        }
    }
    caption(p, rect, effect);
    Ok(())
}

/// Headless çizim testleri aynı sahne kodunu kullanır.
#[cfg(test)]
pub fn paint(p: &egui::Painter, rect: Rect, effect: u8, time: f32) {
    scene(
        p,
        rect,
        effect,
        time,
        &mut media::Media::default(),
        &mut rain::Rain::default(),
        None,
    )
    .unwrap();
}

impl App {
    pub fn idle_section(&mut self, ui: &mut egui::Ui) {
        let mut preferences = self.cfg.idle.clone();
        let mut preview = false;
        crate::ui_settings::section(ui,ti("Bekleme efektleri"),ti("İşlem yapılmadığında görsel efekt gösterilir. Fare veya klavye hareketiyle hemen kapanır."),|ui| {
            ui.checkbox(&mut preferences.enabled,ti("Bekleme efektlerini etkinleştir"));
            ui.horizontal_wrapped(|ui| {
                ui.label(ti("Bekleme süresi:"));
                for seconds in [5,10,15,30] {ui.selectable_value(&mut preferences.delay_seconds,seconds,format!("{seconds} sn"));}
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(ti("Efekt:"));
                for (i,name) in EFFECTS.iter().enumerate() {ui.selectable_value(&mut preferences.effect,i as u8,ti(name));}
            });
            preview=ui.add_enabled(preferences.enabled,egui::Button::new(ti("Efekti şimdi dene"))).clicked();
            if let Some(error)=&self.idle.capture_error {ui.colored_label(Color32::from_rgb(210,80,65),error);}
            ui.label(ti("Hubble videoları çevrimdışı oynatılır. Yağmur için son ekran yalnızca bellekte tutulur."));
        });
        if preferences != self.cfg.idle {
            self.cfg.idle = preferences;
            self.cfg.save();
            self.idle.wake(Instant::now());
        }
        if preview {
            self.idle.capture_error = None;
            self.idle.active = true;
            self.idle.started = Instant::now();
            self.idle.prepare_rain(ui.ctx(), self.cfg.idle.effect);
        }
    }
    pub fn update_idle(&mut self, ctx: &egui::Context) {
        let doing_work = self.busy > usize::from(self.polling)
            || self.test_busy
            || self.ext.upd_busy
            || self.ext.github_busy
            || self.form.saving
            || self.exporting
            || self.flush_busy;
        let eligible = self.stage == Stage::Main
            && self.view != View::Form
            && !doing_work
            && !self.ext.github_prompt
            && self.update_notice.is_none()
            && !self.close_ask
            && !self.confirm_delete
            && ctx.input(|i| i.raw.focused && !i.pointer.any_down() && i.keys_down.is_empty())
            && !ctx.wants_keyboard_input();
        self.idle.update(Instant::now(), &self.cfg.idle, eligible);
        self.idle.prepare_rain(ctx, self.cfg.idle.effect);
    }
    pub fn paint_idle(&mut self, ctx: &egui::Context) {
        let effect = self.cfg.idle.effect;
        let time = self.idle.started.elapsed().as_secs_f32();
        let snapshot = self.idle.snapshot.as_ref().map(|texture| texture.id());
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                if let Err(error) = scene(
                    ui.painter(),
                    ui.max_rect(),
                    effect,
                    time,
                    &mut self.idle.media,
                    &mut self.idle.rain,
                    snapshot,
                ) {
                    ui.label(error);
                }
            });
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Pos2;

    #[test]
    fn starts_only_after_selected_delay_and_never_during_work() {
        for seconds in [5, 10, 15, 30] {
            let mut state = State::default();
            let start = state.last_input;
            let preferences = Preferences {
                delay_seconds: seconds,
                ..Default::default()
            };
            assert!(!state.update(start + Duration::from_secs(seconds - 1), &preferences, true));
            assert!(state.update(start + Duration::from_secs(seconds), &preferences, true));
            assert!(!state.update(
                start + Duration::from_secs(seconds + 1),
                &preferences,
                false
            ));
            assert!(!state.update(start + Duration::from_secs(seconds + 2), &preferences, true));
        }
        assert_eq!(Preferences::default().delay_seconds, 10);
    }

    #[test]
    fn waking_click_is_consumed_and_disabled_mode_stays_off() {
        let mut state = State::default();
        state.active = true;
        let mut raw = egui::RawInput::default();
        raw.events.push(egui::Event::PointerButton {
            pos: Pos2::ZERO,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        });
        state.input(&mut raw);
        assert!(!state.active && raw.events.is_empty());
        assert!(!state.update(
            Instant::now() + Duration::from_secs(60),
            &Preferences {
                enabled: false,
                ..Default::default()
            },
            true
        ));
    }

    #[test]
    fn all_five_effects_render_without_changing_preferences() {
        let context = egui::Context::default();
        for effect in 0..5 {
            let output = context.run(Default::default(), |ctx| {
                egui::CentralPanel::default()
                    .show(ctx, |ui| paint(ui.painter(), ui.max_rect(), effect, 1.0));
            });
            assert!(!output.shapes.is_empty());
        }
    }
    #[test]
    fn stale_capture_is_ignored_and_screen_texture_is_released_on_wake() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        state.pending = Some(PendingCapture {
            ticket: 7,
            at: Instant::now(),
        });
        let image =
            std::sync::Arc::new(egui::ColorImage::new([4, 4], Color32::from_rgb(20, 40, 60)));
        let event = |ticket| egui::Event::Screenshot {
            viewport_id: egui::ViewportId::ROOT,
            user_data: egui::UserData::new(CaptureTicket(ticket)),
            image: image.clone(),
        };
        state.capture_events(&ctx, &[event(6)]);
        assert!(state.snapshot.is_none());
        state.capture_events(&ctx, &[event(7)]);
        assert!(state.active && state.snapshot.is_some());
        state.wake(Instant::now());
        assert!(state.snapshot.is_none() && state.pending.is_none());
        state.capture_events(&ctx, &[event(7)]);
        assert!(!state.active && state.snapshot.is_none());
    }
    #[test]
    fn a_capture_reply_never_wakes_the_app_by_itself() {
        let mut state = State::default();
        let now = state.last_input;
        let mut raw = egui::RawInput::default();
        raw.events.push(egui::Event::Screenshot {
            viewport_id: egui::ViewportId::ROOT,
            user_data: Default::default(),
            image: std::sync::Arc::new(egui::ColorImage::new([1, 1], Color32::WHITE)),
        });
        state.input(&mut raw);
        assert_eq!(state.last_input, now);
    }
}

#[cfg(test)]
mod renderer_preview {
    use super::*;
    #[derive(Clone, Debug)]
    struct SavePreview(u8);
    struct Preview {
        state: State,
        effect: u8,
        started: Instant,
        save_requested: bool,
        saved: bool,
        directory: std::path::PathBuf,
    }
    impl eframe::App for Preview {
        fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
            self.state.capture_events(ctx, &raw.events);
            for event in &raw.events {
                if let egui::Event::Screenshot {
                    user_data, image, ..
                } = event
                {
                    if let Some(ticket) = user_data
                        .data
                        .as_ref()
                        .and_then(|d| d.downcast_ref::<SavePreview>())
                    {
                        let bytes: Vec<u8> = image
                            .pixels
                            .iter()
                            .flat_map(|pixel| pixel.to_array())
                            .collect();
                        image::RgbaImage::from_raw(
                            image.size[0] as u32,
                            image.size[1] as u32,
                            bytes,
                        )
                        .unwrap()
                        .save(self.directory.join(format!("effect-{}.png", ticket.0)))
                        .unwrap();
                        self.saved = true;
                    }
                }
            }
        }
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            if self.saved {
                self.effect += 1;
                self.started = Instant::now();
                self.save_requested = false;
                self.saved = false;
                self.state.wake(Instant::now());
            }
            if self.effect >= 5 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
            let elapsed = self.started.elapsed().as_secs_f32();
            if self.effect == 4 && self.state.snapshot.is_none() {
                egui::TopBottomPanel::top("sample-header").show(ctx, |ui| {
                    ui.heading("Emlak Ofis — örnek portföy ekranı");
                });
                egui::SidePanel::left("sample-sidebar").show(ctx, |ui| {
                    for name in ["Panel", "Portföyler", "Harita", "Alıcılar", "Ayarlar"] {
                        ui.label(name);
                        ui.add_space(14.0);
                    }
                });
                egui::CentralPanel::default().show(ctx,|ui| {
                    ui.heading("Portföyler · Yerel görsel test");ui.add_space(20.0);
                    egui::Grid::new("sample-table").striped(true).spacing([35.0,18.0]).show(ui,|ui| {
                        for title in ["İlan","Mahalle","Tür","Fiyat"] {ui.strong(title);}ui.end_row();
                        for i in 0..12 {ui.label(format!("Örnek portföy {}",i+1));ui.label(if i%2==0 {"Patlangıç"} else {"Güneşli"});ui.label(if i%2==0 {"Daire"} else {"Arsa"});ui.label(format!("{} TL",2_000_000+i*175_000));ui.end_row();}
                    });
                    ui.add_space(30.0);ui.label("Bu ekran yalnızca test verisidir. Yağmur için ekran yakalama olayı gerçek görüntüleyicide sınanır.");
                });
                self.state.active = true;
                self.state.prepare_rain(ctx, 4);
            } else {
                let time = if self.effect == 4 {
                    self.state.started.elapsed().as_secs_f32()
                } else {
                    elapsed
                };
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        scene(
                            ui.painter(),
                            ui.max_rect(),
                            self.effect,
                            time,
                            &mut self.state.media,
                            &mut self.state.rain,
                            self.state.snapshot.as_ref().map(|t| t.id()),
                        )
                        .unwrap();
                    });
                let ready = if self.effect == 4 {
                    self.state.started.elapsed() > Duration::from_secs(9)
                } else {
                    elapsed > 2.0
                };
                if ready && !self.save_requested {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::new(
                        SavePreview(self.effect),
                    )));
                    self.save_requested = true;
                }
            }
            assert!(
                elapsed < 35.0,
                "Görsel test ekran yakalama yanıtını alamadı"
            );
            ctx.request_repaint_after(Duration::from_millis(33));
        }
    }
    #[test]
    #[ignore = "Gerçek grafik görüntüleyici ve geçici çıktı klasörü gerektirir"]
    fn export_five_native_renderer_previews() {
        let directory = std::path::PathBuf::from(
            std::env::var("EMLAK_IDLE_PREVIEW_DIR").expect("Geçici önizleme klasörü"),
        );
        assert!(directory.starts_with(std::env::temp_dir()));
        std::fs::create_dir_all(&directory).unwrap();
        let options = eframe::NativeOptions {
            event_loop_builder: Some(Box::new(|builder| {
                #[cfg(target_os = "linux")]
                {
                    use winit::platform::x11::EventLoopBuilderExtX11;
                    builder.with_any_thread(true);
                }
                #[cfg(target_os = "windows")]
                {
                    use winit::platform::windows::EventLoopBuilderExtWindows;
                    builder.with_any_thread(true);
                }
            })),
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1280.0, 800.0])
                .with_title("Emlak Ofis — geçici görsel test"),
            ..Default::default()
        };
        eframe::run_native(
            "Emlak Ofis — geçici görsel test",
            options,
            Box::new(move |_| {
                Ok(Box::new(Preview {
                    state: State::default(),
                    effect: 0,
                    started: Instant::now(),
                    save_requested: false,
                    saved: false,
                    directory,
                }))
            }),
        )
        .unwrap();
    }
}
