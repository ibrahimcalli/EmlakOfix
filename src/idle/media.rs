//! Gömülü NASA/ESA video kareleri: haricî oynatıcı veya çalışma anında internet gerekmez.
use eframe::egui::{self, ColorImage, TextureHandle};

const JUPITER: &[u8] = include_bytes!("../../assets/idle/jupiter.ofv");
const NEBULA: &[u8] = include_bytes!("../../assets/idle/nebula.ofv");
const PHOTOS: [(&str, &[u8]); 9] = [
    ("Güneş", include_bytes!("../../assets/idle/sun.jpg")),
    ("Merkür", include_bytes!("../../assets/idle/mercury.jpg")),
    ("Venüs", include_bytes!("../../assets/idle/venus.jpg")),
    ("Dünya", include_bytes!("../../assets/idle/earth.jpg")),
    ("Mars", include_bytes!("../../assets/idle/mars.jpg")),
    ("Jüpiter", include_bytes!("../../assets/idle/jupiter.jpg")),
    ("Satürn", include_bytes!("../../assets/idle/saturn.jpg")),
    ("Uranüs", include_bytes!("../../assets/idle/uranus.jpg")),
    ("Neptün", include_bytes!("../../assets/idle/neptune.jpg")),
];

pub const JUPITER_CREDIT: &str = "Visualization: G. Bacon (STScI); Data: A. Simon-Miller (GSFC), A. Sánchez-Lavega, R. Hueso, S. Pérez-Hoyos (UPV/EHU), E. García-Melendo (FOED), G. Orton (JPL)";
pub const PHOTO_CREDIT: &str = "NASA/ESA/SOHO; NASA/JPL-Caltech (Venüs: Kevin M. Gill); NASA/Johns Hopkins APL/Carnegie; NASA/Apollo 17; NASA/JPL/USGS; NASA/JPL-Caltech/Space Science Institute; NASA/ESA/STScI";

pub struct Clip<'a> {
    data: &'a [u8],
    pub width: u32,
    pub height: u32,
    pub fps: u16,
    frames: Vec<(usize, usize)>,
}

impl<'a> Clip<'a> {
    pub fn parse(data: &'a [u8]) -> Result<Self, String> {
        if data.get(..8) != Some(b"OFIXVID1") || data.len() < 20 {
            return Err("Video başlığı geçersiz.".into());
        }
        let u32_at = |start| u32::from_le_bytes(data[start..start + 4].try_into().unwrap());
        let width = u32_at(8);
        let height = u32_at(12);
        let fps = u16::from_le_bytes(data[16..18].try_into().unwrap());
        let count = u16::from_le_bytes(data[18..20].try_into().unwrap());
        if width == 0
            || height == 0
            || width > 1920
            || height > 1080
            || fps == 0
            || fps > 60
            || count == 0
            || count > 1800
        {
            return Err("Video boyutu veya kare sayısı geçersiz.".into());
        }
        let mut cursor = 20usize;
        let mut frames = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let header = data
                .get(cursor..cursor + 4)
                .ok_or("Video kare dizini eksik.")?;
            let size = u32::from_le_bytes(header.try_into().unwrap()) as usize;
            cursor += 4;
            let end = cursor.checked_add(size).ok_or("Video karesi çok büyük.")?;
            if size == 0 || size > 4 * 1024 * 1024 || end > data.len() {
                return Err("Video karesi eksik veya çok büyük.".into());
            }
            frames.push((cursor, end));
            cursor = end;
        }
        if cursor != data.len() {
            return Err("Videonun sonunda beklenmeyen veri var.".into());
        }
        Ok(Self {
            data,
            width,
            height,
            fps,
            frames,
        })
    }
    pub fn index(&self, time: f32, ping_pong: bool) -> usize {
        let frame = (time.max(0.0) * self.fps as f32).floor() as usize;
        if ping_pong && self.frames.len() > 1 {
            let period = 2 * (self.frames.len() - 1);
            let position = frame % period;
            if position < self.frames.len() {
                position
            } else {
                period - position
            }
        } else {
            frame % self.frames.len()
        }
    }
    fn decode(&self, index: usize) -> Result<ColorImage, String> {
        let (start, end) = self.frames[index];
        let image = image::load_from_memory(&self.data[start..end])
            .map_err(|e| e.to_string())?
            .to_rgba8();
        if image.width() != self.width || image.height() != self.height {
            return Err("Video karesinin çözünürlüğü uyuşmuyor.".into());
        }
        Ok(ColorImage::from_rgba_unmultiplied(
            [self.width as usize, self.height as usize],
            image.as_raw(),
        ))
    }
}

pub struct Photo {
    pub texture: TextureHandle,
    pub aspect: f32,
    pub name: &'static str,
}

#[derive(Default)]
pub struct Media {
    clip: Option<Clip<'static>>,
    clip_id: Option<u8>,
    frame: Option<usize>,
    texture: Option<TextureHandle>,
    pub photos: Vec<Photo>,
}

