//! Kullanıcı girişini ve iş durumunu izleyen, veri değiştirmeyen bekleme görselleri.
use crate::app::{App, Stage, View};
use crate::i18n_ui::ti;
use eframe::egui::{self, pos2, vec2, Color32, FontId, Pos2, Rect, Stroke};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub const EFFECTS: [&str; 5] = ["Yıldız tarlası", "Renkli dalgalar", "Işık parçacıkları", "Yörüngeler", "Aurora"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub enabled: bool,
    pub delay_seconds: u64,
    pub effect: u8,
}

impl Default for Preferences {
    fn default() -> Self { Self { enabled: true, delay_seconds: 10, effect: 0 } }
}

impl Preferences {
    pub fn delay(&self) -> Duration {
        Duration::from_secs(match self.delay_seconds { 5 | 10 | 15 | 30 => self.delay_seconds, _ => 10 })
    }
}

pub struct State {
    pub active: bool,
    last_input: Instant,
    started: Instant,
}

impl Default for State {
    fn default() -> Self {
        let now = Instant::now();
        Self { active: false, last_input: now, started: now }
    }
}

impl State {
    pub fn wake(&mut self, now: Instant) { self.last_input = now; self.active = false; }

    pub fn input(&mut self, raw: &mut egui::RawInput) {
        let activity = raw.events.iter().any(|event| matches!(event,
            egui::Event::PointerMoved(_) | egui::Event::MouseMoved(_) |
            egui::Event::PointerButton { .. } | egui::Event::MouseWheel { .. } |
            egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Paste(_) |
            egui::Event::Cut | egui::Event::Touch { .. } | egui::Event::WindowFocused(true)
        ));
        if activity {
            let was_active = self.active;
            self.wake(Instant::now());
            // Uyandıran tıklama/tuş alttaki Kaydet/Sil gibi düğmelere iletilmez.
            if was_active { raw.events.clear(); }
        }
    }

    pub fn update(&mut self, now: Instant, preferences: &Preferences, eligible: bool) -> bool {
        if !preferences.enabled || !eligible { self.wake(now); return false; }
        if !self.active && now.duration_since(self.last_input) >= preferences.delay() {
            self.active = true;
            self.started = now;
        }
        self.active
    }
}

fn color(index: usize, alpha: u8) -> Color32 {
    let c = [(76, 201, 240), (131, 102, 255), (67, 224, 178), (255, 194, 79), (247, 119, 181)][index % 5];
    Color32::from_rgba_unmultiplied(c.0, c.1, c.2, alpha)
}

/// Test ve önizlemelerde aynı çizim kullanılır. Bütün koordinatlar pencereye göredir.
pub fn paint(p: &egui::Painter, rect: Rect, effect: u8, time: f32) {
    p.rect_filled(rect, 0.0, Color32::from_rgb(7, 13, 30));
    let w = rect.width(); let h = rect.height(); let center = rect.center();
    match effect.min(4) {
        0 => {
            for i in 0..140 {
                let f = i as f32;
                let x = ((f * 0.618034 + time * (0.006 + (i % 4) as f32 * 0.003)).fract()) * w;
                let y = ((f * 0.414214 + time * 0.008).fract()) * h;
                let brightness = (150.0 + 90.0 * (time * 0.8 + f).sin()).clamp(50.0, 240.0) as u8;
                p.circle_filled(rect.min + vec2(x, y), 0.8 + (i % 3) as f32 * 0.7, color(i, brightness));
            }
        }
        1 => {
            for band in 0..8 {
                let f = band as f32;
                let points: Vec<Pos2> = (0..90).map(|x| {
                    let u = x as f32 / 89.0;
                    pos2(rect.left() + u * w, center.y + (u * 7.0 + time * 0.45 + f * 0.4).sin() * h * 0.14 + (f - 3.5) * 18.0)
                }).collect();
                p.add(egui::Shape::line(points, Stroke::new(2.5_f32, color(band, 160))));
            }
        }
        2 => {
            let mut previous = Vec::new();
            for i in 0..70 {
                let f = i as f32;
                let point = rect.min + vec2((f * 0.618034 + (time * 0.07 + f).sin() * 0.04).fract().abs() * w,
                    (f * 0.381966 + (time * 0.05 + f * 0.8).cos() * 0.06).fract().abs() * h);
                for other in previous.iter().rev().take(10) {
                    if point.distance(*other) < 110.0 { p.line_segment([point, *other], Stroke::new(0.8_f32, color(i, 50))); }
                }
                p.circle_filled(point, 2.8, color(i, 210));
                previous.push(point);
            }
        }
        3 => {
            let radius = w.min(h) * 0.30;
            for i in 0..5 {
                let f = i as f32;
                let points: Vec<Pos2> = (0..=100).map(|n| {
                    let a = n as f32 * std::f32::consts::TAU / 100.0;
                    center + egui::emath::Rot2::from_angle(f * 0.6 + time * 0.035) * vec2(a.cos() * radius * (0.65 + f * 0.1), a.sin() * radius * 0.34)
                }).collect();
                p.add(egui::Shape::line(points, Stroke::new(1.3_f32, color(i, 100))));
                let a = time * (0.3 + f * 0.08);
                let offset = egui::emath::Rot2::from_angle(f * 0.6 + time * 0.035) * vec2(a.cos() * radius * (0.65 + f * 0.1), a.sin() * radius * 0.34);
                p.circle_filled(center + offset, 5.0 + f, color(i, 240));
            }
            p.circle_filled(center, 8.0 + time.sin() * 1.5, color(3, 230));
        }
        _ => {
            for ribbon in 0..6 {
                for n in 0..64 {
                    let u = n as f32 / 63.0;
                    let f = ribbon as f32;
                    let y = center.y + (u * 5.0 + time * 0.24 + f * 0.8).sin() * h * 0.13 + (f - 2.5) * 16.0;
                    let a = pos2(rect.left() + u * w, y);
                    p.line_segment([a - vec2(0.0, 45.0), a + vec2(0.0, 45.0)], Stroke::new(w / 60.0, color(ribbon, 12)));
                }
            }
        }
    }
    let now = chrono::Local::now().format("%H:%M").to_string();
    p.text(pos2(center.x, rect.top() + h * 0.17), egui::Align2::CENTER_CENTER, now, FontId::proportional(46.0), Color32::from_gray(230));
    p.text(pos2(center.x, rect.bottom() - 68.0), egui::Align2::CENTER_CENTER, "Emlak Ofis", FontId::proportional(24.0), Color32::from_gray(215));
    p.text(pos2(center.x, rect.bottom() - 36.0), egui::Align2::CENTER_CENTER, ti("Devam etmek için fareyi hareket ettirin veya bir tuşa basın."), FontId::proportional(14.0), Color32::from_gray(165));
}

