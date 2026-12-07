mod camera;
mod rays;
mod film;
mod sphere;
mod plane;
mod render;
mod shape;
mod material;
mod mesh;
mod texture;

use glam::{Vec3, vec3};
use render::{Scene, Light};
use crate::camera::{Camera};
use crate::film::{Film};
use crate::material::{Material, Color};
use crate::sphere::Sphere;
use crate::texture::{Texture};

fn main() {
    //front view
    let cam1 = Camera::new(
    vec3(0.0, 6.0, -8.0), // eye: where the camera sits
    vec3(-0.3, 3.5, 0.0), // target: what it looks at
    Vec3::Y, 90.0, 4.0 / 3.0); // up hint, vfov (degrees), aspect

    // view plane
    let mut film = Film::new(1024, 768);

    let earth_texture = Texture::load_texture("assets/earth2.png");
    let earth_sphere = sphere::Sphere { c: vec3(0.0, 3.0, 0.0), r: 3.0, material: Material { diffuse: Color { r: 1.0, g: 1.0, b: 1.0 }, specular: Color { r: 1.0, g: 1.0, b: 1.0 }, shininess: 100000.0, texture: Some(earth_texture) } };
    let star1 = make_star(vec3(7.0, 10.0, 4.0), 0.1);

    let star2 = make_star(vec3(-4.0, 9.0, -4.0), 0.06);
    let star3 = make_star(vec3(-3.0, 11.0, 2.0), 0.04);
    let star4 = make_star(vec3(-8.0, 7.0, 4.0), 0.07);
    let star5 = make_star(vec3(-9.0, 5.0, -1.0), 0.05);
    let star6 = make_star(vec3(-5.0, 8.0, 7.0), 0.04);

    // Upper right
    let star7 = make_star(vec3(7.0, 9.0, -4.0), 0.05);
    let star8 = make_star(vec3(9.0, 8.0, 2.0), 0.07);
    let star9 = make_star(vec3(5.0, 11.0, 4.0), 0.04);
    let star10 = make_star(vec3(10.0, 6.0, -3.0), 0.06);
    let star11 = make_star(vec3(8.0, 11.0, 7.0), 0.05);

    // Left side
    let star12 = make_star(vec3(-10.0, 3.0, 3.0), 0.05);
    let star13 = make_star(vec3(-8.0, 1.0, -4.0), 0.07);
    let star14 = make_star(vec3(-6.0, 2.0, 7.0), 0.04);
    let star15 = make_star(vec3(-11.0, 5.0, 1.0), 0.05);

    let star16 = make_star(vec3(7.0, 5.0, 4.0), 0.1);

    let star17 = make_star(vec3(-4.0, 4.0, -4.0), 0.06);
    let star18 = make_star(vec3(-3.0, 8.0, 2.0), 0.04);
    let star19 = make_star(vec3(-8.0, 1.0, 4.0), 0.07);
    let star20 = make_star(vec3(-9.0, -2.0, -1.0), 0.05);
    let star21 = make_star(vec3(-5.0, 2.0, 7.0), 0.04);

    // Upper right
    let star22 = make_star(vec3(7.0, 2.0, -4.0), 0.05);
    let star23 = make_star(vec3(9.0, 1.0, 2.0), 0.07);
    let star24 = make_star(vec3(5.0, -3.0, 4.0), 0.04);
    let star25 = make_star(vec3(10.0, 2.0, -3.0), 0.06);
    let star26 = make_star(vec3(8.0, 5.0, 7.0), 0.05);



    let scene1 = Scene::new(vec![
        Box::new(earth_sphere),
        Box::new(star1),
        Box::new(star2),
        Box::new(star3),
        Box::new(star4),
        Box::new(star5),
        Box::new(star6),
        Box::new(star7),
        Box::new(star8),
        Box::new(star9),
        Box::new(star10),
        Box::new(star11),
        Box::new(star12),
        Box::new(star13),
        Box::new(star14),
        Box::new(star15),
        Box::new(star16),
        Box::new(star17),
        Box::new(star18),
        Box::new(star19),
        Box::new(star20),
        Box::new(star21),
        Box::new(star22),
        Box::new(star23),
        Box::new(star24),
        Box::new(star25),
        Box::new(star26),
    ], vec![
        Light { position: vec3(8.0, 11.0, 7.0), color: Color { r: 0.8, g: 0.75, b: 0.65 } }, //key light
        Light { position: vec3(-6.0, 5.0, -8.0), color: Color { r: 0.2, g: 0.3, b: 0.5 } }, //fill light
    ]);

    // render loop, fire camera ray through each pixel
    cam1.render(&scene1, &mut film);
    film.save("earth1.png");

}
fn make_star(position: Vec3, radius: f32) -> Sphere {
    Sphere {
        c: position,
        r: radius,
        material: Material {
            diffuse: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
            },
            specular: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
            },
            shininess: 0.0,
            texture: None,
        },
    }
}