// ABOUTME: Where each wheel slid on the ground: runs of consecutive samples whose sliding and grounded bits are both
// ABOUTME: set for that wheel. Skidmarks are drawn along these.

use crate::Sample;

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

    #[test]
    fn nothing_slides_without_samples_or_grip_loss() {
        assert!(wheel_slides(&[]).is_empty());
        assert!(wheel_slides(&[sample(0, 0b1111), sample(0b1111, 0)]).is_empty());
    }
}
