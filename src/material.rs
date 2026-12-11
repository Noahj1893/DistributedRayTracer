use image::Rgb;
use crate::texture::Texture;

#[derive(Default, Debug, Clone, Copy, PartialEq)]
// 0-1
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}
impl Color {
    // returns black color
    pub fn black() -> Self {
        Self {
            r: 0.0,
            g: 0.0,
            b: 0.0,
        }
    }
    //clamps to be between 0 and 1
    pub fn clamp(&self) -> Color {
        Color {
            r: self.r.clamp(0.0, 1.0),
            g: self.g.clamp(0.0, 1.0),
            b: self.b.clamp(0.0, 1.0),
        }
    }
    // translates to RGB between 0 and 255 as u8
    pub fn to_rgb(&self) -> Rgb<u8> {
        Rgb([
            (self.r.clamp(0.0, 1.0) * 255.0) as u8,
            (self.g.clamp(0.0, 1.0) * 255.0) as u8,
            (self.b.clamp(0.0, 1.0) * 255.0) as u8,
        ])
    }
    pub fn add_color_unclamped(&self, other: Color) -> Color {
        Color {
            r: self.r + other.r,
            g: self.g + other.g,
            b: self.b + other.b,
        }
    }
}
// allows for add and multiplication functions
impl std::ops::Add<Color> for Color {
    type Output = Color;

    fn add(self, other: Color) -> Color {
        Color {
            r: (self.r + other.r).clamp(0.0, 1.0),
            g: (self.g + other.g).clamp(0.0, 1.0),
            b: (self.b + other.b).clamp(0.0, 1.0),
        }
    }
}
impl std::ops::Mul<Color> for Color {
    type Output = Color;

    fn mul(self, other: Color) -> Color {
        Color {
            r: self.r * other.r,
            g: self.g * other.g,
            b: self.b * other.b,
        }
    }
}
// mult by a scalar
impl std::ops::Mul<f64> for Color {
    type Output = Color;

    fn mul(self, s: f64) -> Color {
        Color {
            r: self.r * s as f32,
            g: self.g * s as f32,
            b: self.b * s as f32,
        }
    }
}
// mult by a scalar
impl std::ops::Mul<f32> for Color {
    type Output = Color;

    fn mul(self, s: f32) -> Color {
        Color {
            r: self.r * s,
            g: self.g * s,
            b: self.b * s,
        }
    }
}

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Material {
    pub diffuse: Color, // diffuse color kd
    pub specular: Color, // specular color ks
    pub shininess: f32, // shininess factor p
    pub fuzziness: bool, // whether the material is fuzzy or not
    pub reflective: bool, // whether the material is mirror-like
    pub roughness: f32, // how much perturbed
    pub texture : Option<Texture> , // optional texture map
}