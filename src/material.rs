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
}

impl Material {
    /// Returns if the material absorbs it and ScatterOutput otherwise.
    pub fn scatter(&self, _ray_in: &Ray, rec: &HitRecord) -> Option<ScatterOutput> {
        match *self {
            Material::Lambertian { albedo } => scatter_lambertian(albedo, rec),
        }
    }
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
