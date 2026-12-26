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

#[derive(Default)]
pub(crate) struct ValueMotion(Option<(std::time::Instant, f32)>);

impl ValueMotion {
    pub fn position(&self, target: f32, speed: AnimationSpeed) -> f32 {
        let Some((start, from)) = self.0 else {
            return target;
        };
        let t = animation_progress(start.elapsed(), speed.duration(260));
        if t >= 1. {
            return target;
        }
        from + (target - from) * rune::Easing::EASE_IN_OUT.eval(t)
    }

    pub fn start(&mut self, previous: f32, speed: AnimationSpeed) {
        self.0 = (!speed.disabled())
            .then(|| (std::time::Instant::now(), self.position(previous, speed)));
    }

    pub fn poll(&mut self, speed: AnimationSpeed) -> bool {
        let Some((start, _)) = self.0 else {
            return false;
        };
        if start.elapsed() >= speed.duration(260) {
            self.0 = None;
        }
        true
    }
}

#[derive(Default)]
pub struct ProgressMotion {
    target: Option<f32>,
    motion: ValueMotion,
}

impl ProgressMotion {
    pub fn poll(&mut self, value: Option<f32>, speed: AnimationSpeed) -> bool {
        let next = value.filter(|v| v.is_finite()).map(|v| v.clamp(0., 1.));
        if self.target != next {
            match (self.target, next) {
                (Some(previous), Some(_)) => self.motion.start(previous, speed),
                _ => self.motion = ValueMotion::default(),
            }
            self.target = next;
        }
        self.motion.poll(speed)
    }

    pub fn ring(&self, k: &rune_kit::Kit, value: f32, speed: AnimationSpeed) -> rune::El {
        let target = if value.is_finite() {
            value.clamp(0., 1.)
        } else {
            0.
        };
        rune_kit::ProgressCircle::new(self.motion.position(target, speed))
            .size(20.)
            .color(k.c.border_active)
            .track_color(k.c.border_base)
            .build(k)
            .range_value(target.into(), 0., 1.)
            .a11y_value(format!("{:.0}%", target * 100.))
    }

    pub fn bar(
        &self,
        k: &rune_kit::Kit,
        value: Option<f32>,
        speed: AnimationSpeed,
        color: rune::Color,
    ) -> rune::El {
        let shown = value.map(|v| self.motion.position(v, speed));
        crate::content::progress_bar_color(k, value, shown, color)
    }
}