impl Media {
    pub fn video(
        &mut self,
        ctx: &egui::Context,
        id: u8,
        time: f32,
    ) -> Result<(egui::TextureId, f32), String> {
        if self.clip_id != Some(id) {
            self.clip = Some(Clip::parse(if id == 0 { JUPITER } else { NEBULA })?);
            self.clip_id = Some(id);
            self.frame = None;
            self.texture = None;
        }
        let clip = self.clip.as_ref().unwrap();
        let index = clip.index(time, id == 1);
        if self.frame != Some(index) {
            let image = clip.decode(index)?;
            if let Some(texture) = &mut self.texture {
                texture.set(image, egui::TextureOptions::LINEAR);
            } else {
                self.texture =
                    Some(ctx.load_texture("idle-video", image, egui::TextureOptions::LINEAR));
            }
            self.frame = Some(index);
        }
        Ok((
            self.texture.as_ref().unwrap().id(),
            clip.width as f32 / clip.height as f32,
        ))
    }

    pub fn load_photos(&mut self, ctx: &egui::Context) -> Result<(), String> {
        if self.photos.len() == PHOTOS.len() {
            return Ok(());
        }
        self.photos.clear();
        for (index, (name, bytes)) in PHOTOS.iter().enumerate() {
            let rgba = image::load_from_memory(bytes)
                .map_err(|e| e.to_string())?
                .to_rgba8();
            let (mut left, mut top, mut right, mut bottom) = (rgba.width(), rgba.height(), 0, 0);
            for (x, y, pixel) in rgba.enumerate_pixels() {
                if pixel.0[..3].iter().copied().max().unwrap_or(0) > 26 {
                    left = left.min(x);
                    top = top.min(y);
                    right = right.max(x);
                    bottom = bottom.max(y);
                }
            }
            if right < left || bottom < top {
                return Err(format!("{name} fotoğrafı boş."));
            }
            let crop =
                image::imageops::crop_imm(&rgba, left, top, right - left + 1, bottom - top + 1)
                    .to_image();
            let mut image = image::DynamicImage::ImageRgba8(crop)
                .thumbnail(512, 512)
                .to_rgba8();
            let (width, height) = image.dimensions();
            for (x, y, pixel) in image.enumerate_pixels_mut() {
                let light = pixel.0[..3].iter().copied().max().unwrap_or(0);
                let alpha = ((light as f32 - 8.0) / 16.0).clamp(0.0, 1.0);
                let radial = if index == 0 {
                    let distance = (((x as f32 + 0.5) / width as f32 - 0.5).powi(2)
                        + ((y as f32 + 0.5) / height as f32 - 0.5).powi(2))
                    .sqrt()
                        * 2.0;
                    ((1.0 - distance) / 0.08).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                pixel[3] = (255.0 * alpha * radial) as u8;
            }
            let color = ColorImage::from_rgba_unmultiplied(
                [width as usize, height as usize],
                image.as_raw(),
            );
            self.photos.push(Photo {
                texture: ctx.load_texture(*name, color, egui::TextureOptions::LINEAR),
                aspect: width as f32 / height as f32,
                name,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_clips_decode_and_loop_at_the_declared_frame_rate() {
        for bytes in [JUPITER, NEBULA] {
            let clip = Clip::parse(bytes).unwrap();
            assert_eq!((clip.width, clip.height, clip.fps), (1280, 720, 20));
            assert!(clip.frames.len() >= 300);
            assert_eq!(clip.index(0.0, false), 0);
            assert_eq!(
                clip.index(clip.frames.len() as f32 / clip.fps as f32, false),
                0
            );
            for i in [0, clip.frames.len() / 2, clip.frames.len() - 1] {
                assert_eq!(clip.decode(i).unwrap().size, [1280, 720]);
            }
            assert_eq!(
                clip.index((clip.frames.len() - 1) as f32 / clip.fps as f32, true),
                clip.frames.len() - 1
            );
        }
    }
    #[test]
    fn malformed_clips_are_rejected_without_reading_outside_the_buffer() {
        assert!(Clip::parse(b"short").is_err());
        let mut bytes = JUPITER[..40].to_vec();
        assert!(Clip::parse(&bytes).is_err());
        bytes[16] = 0;
        bytes[17] = 0;
        assert!(Clip::parse(&bytes).is_err());
    }
    #[test]
    fn all_real_solar_system_photos_load_as_transparent_bounded_textures() {
        let mut media = Media::default();
        media.load_photos(&egui::Context::default()).unwrap();
        assert_eq!(media.photos.len(), 9);
        assert!(media
            .photos
            .iter()
            .all(|p| p.texture.size()[0] <= 512 && p.texture.size()[1] <= 512 && p.aspect > 0.0));
        assert_eq!(media.photos[0].name, "Güneş");
        assert_eq!(media.photos[8].name, "Neptün");
    }
}
