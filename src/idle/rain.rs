//! Bellekteki son ekran üzerinde birleşen ve yerçekimiyle süzülen su damlaları.
use eframe::egui::{self, pos2, vec2, Color32, Mesh, Pos2, Rect, Stroke, TextureId, Vec2};
use rand::{Rng, SeedableRng};
use std::collections::VecDeque;

#[derive(Clone, Debug)]
struct Drop {
    pos: Pos2,
    mass: f32,
    speed: f32,
    age: f32,
    trail: VecDeque<Pos2>,
}

impl Drop {
    fn radius(&self) -> f32 {
        self.mass.sqrt()
    }
    fn merge(&mut self, other: &Self) {
        let total = self.mass + other.mass;
        self.pos.x = (self.pos.x * self.mass + other.pos.x * other.mass) / total;
        self.pos.y = (self.pos.y * self.mass + other.pos.y * other.mass) / total;
        self.mass = total.min(230.0);
        self.speed = self.speed.max(other.speed);
    }
}

pub struct Rain {
    drops: Vec<Drop>,
    rng: rand::rngs::StdRng,
    size: Vec2,
    spawn: f32,
    last_time: f32,
    runoff: f32,
}

impl Default for Rain {
    fn default() -> Self {
        Self {
            drops: Vec::new(),
            rng: rand::rngs::StdRng::seed_from_u64(0x5241494e),
            size: Vec2::ZERO,
            spawn: 0.0,
            last_time: 0.0,
            runoff: 0.0,
        }
    }
}

impl Rain {
    pub fn reset(&mut self) {
        self.drops.clear();
        self.size = Vec2::ZERO;
        self.last_time = 0.0;
        self.runoff = 0.0;
        self.spawn = 0.0;
    }

    fn add_drop(&mut self, top: bool) {
        if self.drops.len() >= 180 || self.size.x <= 0.0 {
            return;
        }
        let x = self.rng.gen_range(0.0..self.size.x);
        let y = if top {
            self.rng.gen_range(-20.0..30.0)
        } else {
            self.rng.gen_range(0.0..self.size.y.max(1.0))
        };
        let radius: f32 = if top {
            self.rng.gen_range(3.4..6.8)
        } else {
            self.rng.gen_range(1.6..4.2)
        };
        self.drops.push(Drop {
            pos: pos2(x, y),
            mass: radius * radius,
            speed: 0.0,
            age: 0.0,
            trail: VecDeque::new(),
        });
    }

    fn step(&mut self, size: Vec2, dt: f32) {
        if self.size != size {
            self.drops.clear();
            self.size = size;
            for _ in 0..65 {
                self.add_drop(false);
            }
        }
        let dt = dt.clamp(0.0, 0.08);
        self.spawn += dt * 28.0;
        while self.spawn >= 1.0 {
            self.spawn -= 1.0;
            let top = self.rng.gen_bool(0.55);
            self.add_drop(top);
        }
        for drop in &mut self.drops {
            drop.age += dt;
            let radius = drop.radius();
            // Küçük damlalar yüzeye tutunur; birleşerek ağırlaşanlar akar.
            let target = if radius < 4.1 {
                0.0
            } else {
                (radius * radius * 3.4).min(310.0)
            };
            drop.speed += (target - drop.speed) * (dt * 4.0).min(1.0);
            if drop.speed > 3.0 {
                if drop
                    .trail
                    .back()
                    .is_none_or(|point| point.distance(drop.pos) > 5.0)
                {
                    drop.trail.push_back(drop.pos);
                    while drop.trail.len() > 22 {
                        drop.trail.pop_front();
                    }
                }
                drop.pos.y += drop.speed * dt;
                drop.pos.x += (drop.pos.y * 0.025 + drop.mass).sin() * dt * radius * 0.7;
            }
        }
        let mut a = 0;
        while a < self.drops.len() {
            let mut b = a + 1;
            while b < self.drops.len() {
                let distance = self.drops[a].pos.distance(self.drops[b].pos);
                let close = distance < (self.drops[a].radius() + self.drops[b].radius()) * 0.82;
                if close && self.drops[a].age > 0.1 && self.drops[b].age > 0.1 {
                    let other = self.drops.swap_remove(b);
                    self.drops[a].merge(&other);
                } else {
                    b += 1;
                }
            }
            a += 1;
        }
        self.drops.retain(|drop| {
            if drop.pos.y - drop.radius() > size.y {
                self.runoff += drop.mass;
                false
            } else {
                true
            }
        });
        self.runoff *= (-dt * 0.35).exp();
    }

