use rune::Cx;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnimationSpeed(u8);

impl Default for AnimationSpeed {
    fn default() -> Self {
        Self(10)
    }
}

impl AnimationSpeed {
    /// Tenths of normal speed, from disabled (0) to triple speed (30).
    pub fn from_tenths(value: u8) -> Self {
        Self(value.min(30))
    }
    pub fn disabled(self) -> bool {
        self.0 == 0
    }

    pub fn factor(self) -> f32 {
        f32::from(self.0) / 10.
    }

    pub fn configure<S>(self, cx: &mut Cx<S>) {
        cx.reduced_motion(self.0 == 0 || cx.system_reduced_motion());
        cx.time_scale(if self.0 == 0 { 1. } else { self.factor() });
    }

    pub fn duration(self, ms: u64) -> Duration {
        if self.0 == 0 {
            Duration::ZERO
        } else {
            Duration::from_millis(ms).div_f32(self.factor())
        }
    }
}

pub(crate) fn animation_progress(elapsed: Duration, duration: Duration) -> f32 {
    if duration.is_zero() {
        1.
    } else {
        (elapsed.as_secs_f32() / duration.as_secs_f32()).min(1.)
    }
}
