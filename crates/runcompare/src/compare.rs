// ABOUTME: Pure comparisons between a run and the reference run: checkpoint deltas, signed time text, and a compact
// ABOUTME: description of every input's state at one tick, so the module's UI stays thin and these stay tested.

use tmreplay::track::{Channel, InputTrack};
use tmreplay::Checkpoint;

/// Each checkpoint's time minus the reference's at the same checkpoint, in ms; None where either has no time
pub fn checkpoint_deltas(reference: &[Checkpoint], run: &[Checkpoint]) -> Vec<Option<i32>> {
    run.iter().enumerate().map(|(i, c)| Some(c.time_ms? - reference.get(i)?.time_ms?)).collect()
}

/// A signed time in seconds to the hundredth: "+0.04" behind the reference, "-0.12" ahead of it
pub fn delta_text(ms: i32) -> String {
    let hundredths = (ms as f64 / 10.0).round() as i64;
    let sign = if hundredths < 0 { '-' } else { '+' };
    format!("{sign}{}.{:02}", hundredths.abs() / 100, hundredths.abs() % 100)
}

/// Every input at one tick, such as "steer L 45%, gas, brake" or "no inputs"
pub fn inputs_at(track: &InputTrack, at: i32) -> String {
    let steer = track.steer_at(at);
    let mut parts = Vec::new();
    if steer != 0.0 {
        let side = if steer < 0.0 { "L" } else { "R" };
        parts.push(if steer.abs() < 1.0 { format!("steer {side} {}%", (steer.abs() * 100.0).round()) } else { format!("steer {side}") });
    }
    for channel in [Channel::Gas, Channel::Brake] {
        if track.value_at(channel, at) > 0.0 {
            parts.push(channel.label().to_lowercase());
        }
    }
    if parts.is_empty() {
        "no inputs".into()
    } else {
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tmreplay::{Input, InputValue};

    fn button(time_ms: i32, name: &str, pressed: bool) -> Input {
        Input { time_ms, name: name.into(), value: InputValue::Pressed(pressed) }
    }

    fn checkpoints(times: &[Option<i32>]) -> Vec<Checkpoint> {
        times.iter().map(|&time_ms| Checkpoint { time_ms, stunts_score: 0 }).collect()
    }

    #[test]
    fn checkpoint_deltas_skip_missing_times_and_extra_checkpoints() {
        let reference = checkpoints(&[Some(1000), None, Some(3000)]);
        let run = checkpoints(&[Some(1040), Some(2000), Some(2900), Some(4000)]);
        assert_eq!(checkpoint_deltas(&reference, &run), [Some(40), None, Some(-100), None]);
    }

    #[test]
    fn deltas_read_as_signed_hundredths() {
        assert_eq!(delta_text(40), "+0.04");
        assert_eq!(delta_text(-120), "-0.12");
        assert_eq!(delta_text(0), "+0.00");
        assert_eq!(delta_text(-4), "+0.00");
        assert_eq!(delta_text(61_230), "+61.23");
    }

    #[test]
    fn describes_the_inputs_held_at_a_tick() {
        let inputs = [button(0, "Accelerate", true), button(100, "SteerLeft", true), button(200, "Accelerate", false)];
        let track = InputTrack::new(&inputs, 1000).expect("inputs make a track");
        assert_eq!(inputs_at(&track, 50), "gas");
        assert_eq!(inputs_at(&track, 150), "steer L, gas");
        assert_eq!(inputs_at(&track, 250), "steer L");
    }
}
