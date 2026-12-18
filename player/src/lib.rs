#[cfg(target_arch = "wasm32")]
mod browser;

const BPM: f64 = 100.0;
const DISPLAY: f64 = FINISHES.len() as f64;
const FINISHES: [&str; 6] = [
    "#ff5346", "#639dea", "#95af72", "#c38b65", "#e4e0db", "#858894",
];
const ACCENTS: [&str; 6] = [
    "#ffcc54", "#ff586a", "#55d9ff", "#c098ff", "#63e6af", "#ff8056",
];

#[derive(Clone, Copy, PartialEq)]
pub struct Overlay {
    pub approach: f64,
    pub upper: f64,
    pub previous: &'static str,
    pub next: &'static str,
    pub swap: bool,
    pub any: bool,
    pub roll: f64,
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn overlay(time: f64) -> Overlay {
    let beat = time / (60.0 / BPM);
    let last = FINISHES.len() + ACCENTS.len() - 1;
    let cut = ((beat + 0.5) as usize).clamp(1, last);
    let phase = beat - cut as f64 + 0.5;
    // Keep moving even when a face is centered between two cuts.
    let roll = 0.2 * phase + 0.8 * ease(ease(phase));
    let color = |i: usize| {
        if i < FINISHES.len() {
            FINISHES[i]
        } else {
            ACCENTS[i - FINISHES.len()]
        }
    };
    Overlay {
        approach: ease(beat / (DISPLAY - 0.5)),
        upper: ease(beat - DISPLAY + 0.5),
        previous: color(cut - 1),
        next: color(cut),
        swap: cut == FINISHES.len(),
        any: beat >= DISPLAY,
        roll,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_turns_to_the_rear_before_the_first_interface() {
        assert_eq!(overlay(0.0).approach, 0.0);
        assert_eq!(overlay(99.0 / 60.0).approach, 0.5);
        let rear = overlay(198.0 / 60.0);
        assert_eq!(rear.approach, 1.0);
        assert_eq!(rear.previous, FINISHES[5]);
        assert_eq!(rear.roll, 0.0);
        assert_eq!(rear.upper, 0.0);
        assert!(!overlay(215.0 / 60.0).any);
        let photo = overlay(216.0 / 60.0);
        assert!(photo.swap);
        assert!(photo.any);
        assert_eq!(photo.approach, 1.0);
        assert_eq!(photo.upper, 0.5);
        assert_eq!(photo.next, ACCENTS[0]);
    }

    #[test]
    fn every_cut_rolls_for_one_beat_including_the_word_change() {
        let colors = [FINISHES, ACCENTS].concat();
        for (i, pair) in colors.windows(2).enumerate() {
            let frame = (i + 1) * 36;
            let cue = overlay(frame as f64 / 60.0);
            assert_eq!([cue.previous, cue.next], pair);
            assert!((cue.roll - 0.5).abs() < 1e-9);
            assert_eq!(cue.swap, i == 5);
            let mut last = -1.0;
            for f in frame - 18..frame + 18 {
                let roll = overlay(f as f64 / 60.0).roll;
                assert!(roll > last);
                last = roll;
            }
        }
    }
}
