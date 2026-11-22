use crate::HitRecord;
use crate::ray::Ray;
use crate::vec3::{Color, Vec3};

/// The outcome of a ray scattering off a surface.
#[derive(Debug, Clone, Copy)]
pub struct ScatterOutput {
    /// How strong the light reflects off.
    pub attenuation: Color,
    /// The outgoing ray leaving the hit point.
    pub scattered: Ray,
}

/// How a surface responds to an incoming ray.
#[derive(Debug, Clone, Copy)]
pub enum Material {
    /// Ideal diffuse (matte) surface.
    Lambertian {
        /// Fractional reflectance, represented as [0, 1] per color.
        albedo: Color,
    },
    /// Perfect mirror (section 10.4).
    Metal {
        /// Fraction of each color channel the mirror reflects, in [0, 1].
        albedo: Color,
    },
}

impl Material {
    /// Returns if the material absorbs it and ScatterOutput otherwise.
    pub fn scatter(&self, ray_in: &Ray, rec: &HitRecord) -> Option<ScatterOutput> {
        match *self {
            Material::Lambertian { albedo } => scatter_lambertian(albedo, rec),
            Material::Metal { albedo } => scatter_metal(albedo, ray_in, rec),
        }
    }
}

fn scatter_metal(albedo: Color, ray_in: &Ray, rec: &HitRecord) -> Option<ScatterOutput> {
    // Unlike Lambertian, the outgoing direction is fully determined by the
    // incoming one: no randomness.
    let reflected = ray_in.direction.reflect(&rec.normal);

    Some(ScatterOutput {
        attenuation: albedo,
        scattered: Ray {
            origin: rec.point,
            direction: reflected,
        },
    })
}

fn scatter_lambertian(albedo: Color, rec: &HitRecord) -> Option<ScatterOutput> {
    let rand_unit_vector = Vec3::random_unit_vector();

    let scatter = rand_unit_vector + rec.normal;

    if scatter.near_zero() {
        return Some(ScatterOutput {
            scattered: Ray {
                direction: rec.normal,
                origin: rec.point,
            },
            attenuation: albedo,
        });
    }

    Some(ScatterOutput {
        attenuation: albedo,
        scattered: Ray {
            direction: scatter,
            origin: rec.point,
        },
    })
}
