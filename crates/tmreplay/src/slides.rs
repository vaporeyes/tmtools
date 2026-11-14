// ABOUTME: Where each wheel slid on the ground, the car's slides (any wheel sliding, short grips merged) with their speeds
// ABOUTME: and peak slip angle, and the slip angle itself: how far the nose points from where the car travels.

use crate::gap::{position_at, rotation_at};
use crate::{Quat, Sample, Vec3};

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

/// Sliding samples less than this apart belong to one slide, so a wheel catching grip for a moment doesn't split it
pub const SLIDE_MERGE_MS: i32 = 250;

/// The car sliding: from the first sample with a wheel sliding on the ground to the first sample after its last one
#[derive(Debug, Clone, PartialEq)]
pub struct Slide {
    pub start_ms: i32,
    /// When every wheel was seen gripping again, or the last sample
    pub end_ms: i32,
    /// Every wheel that slid on the ground during it, as Sample's masks
    pub wheels: u8,
    pub entry_kmh: f32,
    pub exit_kmh: f32,
    /// The slip angle furthest from zero, signed as slip_angle_deg, and when
    pub peak_slip_deg: f32,
    pub peak_slip_at_ms: i32,
}

impl Slide {
    pub fn span_ms(&self) -> i32 {
        self.end_ms - self.start_ms
    }

    /// Positive when the car came out faster than it went in
    pub fn speed_change_kmh(&self) -> f32 {
        self.exit_kmh - self.entry_kmh
    }

    /// A slide that gained speed
    pub fn is_speed_slide(&self) -> bool {
        self.speed_change_kmh() > 0.0
    }

    /// "FL FR" for the wheels that slid
    pub fn wheel_names(&self) -> String {
        (0..4).filter(|w| self.wheels & (1 << w) != 0).map(|w| WHEEL_NAMES[w]).collect::<Vec<_>>().join(" ")
    }
}

/// The run's slides in time order
pub fn slides(samples: &[Sample]) -> Vec<Slide> {
    // Sample index ranges with a wheel sliding on the ground, merged across short gaps
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for (i, s) in samples.iter().enumerate().filter(|(_, s)| s.sliding & s.grounded != 0) {
        match ranges.last_mut() {
            Some(r) if s.time_ms - samples[r.1].time_ms < SLIDE_MERGE_MS => r.1 = i,
            _ => ranges.push((i, i)),
        }
    }
    ranges
        .into_iter()
        .map(|(first, last)| {
            let after = (last + 1).min(samples.len() - 1);
            let during = &samples[first..=last];
            let peak = during.iter().max_by(|a, b| slip_angle_deg(a).abs().total_cmp(&slip_angle_deg(b).abs())).expect("ranges are never empty");
            Slide {
                start_ms: samples[first].time_ms,
                end_ms: samples[after].time_ms,
                wheels: during.iter().fold(0, |w, s| w | (s.sliding & s.grounded)),
                entry_kmh: samples[first].speed_kmh,
                exit_kmh: samples[after].speed_kmh,
                peak_slip_deg: slip_angle_deg(peak),
                peak_slip_at_ms: peak.time_ms,
            }
        })
        .collect()
}

/// Where the Stadium car's wheels (FL, FR, RR, RL) touch the ground in car space (x left, y up, z forward), as its
/// rigged model places them; for drawing skidmarks without the model
pub const STADIUM_WHEEL_CONTACTS: [[f32; 3]; 4] = [[0.74, 0.0, 1.78], [-0.74, 0.0, 1.78], [-0.885, 0.0, -1.21], [0.885, 0.0, -1.21]];

/// A skidmark's cross-section as (fraction of its width, opacity), from TMF's Vehicles/Media/Texture/GrassMarkFenceIntens:
/// dark at both edges, falling over the outer 8% to a faint fill. The texture doesn't vary along the mark, so shading a
/// strip across by this profile looks the same as texturing it
pub const SKID_PROFILE: [(f32, f32); 10] = [(0.0, 1.0), (0.02, 0.85), (0.043, 0.565), (0.066, 0.31), (0.082, 0.18), (0.918, 0.18), (0.934, 0.31), (0.957, 0.565), (0.98, 0.85), (1.0, 1.0)];

/// SKID_PROFILE with each dark edge at least min_edge of the width (a fraction; the edges meet at the center past a
/// half), for marks too narrow where they're drawn to show the texture's thin edges
pub fn skid_profile(min_edge: f32) -> [(f32, f32); 10] {
    // Where the fill starts, as a fraction of the width in from an edge
    let fill = SKID_PROFILE.iter().map(|&(f, _)| f).filter(|&f| f < 0.5).fold(0.0, f32::max);
    let stretch = (min_edge / fill).max(1.0);
    SKID_PROFILE.map(|(f, opacity)| {
        let in_from_edge = (f.min(1.0 - f) * stretch).min(0.5);
        (if f < 0.5 { in_from_edge } else { 1.0 - in_from_edge }, opacity)
    })
}

/// v rotated by q
fn rotate(q: Quat, v: Vec3) -> Vec3 {
    // v + w t + q x t, with t = 2 q x v
    let t = [2.0 * (q.y * v.z - q.z * v.y), 2.0 * (q.z * v.x - q.x * v.z), 2.0 * (q.x * v.y - q.y * v.x)];
    Vec3 { x: v.x + q.w * t[0] + (q.y * t[2] - q.z * t[1]), y: v.y + q.w * t[1] + (q.z * t[0] - q.x * t[2]), z: v.z + q.w * t[2] + (q.x * t[1] - q.y * t[0]) }
}

