use crate::{content::progress_track, space};
use rune::{Color, Curve, Easing, El, el};
use rune_kit::Kit;

pub struct SegmentedBar {
    key: String,
    segments: Vec<(f64, Color)>,
}

/// A proportional bar. Keep segments in a stable order to animate changes in their shares.
/// Label the returned element or hide it from accessibility when a legend provides the values.
pub fn segmented_bar(key: impl Into<String>) -> SegmentedBar {
    SegmentedBar {
        key: key.into(),
        segments: Vec::new(),
    }
}

impl SegmentedBar {
    /// Non-positive and non-finite weights occupy no space.
    pub fn segment(mut self, weight: f64, color: Color) -> Self {
        let weight = if weight.is_finite() {
            weight.max(0.)
        } else {
            0.
        };
        self.segments.push((weight, color));
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let mut track = progress_track(k).key(self.key).clip_rounded(space::XS);
        // Scaling by the largest weight keeps the sum of flex factors at least one
        // without summing potentially very large inputs.
        let max = self.segments.iter().map(|s| s.0).fold(0., f64::max);
        for (i, (weight, color)) in self.segments.into_iter().enumerate() {
            let grow = if max > 0. { (weight / max) as f32 } else { 0. };
            track = track.child(
                el().key(format!("segment-{i}"))
                    .grow(grow)
                    .h_full()
                    .fill(color)
                    .frame_motion(Curve::tween(0.26, Easing::EASE_IN_OUT)),
            );
        }
        track
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn factors(weights: &[f64]) -> Vec<f32> {
        let k = crate::kit(false);
        let mut bar = segmented_bar("test");
        for &weight in weights {
            bar = bar.segment(weight, k.c.text_accent);
        }
        bar.build(&k)
            .children
            .iter()
            .map(|child| child.style.flex_grow())
            .collect()
    }

    #[test]
    fn preserves_proportions_and_zero_slots() {
        assert_eq!(factors(&[0.125, 0., 0.25]), [0.5, 0., 1.]);
        assert_eq!(factors(&[f64::MAX, f64::MAX]), [1., 1.]);
    }

    #[test]
    fn empty_or_invalid_weights_leave_the_track_empty() {
        assert!(factors(&[]).is_empty());
        assert_eq!(factors(&[0., -1., f64::NAN, f64::INFINITY]), [0.; 4]);
    }
}
