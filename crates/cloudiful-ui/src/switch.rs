use crate::{AnimationSpeed, motion::ValueMotion};
use rune::el;
use rune_kit::Kit;

#[derive(Default)]
pub struct SwitchMotion(ValueMotion);

impl SwitchMotion {
    pub fn toggle(&mut self, checked: bool, speed: AnimationSpeed) {
        self.0.start(if checked { 1. } else { 0. }, speed);
    }

    pub fn poll(&mut self, speed: AnimationSpeed) -> bool {
        self.0.poll(speed)
    }

    pub fn control(
        &self,
        k: &Kit,
        key: impl Into<String>,
        checked: bool,
        speed: AnimationSpeed,
    ) -> rune_kit::headless::Switch {
        let p = self.0.position(if checked { 1. } else { 0. }, speed);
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
