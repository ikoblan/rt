use crate::ray::Ray;
use crate::vector::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    origin: Vec3,
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    pub fn look_at(
        origin: Vec3,
        target: Vec3,
        up: Vec3,
        vertical_fov_degrees: f64,
        aspect_ratio: f64,
    ) -> Self {
        let theta = vertical_fov_degrees.to_radians();
        let half_height = (theta / 2.0).tan();
        let half_width = aspect_ratio * half_height;
        let w = (origin - target).normalized();
        let u = up.cross(w).normalized();
        let v = w.cross(u);
        let horizontal = 2.0 * half_width * u;
        let vertical = 2.0 * half_height * v;
        let lower_left = origin - horizontal / 2.0 - vertical / 2.0 - w;
        Self {
            origin,
            lower_left,
            horizontal,
            vertical,
        }
    }

    pub fn ray_for_pixel(&self, x: usize, y: usize, width: usize, height: usize) -> Ray {
        let u = (x as f64 + 0.5) / width as f64;
        let v = 1.0 - (y as f64 + 0.5) / height as f64;
        Ray::new(
            self.origin,
            (self.lower_left + u * self.horizontal + v * self.vertical - self.origin).normalized(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Camera;
    use crate::vector::Vec3;

    #[test]
    fn camera_points_center_pixel_at_look_target() {
        let camera = Camera::look_at(
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            60.0,
            1.0,
        );
        let ray = camera.ray_for_pixel(0, 0, 1, 1);
        assert!((ray.direction.x).abs() < 1e-12);
        assert!((ray.direction.y).abs() < 1e-12);
        assert!(ray.direction.z < 0.0);
    }

    #[test]
    fn camera_moves_primary_ray_origin() {
        let camera = Camera::look_at(
            Vec3::new(6.0, 3.0, 5.0),
            Vec3::ZERO,
            Vec3::new(0.0, 1.0, 0.0),
            45.0,
            4.0 / 3.0,
        );
        let ray = camera.ray_for_pixel(0, 0, 2, 2);
        assert_eq!(ray.origin, Vec3::new(6.0, 3.0, 5.0));
        assert!((ray.direction.length() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn changing_camera_target_changes_primary_ray_direction() {
        let origin = Vec3::new(0.0, 0.0, 5.0);
        let up = Vec3::new(0.0, 1.0, 0.0);
        let forward = Camera::look_at(origin, Vec3::ZERO, up, 60.0, 1.0);
        let turned = Camera::look_at(origin, Vec3::new(2.0, 0.0, 0.0), up, 60.0, 1.0);
        let forward_ray = forward.ray_for_pixel(0, 0, 1, 1);
        let turned_ray = turned.ray_for_pixel(0, 0, 1, 1);
        assert_ne!(forward_ray.direction, turned_ray.direction);
        assert!(turned_ray.direction.x > forward_ray.direction.x);
    }
}
