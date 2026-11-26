use crate::color::Color;
use crate::ray::{HitRecord, Ray};
use crate::vector::Vec3;

pub const T_MIN: f64 = 1e-4;

pub trait Shape: Send + Sync {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord>;
}

#[derive(Clone, Copy, Debug)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub color: Color,
}

impl Shape for Sphere {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let offset = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = offset.dot(ray.direction);
        let c = offset.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return None;
        }
        let root_delta = discriminant.sqrt();
        let mut root = (-half_b - root_delta) / a;
        if root < t_min || root > t_max {
            root = (-half_b + root_delta) / a;
            if root < t_min || root > t_max {
                return None;
            }
        }
        let point = ray.at(root);
        Some(HitRecord::new(
            ray,
            point,
            (point - self.center) / self.radius,
            root,
            self.color,
        ))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Color,
}

impl Shape for Plane {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let denominator = self.normal.dot(ray.direction);
        if denominator.abs() < 1e-12 {
            return None;
        }
        let t = (self.point - ray.origin).dot(self.normal) / denominator;
        if t < t_min || t > t_max {
            return None;
        }
        Some(HitRecord::new(
            ray,
            ray.at(t),
            self.normal.normalized(),
            t,
            self.color,
        ))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cube {
    pub center: Vec3,
    pub half_size: Vec3,
    pub rotation_y: f64,
    pub color: Color,
}

impl Cube {
    fn bounds(&self) -> (Vec3, Vec3) {
        (self.center - self.half_size, self.center + self.half_size)
    }
}

impl Shape for Cube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let local_origin = (ray.origin - self.center).rotate_y_inverse(self.rotation_y);
        let local_direction = ray.direction.rotate_y_inverse(self.rotation_y);
        let (minimum, maximum) = self.bounds();
        let minimum = minimum - self.center;
        let maximum = maximum - self.center;
        let mut near = f64::NEG_INFINITY;
        let mut far = f64::INFINITY;
        let mut near_normal = Vec3::ZERO;
        let mut far_normal = Vec3::ZERO;

        for axis in 0..3 {
            let origin = local_origin.component(axis);
            let direction = local_direction.component(axis);
            let min = minimum.component(axis);
            let max = maximum.component(axis);
            if direction.abs() < 1e-12 {
                if origin < min || origin > max {
                    return None;
                }
                continue;
            }
            let mut t0 = (min - origin) / direction;
            let mut t1 = (max - origin) / direction;
            let mut normal0 = axis_normal(axis, -1.0);
            let mut normal1 = axis_normal(axis, 1.0);
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
                std::mem::swap(&mut normal0, &mut normal1);
            }
            if t0 > near {
                near = t0;
                near_normal = normal0;
            }
            if t1 < far {
                far = t1;
                far_normal = normal1;
            }
            if near > far {
                return None;
            }
        }

        let (t, local_normal) = if near >= t_min {
            (near, near_normal)
        } else {
            (far, far_normal)
        };
        if t < t_min || t > t_max {
            return None;
        }
        let normal = local_normal.rotate_y(self.rotation_y);
        Some(HitRecord::new(ray, ray.at(t), normal, t, self.color))
    }
}

