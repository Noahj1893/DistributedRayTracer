# Distributed Ray Tracer

A ray tracing project developed in **Rust** that renders 3D scenes using ray-object intersections, lighting, shadows, materials, and camera effects.

## Features

- **Ray-Object Intersections** – Renders 3D objects by tracing rays from the camera into a scene.
- **Materials and Shading** – Supports diffuse and specular lighting.
- **Area Lighting** – Uses sampled area lights to produce soft shadows.
- **Reflection** – Supports reflective materials and rough reflections.
- **Depth of Field** – Simulates camera focus and lens blur.
- **Anti-Aliasing** – Uses multiple samples per pixel to reduce jagged edges.
- **Textures** – Supports image textures on objects.
- **Scene Composition** – Supports geometric objects such as spheres and planes.

## Technologies

- **Rust (Edition 2024)**
- [glam](https://crates.io/crates/glam) – Vector and mathematical operations.
- [image](https://crates.io/crates/image) – Image loading and output.

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- Cargo (included with Rust)

### Installation

Clone the repository:

```bash
git clone https://github.com/Noahj1893/DistributedRayTracer.git
cd DistributedRayTracer
```

### Running the Project

Run the project using Cargo:

```bash
cargo run
```

Rendered images will be saved to the output location configured by the project.

## Example Renders

<img width="1024" height="768" alt="mirrors_distribution1" src="https://github.com/user-attachments/assets/3cb90df3-4186-4b56-baec-eda1b3a7377d" />

<img width="1024" height="768" alt="spheres_distribution" src="https://github.com/user-attachments/assets/676cc9bd-6d18-4577-8eaf-c57c0ea11f0b" />

## Project Structure

```text
src/
├── main.rs
├── camera.rs
├── film.rs
├── rays.rs
├── render.rs
├── scene.rs
├── shape.rs
├── sphere.rs
├── plane.rs
├── material.rs
├── helper.rs
├── mesh.rs
└── texture.rs
```

## Video
https://youtu.be/DLy2ZqE7bw0

## References
References
Shirley, P., Black, T. D., & Hollasch, S. (2025). Ray tracing in one weekend (Version 4.0.2). https://raytracing.github.io/books/RayTracingInOneWeekend.html
Shirley, P., Black, T. D., & Hollasch, S. (2025). Ray tracing: The next week (Version 4.0.2). https://raytracing.github.io/books/RayTracingTheNextWeek.html
Bala, K. (2012). CS4620/5620: Lecture 36: Ray tracing (shading and sampling) [Lecture slides]. Cornell University. https://www.cs.cornell.edu/courses/cs4620/2012fa/lectures/36raytracing.pdf
