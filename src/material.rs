use crate::{HitRecord, NearZero, Ray, rand_float, random_unit_vector};
use glam::Vec3;

#[derive(Clone, Copy)]
pub struct Lambertian {
    pub albedo: Vec3,
}

impl Lambertian {
    fn scatter(&self, _r_in: Ray, rec: &HitRecord) -> Option<(Vec3, Ray)> {
        let scatter_direction = rec.normal + random_unit_vector();

        Some((
            self.albedo,
            Ray::new(
                rec.p,
                if scatter_direction.near_zero() {
                    rec.normal
                } else {
                    scatter_direction
                },
            )
            .with_time(_r_in.time),
        ))
    }
}

#[derive(Clone, Copy)]
pub struct Metal {
    pub albedo: Vec3,
    pub fuzz: f32,
}

impl Metal {
    fn scatter(&self, r_in: Ray, rec: &HitRecord) -> Option<(Vec3, Ray)> {
        let reflected = r_in.direction.reflect(rec.normal);
        let scattered = Ray::new(
            rec.p,
            reflected.normalize() + (self.fuzz * random_unit_vector()),
        )
        .with_time(r_in.time);
        if scattered.direction.dot(rec.normal) > 0.0 {
            Some((self.albedo, scattered))
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
pub struct Dielectric {
    pub refraction_index: f32,
}

fn reflectance(cosine: f32, refraction_index: f32) -> f32 {
    let mut r0 = (1.0 - refraction_index) / (1.0 + refraction_index);
    r0 *= r0;
    r0 + (1.0 - r0) * (1.0 - cosine).powi(5)
}

impl Dielectric {
    fn scatter(&self, r_in: Ray, rec: &HitRecord) -> Option<(Vec3, Ray)> {
        let ri = if rec.front_face {
            1.0 / self.refraction_index
        } else {
            self.refraction_index
        };

        let unit_direction = r_in.direction.normalize();

        let cos_theta = (-unit_direction.dot(rec.normal)).min(1.0);

        let direction = if reflectance(cos_theta, ri) > rand_float() {
            unit_direction.reflect(rec.normal)
        } else {
            let refracted = unit_direction.refract(rec.normal, ri);
            if refracted.length_squared() > 0.0 {
                refracted
            } else {
                unit_direction.reflect(rec.normal)
            }
        };

        // let refracted = r_in.direction.normalize().refract(rec.normal, ri);
        Some((Vec3::ONE, Ray::new(rec.p, direction).with_time(r_in.time)))
    }
}

#[derive(Clone, Copy)]
pub enum Material {
    Lambertian(Lambertian),
    Metal(Metal),
    Dielectric(Dielectric),
}

impl Material {
    #[inline]
    pub fn scatter(&self, r_in: Ray, rec: &HitRecord) -> Option<(Vec3, Ray)> {
        match self {
            Material::Lambertian(m) => m.scatter(r_in, rec),
            Material::Metal(m) => m.scatter(r_in, rec),
            Material::Dielectric(m) => m.scatter(r_in, rec),
        }
    }
}