    pub fn draw(&mut self, painter: &egui::Painter, rect: Rect, texture: TextureId, time: f32) {
        painter.image(
            texture,
            rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let dt = (time - self.last_time).clamp(0.0, 0.08);
        self.last_time = time;
        self.step(rect.size(), dt);
        painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(13, 27, 40, 22));
        for drop in &self.drops {
            let radius = drop.radius();
            // Akan damlanın ardında ışığı kıran ince bir su izi kalır.
            for (i, points) in drop.trail.iter().zip(drop.trail.iter().skip(1)).enumerate() {
                let a = rect.min + points.0.to_vec2();
                let b = rect.min + points.1.to_vec2();
                let fade = (i as f32 + 1.0) / drop.trail.len().max(1) as f32;
                let opacity = (6.0 + 28.0 * fade * fade) as u8;
                painter.line_segment(
                    [a, b],
                    Stroke::new(
                        radius * 0.65 * fade,
                        Color32::from_rgba_unmultiplied(8, 24, 38, opacity),
                    ),
                );
                painter.line_segment(
                    [a - vec2(radius * 0.22, 0.0), b - vec2(radius * 0.22, 0.0)],
                    Stroke::new(0.8_f32, Color32::from_white_alpha(opacity / 2)),
                );
            }
            let center = rect.min + drop.pos.to_vec2();
            if !rect.expand(radius * 2.0).contains(center) {
                continue;
            }
            let stretch = 1.0 + (drop.speed / 500.0).min(0.5);
            let radii = vec2(radius, radius * stretch);
            let mut outline = Vec::new();
            let mut mesh = Mesh::with_texture(texture);
            let uv_center = pos2(drop.pos.x / rect.width(), drop.pos.y / rect.height());
            mesh.vertices.push(egui::epaint::Vertex {
                pos: center,
                uv: uv_center,
                color: Color32::WHITE,
            });
            for index in 0..=32 {
                let angle = index as f32 * std::f32::consts::TAU / 32.0;
                let offset = vec2(angle.cos() * radii.x, angle.sin() * radii.y);
                let position = center + offset;
                // Damlacık içindeki arayüz yaklaşık iki kat büyütülür ve kaydırılır.
                let uv = pos2(
                    (drop.pos.x + offset.x * 0.46 + radius * 0.17) / rect.width(),
                    (drop.pos.y + offset.y * 0.46 - radius * 0.13) / rect.height(),
                );
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: position,
                    uv,
                    color: Color32::from_white_alpha(220),
                });
                outline.push(position);
                if index > 0 {
                    mesh.add_triangle(0, index, index + 1);
                }
            }
            painter.add(egui::Shape::convex_polygon(
                outline.clone(),
                Color32::from_rgba_unmultiplied(3, 11, 20, 45),
                Stroke::NONE,
            ));
            painter.add(egui::Shape::mesh(mesh));
            painter.add(egui::Shape::closed_line(
                outline,
                Stroke::new(0.7_f32, Color32::from_white_alpha(80)),
            ));
            let highlight: Vec<_> = (0..9)
                .map(|i| {
                    let angle = std::f32::consts::PI * (1.03 + i as f32 * 0.065);
                    center + vec2(angle.cos() * radii.x * 0.76, angle.sin() * radii.y * 0.76)
                })
                .collect();
            painter.add(egui::Shape::line(
                highlight,
                Stroke::new(1.0_f32, Color32::from_white_alpha(155)),
            ));
            painter.circle_filled(
                center + vec2(-radius * 0.3, -radius * 0.36),
                radius * 0.16,
                Color32::from_white_alpha(190),
            );
        }
        let film = (self.runoff * 0.0015).clamp(0.0, 9.0);
        if film > 0.5 {
            let points: Vec<_> = (0..=80)
                .map(|i| {
                    let x = rect.left() + rect.width() * i as f32 / 80.0;
                    pos2(
                        x,
                        rect.bottom() - film - (i as f32 * 0.35 + time * 0.7).sin() * 1.2,
                    )
                })
                .collect();
            painter.add(egui::Shape::line(
                points,
                Stroke::new(2.0_f32, Color32::from_white_alpha(105)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merging_conserves_volume_and_heavy_drops_slide_down() {
        let mut a = Drop {
            pos: pos2(20.0, 20.0),
            mass: 9.0,
            speed: 0.0,
            age: 1.0,
            trail: VecDeque::new(),
        };
        let b = Drop {
            pos: pos2(21.0, 20.0),
            mass: 16.0,
            ..a.clone()
        };
        a.merge(&b);
        assert_eq!(a.mass, 25.0);
        assert_eq!(a.radius(), 5.0);
        let mut rain = Rain::default();
        rain.size = vec2(800.0, 600.0);
        rain.drops.push(a);
        for _ in 0..20 {
            rain.step(vec2(800.0, 600.0), 0.03);
        }
        assert!(rain.drops[0].pos.y > 20.0);
        assert!(!rain.drops[0].trail.is_empty());
    }
    #[test]
    fn simulation_is_bounded_and_resets_without_retaining_a_screen() {
        let mut rain = Rain::default();
        for _ in 0..2000 {
            rain.step(vec2(800.0, 600.0), 0.03);
        }
        assert!(rain.drops.len() <= 180);
        assert!(rain
            .drops
            .iter()
            .all(|d| d.pos.x.is_finite() && d.pos.y.is_finite() && d.mass <= 230.0));
        rain.reset();
        assert!(rain.drops.is_empty());
        assert_eq!(rain.runoff, 0.0);
    }
}
