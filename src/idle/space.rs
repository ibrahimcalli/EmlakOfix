use super::media::Media;
use eframe::egui::{self, pos2, vec2, Color32, FontId, Pos2, Rect, Stroke};

pub const PARTICLE_SCALE: f32 = 2.0;

fn glow(p: &egui::Painter, center: Pos2, radius: f32, color: Color32, alpha: u8) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(
        center,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
    );
    for index in 0..=64u32 {
        let angle = index as f32 * std::f32::consts::TAU / 64.0;
        mesh.colored_vertex(
            center + vec2(angle.cos(), angle.sin()) * radius,
            Color32::TRANSPARENT,
        );
        if index > 0 {
            mesh.add_triangle(0, index, index + 1);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

pub fn particles(p: &egui::Painter, rect: Rect, time: f32) {
    p.rect_filled(rect, 0.0, Color32::from_rgb(5, 11, 24));
    let palette = [
        Color32::from_rgb(91, 209, 244),
        Color32::from_rgb(140, 124, 255),
        Color32::from_rgb(98, 226, 186),
    ];
    let mut previous: Vec<Pos2> = Vec::new();
    for i in 0..70 {
        let f = i as f32;
        let point = rect.min
            + vec2(
                (f * 0.7548777 + (time * 0.07 + f).sin() * 0.04)
                    .fract()
                    .abs()
                    * rect.width(),
                (f * 0.5698403 + (time * 0.05 + f * 0.8).cos() * 0.06)
                    .fract()
                    .abs()
                    * rect.height(),
            );
        let color = palette[i % palette.len()];
        for other in previous.iter().rev().take(10) {
            let distance = point.distance(*other);
            if distance < 110.0 * PARTICLE_SCALE {
                let alpha = (60.0 * (1.0 - distance / (110.0 * PARTICLE_SCALE))) as u8;
                p.line_segment(
                    [point, *other],
                    Stroke::new(
                        0.8 * PARTICLE_SCALE,
                        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha),
                    ),
                );
            }
        }
        glow(p, point, 10.0 * PARTICLE_SCALE, color, 85);
        p.circle_filled(point, 2.8 * PARTICLE_SCALE, color);
        p.circle_filled(point, 1.0 * PARTICLE_SCALE, Color32::from_white_alpha(210));
        previous.push(point);
    }
}

fn photo(p: &egui::Painter, center: Pos2, radius: f32, image: &super::media::Photo) {
    let size = if image.aspect >= 1.0 {
        vec2(radius * 2.0, radius * 2.0 / image.aspect)
    } else {
        vec2(radius * 2.0 * image.aspect, radius * 2.0)
    };
    p.image(
        image.texture.id(),
        Rect::from_center_size(center, size),
        Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

pub fn solar_system(
    p: &egui::Painter,
    rect: Rect,
    time: f32,
    media: &mut Media,
) -> Result<(), String> {
    p.rect_filled(rect, 0.0, Color32::from_rgb(3, 7, 17));
    media.load_photos(p.ctx())?;
    let scale = (rect.height().min(rect.width()) / 800.0).clamp(0.35, 2.5);
    let usable = rect.shrink2(vec2(25.0 * scale, 70.0));
    let center = usable.center();
    let radius_x = (usable.width() * 0.5 - 45.0 * scale).max(1.0);
    let radius_y = (usable.height() * 0.5 - 66.0 * scale).max(1.0);
    let radii = [0.24, 0.34, 0.44, 0.54, 0.68, 0.80, 0.91, 1.0];
    let sizes = [9.0, 13.0, 15.0, 11.0, 29.0, 43.0, 22.0, 21.0];
    let mut planets = Vec::new();
    for i in 0..8 {
        let orbit = radii[i];
        let ring: Vec<_> = (0..=150)
            .map(|n| {
                let angle = n as f32 * std::f32::consts::TAU / 150.0;
                center
                    + vec2(
                        angle.cos() * orbit * radius_x,
                        angle.sin() * orbit * radius_y,
                    )
            })
            .collect();
        p.add(egui::Shape::line(
            ring,
            Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(112, 143, 181, 64)),
        ));
        let angle = time * (0.09 + 0.36 / (i as f32 + 1.0)) + i as f32 * 1.19;
        let offset = vec2(
            angle.cos() * orbit * radius_x,
            angle.sin() * orbit * radius_y,
        );
        planets.push((i, center + offset));
    }
    let draw_planet = |i: usize, position: Pos2| {
        let image = &media.photos[i + 1];
        photo(p, position, sizes[i] * scale, image);
        p.text(
            position + vec2(0.0, sizes[i] * scale + 10.0),
            egui::Align2::CENTER_TOP,
            image.name,
            FontId::proportional(11.0 * scale),
            Color32::from_gray(185),
        );
    };
    for &(i, position) in &planets {
        if position.y < center.y {
            draw_planet(i, position);
        }
    }
    let sun_radius = 42.0 * scale;
    glow(
        p,
        center,
        sun_radius * 2.35,
        Color32::from_rgb(255, 121, 22),
        120,
    );
    photo(p, center, sun_radius, &media.photos[0]);
    for &(i, position) in &planets {
        if position.y >= center.y {
            draw_planet(i, position);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn requested_scaling_factors_are_preserved() {
        assert_eq!(PARTICLE_SCALE, 2.0);
    }
}
