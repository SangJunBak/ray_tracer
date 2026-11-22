use crate::color::write_color;
use crate::interval::Interval;
use crate::ray::Ray;
use crate::util::{INFINITY, random_double};
use crate::vec3::{Color, Point3, Vec3};
use crate::{HitRecord, Hittable};

pub struct Camera {
    /// Ratio of image width over height.
    pub aspect_ratio: f64,
    /// Rendered image width in pixel count.
    pub image_width: i32,
    // Max collision recursion depth
    pub max_collision_recursion_depth: i32,

    image_height: i32,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,

    // Number of samples per pixel.
    samples_per_pixel: i32,
    // Inverse of samples per pixel.
    pixel_samples_scale: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            aspect_ratio: 1.0,
            image_width: 100,
            image_height: 0,
            center: Point3::default(),
            pixel00_loc: Point3::default(),
            pixel_delta_u: Vec3::default(),
            pixel_delta_v: Vec3::default(),
            samples_per_pixel: 100,
            pixel_samples_scale: 1.0 / 10.0, // Color scale factor for a sum of pixel samples
            max_collision_recursion_depth: 10,
        }
    }
}

impl Camera {
    pub fn render(&mut self, world: &dyn Hittable) {
        self.initialize();

        println!("P3");
        println!("{} {}", self.image_width, self.image_height);
        println!("255");

        for j in 0..self.image_height {
            eprint!("\rScanlines remaining: {} ", self.image_height - j);
            for i in 0..self.image_width {
                let mut pixel_color_sum = Color::new(0.0, 0.0, 0.0);

                for _ in 0..self.samples_per_pixel {
                    // Get a ray for the pixel.
                    let ray = self.get_ray(i, j);
                    // Add the color to the total.
                    let color = Self::ray_color(&ray, world, self.max_collision_recursion_depth);

                    pixel_color_sum += color;
                }

                // Get the average
                let pixel_color = pixel_color_sum * self.pixel_samples_scale;

                println!("{}", write_color(pixel_color));
            }
        }

        eprintln!("\rDone.                 ");
    }

    fn initialize(&mut self) {
        self.pixel_samples_scale = 1.0 / self.samples_per_pixel as f64;
        self.image_height = ((self.image_width as f64 / self.aspect_ratio) as i32).max(1);

        self.center = Point3::new(0.0, 0.0, 0.0);

        // Determine viewport dimensions.
        let focal_length = 1.0;
        let viewport_height = 2.0;
        let viewport_width = viewport_height * (self.image_width as f64 / self.image_height as f64);

        // Vectors across the horizontal and down the vertical viewport edges.
        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        // Horizontal and vertical delta vectors from pixel to pixel.
        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        // Location of the upper left pixel.
        let viewport_upper_left =
            self.center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);
    }

    /// Construct a camera ray originating from the origin and directed at randomly sampled
    /// point around the pixel location i, j.
    fn get_ray(&self, i: i32, j: i32) -> Ray {
        let offset = Self::sample_square();
        let pixel_center = self.pixel00_loc
            + ((i as f64 + offset.x()) * self.pixel_delta_u)
            + ((j as f64 + offset.y()) * self.pixel_delta_v);
        let ray_direction = pixel_center - self.center;
        Ray {
            origin: self.center,
            direction: ray_direction,
        }
    }

    fn sample_square() -> Vec3 {
        // Returns the vector to a random point in the [-.5,-.5]-[+.5,+.5] unit square.
        Vec3::new(random_double() - 0.5, random_double() - 0.5, 0.0)
    }

    fn ray_color(ray: &Ray, world: &dyn Hittable, max_recursion_depth: i32) -> Color {
        fn ray_color_helper(
            ray: &Ray,
            world: &dyn Hittable,
            max_recursion_depth: i32,
            depth: i32,
        ) -> Color {
            // Out of bounces: stop gathering light along this path (section 10.5).
            // This must not fall through to the sky color below, or paths that
            // never escape would still pick up full sky light.
            if depth > max_recursion_depth {
                return Color::new(0.0, 0.0, 0.0);
            }

            let mut rec = HitRecord::default();
            // Recursively emit rays to the world if the ray hits anything.
            if world.hit(ray, Interval::new(0.001, INFINITY), &mut rec) {
                // The material decides how the incoming ray bounces (or whether it's absorbed).
                // This shouldn't ever be None.
                return match rec
                    .material
                    .and_then(|material| material.scatter(ray, &rec))
                {
                    // Light reaching this point = what survives the bounce (attenuation)
                    // times the light arriving along the scattered ray.
                    Some(scatter_output) => {
                        scatter_output.attenuation
                            * ray_color_helper(
                                &scatter_output.scattered,
                                world,
                                max_recursion_depth,
                                depth + 1,
                            )
                    }
                    // Absorbed nothing. No light comes back along this path.
                    None => Color::new(0.0, 0.0, 0.0),
                };
            }

            // If it didn't hit anything, we assume it hit the sky
            // and we model the sky as a linear gradient.
            let unit_direction = ray.direction.unit_vector();
            let a = 0.5 * (unit_direction.y() + 1.0);
            (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
        }

        ray_color_helper(ray, world, max_recursion_depth, 0)
    }
}
