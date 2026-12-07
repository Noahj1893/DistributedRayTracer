use image::{ImageBuffer, Rgb};
use crate::material::Color;

pub struct Film {
    width: u32, // horizontal resolution, in pixels
    height: u32, // vertical resolution, in pixels
    pixels: Vec<Color>, // row-major; index is y * width + x
}

impl Film {
    // Instantiate a vector with height * width pixels, all black
    pub fn new(width: u32, height: u32) -> Self { 
        Self { width, height, pixels: vec![Color { r: 0.0, g: 0.0, b: 0.0 }; (width * height) as usize] }
    }
    // Set a pixel on the film
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {  
        let index = (y * self.width + x) as usize;
        self.pixels[index] = color;
    }
    // Get the aspect ratio of the film
    pub fn aspect(&self) -> f32 { self.width as f32 / self.height as f32 }
    // return a pixel on the film
    pub fn get_pixel(&self, x: u32, y: u32) -> Color { 
        let index = (y * self.width + x) as usize;
        self.pixels[index]
    }
    pub fn get_width(&self) -> u32 { self.width }
    pub fn get_height(&self) -> u32 { self.height }
    // writes image to path.png
    pub fn save(&self, path: &str) { 
        let mut image: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y);
                let rgb = color.to_rgb();
                image.put_pixel(x, y, rgb);
            }
        }
        image.save(path);
    }
}

fn test_film() {
    let mut film = Film::new(10, 10);

        // Set a few pixels
    film.set_pixel(0, 0, Color { r: 1.0, g: 0.0, b: 0.0 }); // red
    film.set_pixel(9, 0, Color { r: 0.0, g: 1.0, b: 0.0 }); // green
    film.set_pixel(0, 9, Color { r: 0.0, g: 0.0, b: 1.0 }); // blue
    film.set_pixel(9, 9, Color { r: 1.0, g: 1.0, b: 1.0 }); // white

    let path = "test_render.png";

    // Write the Film to disk
    film.save(path);
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn test_set_get_pixel() {
        let mut film = Film::new(10, 10);

        let red = Color { r: 1.0, g: 0.0, b: 0.0 };

        film.set_pixel(5, 5, red);

        assert_eq!(film.get_pixel(5, 5), red);
    }

    #[test]
    fn test_save_image() {
        let mut film = Film::new(10, 10);

        // Set a few pixels
        film.set_pixel(0, 0, Color { r: 1.0, g: 0.0, b: 0.0 }); // red
        film.set_pixel(9, 0, Color { r: 0.0, g: 1.0, b: 0.0 }); // green
        film.set_pixel(0, 9, Color { r: 0.0, g: 0.0, b: 1.0 }); // blue
        film.set_pixel(9, 9, Color { r: 1.0, g: 1.0, b: 1.0 }); // white

        let path = "test_render.png";

        // Write the Film to disk
        film.save(path);

        // Open the resulting image
        let image = image::open(path).unwrap().to_rgb8();

        // Check that the image has the right dimensions
        assert_eq!(image.width(), 10);
        assert_eq!(image.height(), 10);

        // Check that our pixels survived saving
        assert_eq!(image.get_pixel(0, 0), &Rgb([255, 0, 0]));
        assert_eq!(image.get_pixel(9, 0), &Rgb([0, 255, 0]));
        assert_eq!(image.get_pixel(0, 9), &Rgb([0, 0, 255]));
        assert_eq!(image.get_pixel(9, 9), &Rgb([255, 255, 255]));

        // Clean up test file
        std::fs::remove_file(path).unwrap();
    }
}