use crate::{AnimationSpeed, motion::animation_progress};
use rune::{El, Tx, WakeKey};
use rune_kit::{Kit, Toast, ToastRegion};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const LIMIT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastOverflow {
    ReplaceOldest,
    FadeOldest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastTone {
    Info,
    Warning,
    Error,
}

impl From<bool> for ToastTone {
    fn from(error: bool) -> Self {
        if error { Self::Error } else { Self::Info }
    }
}

pub struct ToastCard {
    inner: Toast,
    tone: ToastTone,
}

impl ToastCard {
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.inner = self.inner.on_close(f);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let colors = match self.tone {
            ToastTone::Info => k.c.info,
            ToastTone::Warning => k.c.warning,
            ToastTone::Error => k.c.danger,
        };
        let mut local = k.clone();
        local.c.text_base = colors.fg;
        self.inner.build(&local).border(1., colors.fg)
    }
}

#[derive(Clone)]
pub struct ToastItem {
    height: f32,
    pub seq: u64,
    pub text: String,
    pub tone: ToastTone,
    born: Instant,
    pub due: Instant,
}

impl ToastItem {
    pub fn animating(&self, now: Instant, speed: AnimationSpeed) -> bool {
        !speed.disabled()
            && now < self.due + speed.duration(220)
            && (now < self.born + speed.duration(300) || now >= self.due)
    }

    pub fn progress(&self, now: Instant, speed: AnimationSpeed) -> f32 {
        let entered = animation_progress(
            now.min(self.due).saturating_duration_since(self.born),
            speed.duration(300),
        );
        (1. - (1. - entered).powi(3)) * (1. - self.leaving(now, speed))
    }

    fn leaving(&self, now: Instant, speed: AnimationSpeed) -> f32 {
        if now < self.due {
            return 0.;
        }
        animation_progress(now - self.due, speed.duration(220)).powi(2)
    }

    fn slide_notice<S: 'static>(
        &self,
        toast: El,
        now: Instant,
        speed: AnimationSpeed,
        stack: fn(&mut S) -> &mut ToastStack,
    ) -> El {
        let seq = self.seq;
        let opacity = self.progress(now, speed);
        let rise = (self.height + 12.) * self.leaving(now, speed);
        let offset = 32. * (1. - opacity - self.leaving(now, speed)) - rise;
        toast
            .transition(rune::Transition::none())
            .motion(rune::Spring::NONE)
            .on_layout(move |s: &mut S, rect| {
                if let Some(item) = stack(s).visible.iter_mut().find(|item| item.seq == seq) {
                    item.height = rect[3];
                }
            })
            .mb(-rise)
            .transform_matrix([1., 0., 0., 1., 0., offset])
            .layer_opacity(opacity)
    }

    pub fn card(&self, key: impl Into<String>, width: f32) -> ToastCard {
        let role = if self.tone == ToastTone::Error {
            "alert"
        } else {
            "status"
        };
        ToastCard {
            inner: Toast::new(key.into(), self.text.clone())
                .wrap_title(true)
                .role(role)
                .width(width),
            tone: self.tone,
        }
    }
}

pub fn pop_notice(toast: El, speed: AnimationSpeed) -> El {
    if speed.disabled() {
        return toast.transition(rune::Transition::none());
    }
    toast
        .origin(0.5, 1.)
        .transition(
            rune::Transition::scale(0.42)
                .combined(rune::Transition::offset(0., 18.))
                .combined(rune::Transition::opacity()),
        )
        .transition_motion(
            rune::Curve::tween(0.24, rune::Easing::EASE_OUT),
            rune::Curve::tween(0.12, rune::Easing::EASE_IN),
        )
}

/// At most three visible cards, including departures, and three pending replacements.
#[derive(Default)]
pub struct ToastStack {
    visible: Vec<ToastItem>,
    waiting: VecDeque<ToastItem>,
    seq: u64,
}

