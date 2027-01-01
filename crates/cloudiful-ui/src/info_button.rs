use rune::{El, IntoPressHandler};
use rune_kit::{IconButton, Kit, glyphs};

pub struct InfoButton {
    key: String,
    inner: IconButton,
    expanded: bool,
}

pub fn info_button(key: impl Into<String>, name: impl Into<String>, expanded: bool) -> InfoButton {
    let name = name.into();
    assert!(!name.trim().is_empty());
    InfoButton {
        key: key.into(),
        expanded,
        inner: IconButton::new(&glyphs::INFO)
            .side(24.)
            .label(name)
            .expanded(expanded)
            .press_on_return(true),
    }
}

impl InfoButton {
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }

    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.inner = self.inner.on_press(handler);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let mut button = self
            .inner
            .build(k)
            .key(self.key)
            .radius(12.)
            .motion(k.motion.control);
        if self.expanded {
            if let Some(icon) = button
                .children
                .iter_mut()
                .find(|e| e.key_ref() == Some("icon"))
            {
                *icon = rune::icon(&glyphs::INFO, 16.)
                    .key("icon")
                    .color(k.c.text_accent)
                    .motion(k.motion.control)
                    .a11y_hidden();
            }
            button.fill(k.c.bg_accent)
        } else {
            button
        }
    }
}
