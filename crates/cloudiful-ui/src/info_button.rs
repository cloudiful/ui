use rune::{El, IntoPressHandler};
use rune_kit::{IconButton, Kit, glyphs};

pub struct InfoButton {
    key: String,
    inner: IconButton,
}

pub fn info_button(key: impl Into<String>, name: impl Into<String>, expanded: bool) -> InfoButton {
    let name = name.into();
    assert!(!name.trim().is_empty());
    InfoButton {
        key: key.into(),
        inner: IconButton::new(if expanded {
            &glyphs::CLOSE
        } else {
            &glyphs::INFO
        })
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
        self.inner.build(k).key(self.key).motion(k.motion.control)
    }
}
