use rune::{El, Icon, IntoPressHandler};
use rune_kit::{
    Button, ButtonSkin, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, State,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    GhostMuted,
    Danger,
    Warning,
}

pub fn icon_button(icon: &'static Icon, label: impl Into<String>) -> IconButton {
    IconButton::new(icon)
        .label(label.into())
        .variant(IconButtonVariant::GhostMuted)
}

pub struct ButtonBuilder {
    inner: Button,
    key: Option<String>,
}

impl ButtonBuilder {
    fn with_variant(text: impl Into<String>, variant: ButtonVariant) -> Self {
        Self {
            inner: Button::new(text)
                .variant(variant)
                .skin_with(|skin| skin.sheen(None))
                .press_on_return(true),
            key: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.inner = self.inner.shortcut(shortcut);
        self
    }

    pub fn show_shortcut(mut self) -> Self {
        self.inner = self.inner.show_shortcut();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }

    pub fn state(mut self, state: State) -> Self {
        self.inner = self.inner.state(state);
        self
    }

    pub fn control_size(mut self, size: ControlSize) -> Self {
        self.inner = self.inner.control_size(size);
        self
    }

    pub fn press_on_return(mut self, enabled: bool) -> Self {
        self.inner = self.inner.press_on_return(enabled);
        self
    }

    pub fn skin(mut self, skin: ButtonSkin) -> Self {
        self.inner = self.inner.skin(skin);
        self
    }

    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.inner = self.inner.on_press(handler);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let el = self.inner.build(k).motion(k.motion.control);
        match self.key {
            Some(key) => el.key(key),
            None => el,
        }
    }
}

pub fn button(kind: ButtonKind, text: impl Into<String>) -> ButtonBuilder {
    let variant = match kind {
        ButtonKind::Primary => ButtonVariant::Submit,
        ButtonKind::Secondary => ButtonVariant::Outline,
        ButtonKind::Ghost => ButtonVariant::Ghost,
        ButtonKind::GhostMuted => ButtonVariant::GhostMuted,
        ButtonKind::Danger => ButtonVariant::Danger,
        ButtonKind::Warning => ButtonVariant::Warning,
    };
    ButtonBuilder::with_variant(text, variant)
}

pub fn primary(text: impl Into<String>) -> ButtonBuilder {
    button(ButtonKind::Primary, text)
}

pub fn secondary(text: impl Into<String>) -> ButtonBuilder {
    button(ButtonKind::Secondary, text)
}

pub fn primary_button(text: impl Into<String>) -> ButtonBuilder {
    primary(text)
}

pub fn secondary_button(text: impl Into<String>) -> ButtonBuilder {
    secondary(text)
}
