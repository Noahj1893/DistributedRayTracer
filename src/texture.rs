use glam::{Vec2, Vec3};

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Texture { w: usize, h: usize, texels: Vec<Vec3> } // row 0 = top of the image

impl Texture {
    pub fn texel(&self, x: i32, y: i32) -> Vec3 { // REPEAT wrap
        let x = x.rem_euclid(self.w as i32) as usize; // rem_euclid: never negative
        let y = y.rem_euclid(self.h as i32) as usize;
        self.texels[y * self.w + x]
    }
    pub fn sample_nearest(&self, uv: Vec2) -> Vec3 {
        self.texel((uv.x * self.w as f32).floor() as i32, (uv.y * self.h as f32).floor() as i32)
    }
    pub fn sample_bilinear(&self, uv: Vec2) -> Vec3 {
        let (x, y) = (uv.x * self.w as f32 - 0.5, uv.y * self.h as f32 - 0.5); // from texel centers
        let (s, t) = (x - x.floor(), y - y.floor());
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let top = self.texel(i, j).lerp(self.texel(i + 1, j), s);
        let bot = self.texel(i, j + 1).lerp(self.texel(i + 1, j + 1), s);
        top.lerp(bot, t)
    }
    pub fn load_texture(path: &str) -> Self {
        let img = image::open(path).expect("Failed to open texture file").to_rgb8();
        let (w, h) = img.dimensions();
        let texels = img.pixels().map(|p| {
            Vec3::new(p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0)
        }).collect();
        Texture { w: w as usize, h: h as usize, texels }
    }
}