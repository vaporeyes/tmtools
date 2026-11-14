// ABOUTME: Where each wheel slid on the ground (runs of samples whose sliding and grounded bits are both set for it), and
// ABOUTME: the slip angle: how far the car's nose points from where it travels, the measure of a speed slide.

use crate::Sample;

/// Below this speed across the car's floor the direction of travel is noise, so the slip angle reads as zero
const SLIP_MIN_KMH: f32 = 10.0;

/// One wheel sliding on the ground over samples start..=end. Wheels are numbered as in Sample's masks: 0 FL, 1 FR,
/// 2 RR, 3 RL
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WheelSlide {
    pub wheel: usize,
    pub start: usize,
    pub end: usize,
}

/// Every wheel's slides, wheel by wheel, each wheel's in time order
pub fn wheel_slides(samples: &[Sample]) -> Vec<WheelSlide> {
    let mut slides = Vec::new();
    for wheel in 0..4 {
        let bit = 1u8 << wheel;
        let mut start = None;
        for (i, s) in samples.iter().enumerate() {
            match (s.sliding & s.grounded & bit != 0, start) {
                (true, None) => start = Some(i),
                (false, Some(a)) => {
                    slides.push(WheelSlide { wheel, start: a, end: i - 1 });
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(a) = start {
            slides.push(WheelSlide { wheel, start: a, end: samples.len() - 1 });
        }
    }
    slides
}

/// Wheel names in mask order, for labels
pub const WHEEL_NAMES: [&str; 4] = ["FL", "FR", "RR", "RL"];

/// The slip angle in degrees, measured across the car's floor: positive when the car travels to the right of its nose
/// (the nose points left of the travel), negative to the left. Zero when the car barely moves across its floor, as
/// when standing still or falling flat.
pub fn slip_angle_deg(s: &Sample) -> f32 {
    // The velocity in the car's frame, rotated by the inverse of the car's rotation: v + w t + q x t, t = 2 q x v
    let (qx, qy, qz, w) = (-s.rotation.x, -s.rotation.y, -s.rotation.z, s.rotation.w);
    let v = s.velocity;
    let t = [2.0 * (qy * v.z - qz * v.y), 2.0 * (qz * v.x - qx * v.z), 2.0 * (qx * v.y - qy * v.x)];
    let local_x = v.x + w * t[0] + (qy * t[2] - qz * t[1]);
    let local_z = v.z + w * t[2] + (qx * t[1] - qy * t[0]);
    if local_x.hypot(local_z) * 3.6 < SLIP_MIN_KMH {
        return 0.0;
    }
    // The car's nose is +z and its left +x, so travel to the right has negative x
    (-local_x).atan2(local_z).to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(sliding: u8, grounded: u8) -> Sample {
        Sample { sliding, grounded, ..Default::default() }
    }

    #[test]
    fn a_wheel_slides_while_it_slides_on_the_ground() {
        // FL slides over samples 1 and 2; at 3 it still slides but is in the air; RL slides from 2 to the end
        let samples = [sample(0b0000, 0b1111), sample(0b0001, 0b1111), sample(0b1001, 0b1111), sample(0b1001, 0b1110), sample(0b1000, 0b1111)];
        assert_eq!(wheel_slides(&samples), [WheelSlide { wheel: 0, start: 1, end: 2 }, WheelSlide { wheel: 3, start: 2, end: 4 }]);
    }

    fn moving(velocity: [f32; 3], rotation: crate::Quat) -> Sample {
        let [x, y, z] = velocity;
        Sample { velocity: crate::Vec3 { x, y, z }, rotation, speed_kmh: (x * x + y * y + z * z).sqrt() * 3.6, ..Default::default() }
    }

    #[test]
    fn slip_angle_is_the_travel_across_the_nose() {
        let straight = crate::Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        assert!(slip_angle_deg(&moving([0.0, 0.0, 30.0], straight)).abs() < 1e-4);
        // Travelling forward and to the right (-x) of the nose, then to the left
        assert!((slip_angle_deg(&moving([-20.0, 0.0, 20.0], straight)) - 45.0).abs() < 1e-4);
        assert!((slip_angle_deg(&moving([20.0, 0.0, 20.0], straight)) + 45.0).abs() < 1e-4);
        // A car turned a quarter left points along +x; travelling that way it doesn't slip, and up a slope still doesn't
        let h = std::f32::consts::FRAC_1_SQRT_2;
        let turned = crate::Quat { x: 0.0, y: h, z: 0.0, w: h };
        assert!(slip_angle_deg(&moving([30.0, 0.0, 0.0], turned)).abs() < 1e-3);
        assert!(slip_angle_deg(&moving([30.0, 10.0, 0.0], turned)).abs() < 1e-3);
        // Standing still reads zero, whatever the noise, and so does falling with little speed across the floor
        assert_eq!(slip_angle_deg(&moving([1.0, 0.0, -1.0], straight)), 0.0);
        assert_eq!(slip_angle_deg(&moving([-0.3, -6.0, 1.1], straight)), 0.0);
    }

    #[test]
    fn nothing_slides_without_samples_or_grip_loss() {
        assert!(wheel_slides(&[]).is_empty());
        assert!(wheel_slides(&[sample(0, 0b1111), sample(0b1111, 0)]).is_empty());
    }
}
