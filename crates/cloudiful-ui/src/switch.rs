use crate::{AnimationSpeed, motion::animation_progress};
use rune::el;
use rune_kit::Kit;
use std::time::Instant;

#[derive(Default)]
pub struct SwitchMotion(Option<(Instant, f32)>);

impl SwitchMotion {
    fn progress(start: Instant, speed: AnimationSpeed) -> f32 {
        animation_progress(start.elapsed(), speed.duration(220))
    }

    fn position(&self, checked: bool, speed: AnimationSpeed) -> f32 {
        let target = if checked { 1. } else { 0. };
        let Some((start, from)) = self.0 else {
            return target;
        };
        from + (target - from) * rune::Easing::EASE_IN_OUT.eval(Self::progress(start, speed))
    }

    /// Call before changing the bound value. Reversals start at the current position.
    pub fn toggle(&mut self, checked: bool, speed: AnimationSpeed) {
        self.0 = Some((Instant::now(), self.position(checked, speed)));
    }

    /// Request another frame while this returns true.
    pub fn poll(&mut self, speed: AnimationSpeed) -> bool {
        let Some((start, _)) = self.0 else {
            return false;
        };
        if Self::progress(start, speed) >= 1. {
            self.0 = None;
        }
        true
    }

    pub fn control(
        &self,
        k: &Kit,
        key: impl Into<String>,
        checked: bool,
        speed: AnimationSpeed,
    ) -> rune_kit::headless::Switch {
        let p = self.position(checked, speed);
        let thumb = el()
            .key("thumb")
            .absolute(3. + 18. * p, 3.)
            .size(16., 16.)
            .radius(8.)
            .fill(k.c.knob)
            .motion(rune::Spring::NONE);
        let track = el()
            .key(key.into())
            .size(40., 22.)
            .radius(11.)
            .fill(k.c.layer_04.mix(k.c.text_accent, p))
            .motion(rune::Spring::NONE)
            .child(thumb);
        rune_kit::headless::Switch::new(checked, track)
    }
}