/// Where a wheel of the Stadium car touched the ground at time_ms, in the world
pub fn wheel_contact_at(samples: &[Sample], time_ms: f32, wheel: usize) -> Option<Vec3> {
    let (p, q) = (position_at(samples, time_ms)?, rotation_at(samples, time_ms)?);
    let [x, y, z] = STADIUM_WHEEL_CONTACTS[wheel];
    let offset = rotate(q, Vec3 { x, y, z });
    Some(Vec3 { x: p.x + offset.x, y: p.y + offset.y, z: p.z + offset.z })
}

/// Wheel names in mask order, for labels
pub const WHEEL_NAMES: [&str; 4] = ["FL", "FR", "RR", "RL"];

/// The slip angle in degrees, measured across the car's floor: positive when the car travels to the right of its nose
/// (the nose points left of the travel), negative to the left. Zero when the car barely moves across its floor, as
/// when standing still or falling flat.
pub fn slip_angle_deg(s: &Sample) -> f32 {
    // The velocity in the car's frame, rotated by the inverse of the car's rotation
    let q = s.rotation;
    let local = rotate(Quat { x: -q.x, y: -q.y, z: -q.z, w: q.w }, s.velocity);
    let (local_x, local_z) = (local.x, local.z);
    if local_x.hypot(local_z) * 3.6 < SLIP_MIN_KMH {
        return 0.0;
    }
    // The car's nose is +z and its left +x, so travel to the right has negative x
    (-local_x).atan2(local_z).to_degrees()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skid_profiles_widen_thin_edges_up_to_the_center() {
        assert_eq!(skid_profile(0.0), SKID_PROFILE);
        let wide = skid_profile(0.2);
        assert!((wide[4].0 - 0.2).abs() < 1e-6 && (wide[5].0 - 0.8).abs() < 1e-6, "{wide:?}");
        assert!(wide.windows(2).all(|w| w[0].0 <= w[1].0) && wide.iter().zip(SKID_PROFILE).all(|(a, b)| a.1 == b.1));
        let narrow = skid_profile(0.9);
        assert!(narrow[4..6].iter().all(|&(f, _)| f == 0.5), "{narrow:?}");
    }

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
    fn slides_merge_short_grips_and_end_when_the_car_grips_again() {
        // 100 ms apart, speeding up 10 km/h a sample. FL slides at 1 and 2, RR at 4 (one gripping sample between merges);
        // then grip from 5 to 7 splits off RL's slide at 8, which runs to the end
        let speeding = |i: i32, sliding: u8| Sample { time_ms: i * 100, speed_kmh: 100.0 + i as f32 * 10.0, sliding, grounded: 0b1111, ..Default::default() };
        let masks = [0, 0b0001, 0b0001, 0, 0b0100, 0, 0, 0, 0b1000];
        let samples: Vec<Sample> = masks.iter().enumerate().map(|(i, &m)| speeding(i as i32, m)).collect();
        let found = slides(&samples);
        assert_eq!(found.len(), 2);
        let first = &found[0];
        assert_eq!((first.start_ms, first.end_ms, first.span_ms(), first.wheel_names()), (100, 500, 400, "FL RR".to_owned()));
        assert_eq!((first.entry_kmh, first.exit_kmh, first.is_speed_slide()), (110.0, 150.0, true));
        assert_eq!((found[1].start_ms, found[1].end_ms, found[1].wheel_names()), (800, 800, "RL".to_owned()));
    }

    #[test]
    fn a_slide_reports_its_largest_slip_angle_with_its_sign() {
        let straight = crate::Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        let at = |t: i32, v: [f32; 3]| Sample { time_ms: t, sliding: 0b0011, grounded: 0b1111, ..moving(v, straight) };
        let found = slides(&[at(0, [-5.0, 0.0, 30.0]), at(100, [20.0, 0.0, 20.0]), at(200, [-10.0, 0.0, 30.0])]);
        assert!((found[0].peak_slip_deg + 45.0).abs() < 1e-4 && found[0].peak_slip_at_ms == 100, "{:?}", found[0]);
    }

    #[test]
    fn wheel_contacts_turn_with_the_car() {
        let at = |rotation: Quat| [Sample { position: Vec3 { x: 10.0, y: 2.0, z: 5.0 }, rotation, ..Default::default() }];
        let straight = at(Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 });
        let fl = wheel_contact_at(&straight, 0.0, 0).unwrap();
        assert!((fl.x - 10.74).abs() < 1e-5 && (fl.y - 2.0).abs() < 1e-5 && (fl.z - 6.78).abs() < 1e-5, "{fl:?}");
        // Turned a quarter left, the nose points along +x and the left side along -z
        let h = std::f32::consts::FRAC_1_SQRT_2;
        let fl = wheel_contact_at(&at(Quat { x: 0.0, y: h, z: 0.0, w: h }), 0.0, 0).unwrap();
        assert!((fl.x - 11.78).abs() < 1e-5 && (fl.z - 4.26).abs() < 1e-5, "{fl:?}");
        assert!(wheel_contact_at(&[], 0.0, 0).is_none());
    }

    #[test]
    fn nothing_slides_without_samples_or_grip_loss() {
        assert!(wheel_slides(&[]).is_empty());
        assert!(slides(&[]).is_empty());
        assert!(wheel_slides(&[sample(0, 0b1111), sample(0b1111, 0)]).is_empty());
    }
}