impl ToastStack {
    /// Center the stack within the window, independently of the content layout.
    pub fn region<S: 'static>(
        &self,
        k: &Kit,
        window_width: f32,
        top: f32,
        speed: AnimationSpeed,
        stack: fn(&mut S) -> &mut Self,
    ) -> El {
        let width = (window_width - 48.).clamp(1., 420.);
        let mut region =
            ToastRegion::new().pin(Some((window_width - width) / 2.), Some(top), None, None);
        let now = Instant::now();
        for item in &self.visible {
            let seq = item.seq;
            let card = item
                .card(format!("status-{seq}"), width)
                .on_close(move |s: &mut S| stack(s).close(seq))
                .build(k);
            region = region.toast(item.slide_notice(card, now, speed, stack));
        }
        region.build(k)
    }

    pub fn items(&self) -> &[ToastItem] {
        &self.visible
    }
    pub fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }
    pub fn clear(&mut self) {
        self.visible.clear();
        self.waiting.clear();
    }
    pub fn close(&mut self, seq: u64) {
        if let Some(item) = self.visible.iter_mut().find(|item| item.seq == seq) {
            item.due = item.due.min(Instant::now());
        }
    }
    pub fn dismiss(&mut self) {
        self.waiting.clear();
        let now = Instant::now();
        for item in &mut self.visible {
            item.due = item.due.min(now);
        }
    }
    pub fn push(
        &mut self,
        text: impl Into<String>,
        tone: impl Into<ToastTone>,
        duration: Duration,
        overflow: ToastOverflow,
    ) {
        let text = text.into();
        if text.is_empty() {
            return;
        }
        let born = Instant::now();
        self.seq = self.seq.wrapping_add(1);
        let item = ToastItem {
            height: 0.,
            seq: self.seq,
            text,
            tone: tone.into(),
            born,
            due: born + duration,
        };
        if self.visible.len() == LIMIT {
            if overflow == ToastOverflow::ReplaceOldest {
                self.waiting.clear();
                self.visible.remove(0);
            } else {
                if self.waiting.len() == LIMIT {
                    self.waiting.pop_front();
                }
                self.waiting.push_back(item);
                let keep = LIMIT - self.waiting.len();
                for item in self
                    .visible
                    .iter_mut()
                    .rev()
                    .filter(|item| item.due > born)
                    .skip(keep)
                {
                    item.due = born;
                }
                return;
            }
        }
        self.visible.push(item);
    }
    fn advance(&mut self, now: Instant, delay: Duration) -> bool {
        let count = self.visible.len();
        self.visible.retain(|item| item.due + delay > now);
        if count == self.visible.len() {
            return false;
        }
        while self.visible.len() < LIMIT
            && let Some(mut item) = self.waiting.pop_front()
        {
            item.due = now + (item.due - item.born);
            item.born = now;
            self.visible.push(item);
        }
        true
    }
    /// Pass false for a separate overlay that schedules its own animation frames.
    pub fn poll(
        &mut self,
        tx: &mut Tx,
        key: WakeKey,
        speed: AnimationSpeed,
        animate_here: bool,
    ) -> bool {
        let now = Instant::now();
        let delay = speed.duration(220);
        let changed = self.advance(now, delay);
        if animate_here && self.visible.iter().any(|item| item.animating(now, speed)) {
            tx.wake_after_key(key, Duration::from_millis(16));
            return true;
        }
        let delay = if animate_here { Duration::ZERO } else { delay };
        if let Some(due) = self.visible.iter().map(|item| item.due + delay).min() {
            tx.wake_after_key(key, due.saturating_duration_since(now));
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn burst_keeps_three_and_starts_replacement_timers_on_display() {
        let mut stack = ToastStack::default();
        for n in 1..=9 {
            stack.push(
                n.to_string(),
                false,
                Duration::from_secs(3),
                ToastOverflow::FadeOldest,
            );
            assert!(stack.items().len() <= LIMIT);
        }
        let now = Instant::now() + Duration::from_secs(1);
        assert!(stack.advance(now, Duration::from_millis(220)));
        assert_eq!(
            stack.items().iter().map(|t| t.seq).collect::<Vec<_>>(),
            [7, 8, 9]
        );
        assert!(
            stack
                .items()
                .iter()
                .all(|t| t.due == now + Duration::from_secs(3))
        );
    }
    #[test]
    fn disabled_motion_and_dismiss_leave_no_pending_items() {
        let mut stack = ToastStack::default();
        for n in 1..=4 {
            stack.push(
                n.to_string(),
                false,
                Duration::from_secs(2),
                ToastOverflow::FadeOldest,
            );
        }
        stack.dismiss();
        stack.advance(Instant::now(), AnimationSpeed::from_tenths(0).duration(220));
        assert!(stack.is_empty());
    }
}
