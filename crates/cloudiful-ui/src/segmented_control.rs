use rune::{Color, El, Tx};
use rune_kit::{Kit, SegmentedControl, State};

pub struct SegmentedBuilder {
    inner: SegmentedControl,
    full_width: bool,
}

pub fn segmented_control(
    key: impl Into<String>,
    label: impl Into<String>,
    options: &[impl AsRef<str>],
    selected: usize,
) -> SegmentedBuilder {
    let key = key.into();
    let mut control =
        SegmentedControl::new(options, (selected < options.len()).then_some(selected))
            .key(&key)
            .label(label)
            .fit();
    for i in 0..options.len() {
        control = control.segment_key(i, format!("{key}:{i}"));
    }
    SegmentedBuilder {
        inner: control,
        full_width: false,
    }
}

impl SegmentedBuilder {
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.full_width = width.is_none();
        self.inner = match width {
            Some(w) => self.inner.width(Some(w)),
            None => self.inner.fit(),
        };
        self
    }

    pub fn as_tabs(mut self) -> Self {
        self.inner = self.inner.as_tabs();
        self
    }

    pub fn controls(mut self, index: usize, key: impl Into<String>) -> Self {
        self.inner = self.inner.controls(index, key);
        self
    }

    pub fn flat(mut self) -> Self {
        self.inner = self.inner.flat();
        self
    }

    pub fn help(mut self, index: usize, text: impl Into<String>) -> Self {
        self.inner = self.inner.help(index, text);
        self
    }

    pub fn segment_state(mut self, index: usize, state: State) -> Self {
        self.inner = self.inner.segment_state(index, state);
        self
    }

    pub fn segment_active_tint(mut self, index: usize, fill: Color, ink: Color) -> Self {
        self.inner = self.inner.segment_active_tint(index, fill, ink);
        self
    }

    pub fn on_pick<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, &mut Tx) + Clone + 'static,
    ) -> Self {
        self.inner = self.inner.on_pick(f);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        if self.full_width {
            // Rune's Fill paints each segment separately. Stretch the equal-column grid
            // after building it so the selection keeps a single moving indicator.
            self.inner.scrolls(false).build(k).w_full()
        } else {
            self.inner.build(k)
        }
    }
}