impl App {
    pub fn idle_section(&mut self, ui: &mut egui::Ui) {
        let mut preferences = self.cfg.idle.clone();
        let mut preview = false;
        crate::ui_settings::section(ui, ti("Bekleme efektleri"), ti("İşlem yapılmadığında görsel efekt gösterilir. Fare veya klavye hareketiyle hemen kapanır."), |ui| {
            ui.checkbox(&mut preferences.enabled, ti("Bekleme efektlerini etkinleştir"));
            ui.horizontal_wrapped(|ui| {
                ui.label(ti("Bekleme süresi:"));
                for seconds in [5, 10, 15, 30] { ui.selectable_value(&mut preferences.delay_seconds, seconds, format!("{seconds} sn")); }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(ti("Efekt:"));
                for (i, name) in EFFECTS.iter().enumerate() { ui.selectable_value(&mut preferences.effect, i as u8, ti(name)); }
            });
            preview = ui.add_enabled(preferences.enabled, egui::Button::new(ti("Efekti şimdi dene"))).clicked();
        });
        if preferences != self.cfg.idle {
            self.cfg.idle = preferences;
            self.cfg.save();
            self.idle.wake(Instant::now());
        }
        if preview { self.idle.active = true; self.idle.started = Instant::now(); }
    }

    pub fn update_idle(&mut self, ctx: &egui::Context) {
        let doing_work = self.busy > usize::from(self.polling) || self.test_busy || self.ext.upd_busy || self.form.saving || self.exporting || self.flush_busy;
        let eligible = self.stage == Stage::Main && self.view != View::Form && !doing_work
            && !self.ext.github_prompt && self.update_notice.is_none() && !self.close_ask && !self.confirm_delete
            && ctx.input(|i| i.raw.focused && !i.pointer.any_down() && i.keys_down.is_empty())
            && !ctx.wants_keyboard_input();
        self.idle.update(Instant::now(), &self.cfg.idle, eligible);
    }

    pub fn paint_idle(&self, ctx: &egui::Context) {
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
            paint(ui.painter(), ui.max_rect(), self.cfg.idle.effect, self.idle.started.elapsed().as_secs_f32());
        });
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_only_after_selected_delay_and_never_during_work() {
        for seconds in [5, 10, 15, 30] {
            let mut state = State::default(); let start = state.last_input;
            let preferences = Preferences { delay_seconds: seconds, ..Default::default() };
            assert!(!state.update(start + Duration::from_secs(seconds - 1), &preferences, true));
            assert!(state.update(start + Duration::from_secs(seconds), &preferences, true));
            assert!(!state.update(start + Duration::from_secs(seconds + 1), &preferences, false));
            assert!(!state.update(start + Duration::from_secs(seconds + 2), &preferences, true));
        }
        assert_eq!(Preferences::default().delay_seconds, 10);
    }

    #[test]
    fn waking_click_is_consumed_and_disabled_mode_stays_off() {
        let mut state = State::default(); state.active = true;
        let mut raw = egui::RawInput::default();
        raw.events.push(egui::Event::PointerButton { pos: Pos2::ZERO, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() });
        state.input(&mut raw);
        assert!(!state.active && raw.events.is_empty());
        assert!(!state.update(Instant::now() + Duration::from_secs(60), &Preferences { enabled:false, ..Default::default() }, true));
    }

    #[test]
    fn all_five_effects_render_without_changing_preferences() {
        let context = egui::Context::default();
        for effect in 0..5 {
            let output = context.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| paint(ui.painter(), ui.max_rect(), effect, 1.0));
            });
            assert!(!output.shapes.is_empty());
        }
    }
}