fn axis_normal(axis: usize, sign: f64) -> Vec3 {
    match axis {
        0 => Vec3::new(sign, 0.0, 0.0),
        1 => Vec3::new(0.0, sign, 0.0),
        _ => Vec3::new(0.0, 0.0, sign),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Cylinder {
    pub center: Vec3,
    pub radius: f64,
    pub height: f64,
    pub rotation_y: f64,
    pub color: Color,
}

impl Shape for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let origin = (ray.origin - self.center).rotate_y_inverse(self.rotation_y);
        let direction = ray.direction.rotate_y_inverse(self.rotation_y);
        let half_height = self.height * 0.5;
        let mut closest = t_max;
        let mut hit_data = None;

        let a = direction.x * direction.x + direction.z * direction.z;
        if a > 1e-12 {
            let half_b = origin.x * direction.x + origin.z * direction.z;
            let c = origin.x * origin.x + origin.z * origin.z - self.radius * self.radius;
            let discriminant = half_b * half_b - a * c;
            if discriminant >= 0.0 {
                let root_delta = discriminant.sqrt();
                for t in [(-half_b - root_delta) / a, (-half_b + root_delta) / a] {
                    let y = origin.y + t * direction.y;
                    if t >= t_min && t <= closest && y >= -half_height && y <= half_height {
                        let point = origin + t * direction;
                        closest = t;
                        hit_data = Some((t, Vec3::new(point.x, 0.0, point.z).normalized()));
                    }
                }
            }
        }

        if direction.y.abs() > 1e-12 {
            for (cap_y, normal_y) in [(-half_height, -1.0), (half_height, 1.0)] {
                let t = (cap_y - origin.y) / direction.y;
                let point = origin + t * direction;
                if t >= t_min
                    && t <= closest
                    && point.x * point.x + point.z * point.z <= self.radius * self.radius
                {
                    closest = t;
                    hit_data = Some((t, Vec3::new(0.0, normal_y, 0.0)));
                }
            }
        }

        let (t, local_normal) = hit_data?;
        Some(HitRecord::new(
            ray,
            ray.at(t),
            local_normal.rotate_y(self.rotation_y),
            t,
            self.color,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Cube, Cylinder, Plane, Shape, Sphere, T_MIN};
    use crate::color::Color;
    use crate::ray::Ray;
    use crate::vector::Vec3;

    fn ray(origin: Vec3, direction: Vec3) -> Ray {
        Ray::new(origin, direction)
    }

    fn material() -> Color {
        Color::WHITE
    }

    #[test]
    fn sphere_hits_misses_and_accepts_tangent() {
        let sphere = Sphere {
            center: Vec3::ZERO,
            radius: 1.0,
            color: material(),
        };
        assert!(sphere
            .hit(
                &ray(Vec3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)),
                T_MIN,
                10.0
            )
            .is_some());
        assert!(sphere
            .hit(
                &ray(Vec3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 1.0, 0.0)),
                T_MIN,
                10.0
            )
            .is_none());
        let tangent = ray(Vec3::new(1.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0));
        assert!(sphere.hit(&tangent, T_MIN, 10.0).is_some());
    }

    #[test]
    fn plane_hits_and_rejects_parallel_rays() {
        let plane = Plane {
            point: Vec3::ZERO,
            normal: Vec3::new(0.0, 1.0, 0.0),
            color: material(),
        };
        assert!(plane
            .hit(
                &ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, -1.0, 0.0)),
                T_MIN,
                10.0
            )
            .is_some());
        assert!(plane
            .hit(
                &ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
                T_MIN,
                10.0
            )
            .is_none());
    }

    #[test]
    fn cube_hits_misses_tangents_and_rotation() {
        let cube = Cube {
            center: Vec3::ZERO,
            half_size: Vec3::new(1.0, 1.0, 1.0),
            rotation_y: 0.0,
            color: material(),
        };
        assert!(cube
            .hit(
                &ray(Vec3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)),
                T_MIN,
                10.0
            )
            .is_some());
        assert!(cube
            .hit(
                &ray(Vec3::new(2.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)),
                T_MIN,
                10.0
            )
            .is_none());
        assert!(cube
            .hit(
                &ray(Vec3::new(1.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)),
                T_MIN,
                10.0
            )
            .is_some());
        let rotated = Cube {
            rotation_y: 0.3,
            ..cube
        };
        assert!(rotated
            .hit(
                &ray(Vec3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)),
                T_MIN,
                10.0
            )
            .is_some());
    }

    #[test]
    fn cylinder_body_caps_misses_and_tangents() {
        let cylinder = Cylinder {
            center: Vec3::ZERO,
            radius: 1.0,
            height: 2.0,
            rotation_y: 0.0,
            color: material(),
        };
        assert!(cylinder
            .hit(
                &ray(Vec3::new(0.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)),
                T_MIN,
                10.0
            )
            .is_some());
        assert!(cylinder
            .hit(
                &ray(Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.0, -1.0, 0.0)),
                T_MIN,
                10.0
            )
            .is_some());
        assert!(cylinder
            .hit(
                &ray(Vec3::new(2.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)),
                T_MIN,
                10.0
            )
            .is_none());
        assert!(cylinder
            .hit(
                &ray(Vec3::new(1.0, 0.0, -3.0), Vec3::new(0.0, 0.0, 1.0)),
                T_MIN,
                10.0
            )
            .is_some());
    }
}
