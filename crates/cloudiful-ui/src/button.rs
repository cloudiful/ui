use rune::{El, Icon, IntoPressHandler, Side, el, row};
use rune_kit::{
    Button, ButtonSkin, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, State,
    glyphs,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDirection {
    Up,
    Down,
}

impl SplitDirection {
    pub fn side(self) -> Side {
        match self {
            Self::Up => Side::Top,
            Self::Down => Side::Bottom,
        }
    }
}

/// Use the same direction's `side()` when anchoring the menu to `menu_key`.
pub fn split_button<M>(
    k: &Kit,
    action: ButtonBuilder,
    menu_key: impl Into<String>,
    menu_label: impl Into<String>,
    direction: SplitDirection,
    expanded: bool,
    on_menu: impl IntoPressHandler<M>,
) -> El {
    let arrow = match direction {
        SplitDirection::Up => &glyphs::CHEVRON_UP,
        SplitDirection::Down => &glyphs::CHEVRON_DOWN,
    };
    let label = menu_label.into();
    let height = 28.;
    let radius = k.radius.lg;
    let action = action
        .build(k)
        .min_w(60.)
        .h(height)
        .corners([radius, 0., 0., radius]);
    let secondary = IconButton::from_el_with(move |ink| disclosure(arrow, 14., ink, expanded))
        .label(&label)
        .help(label)
        .expanded(expanded)
        .on_press(on_menu)
        .variant(IconButtonVariant::Contrast)
        .size_px(22., height)
        .press_on_return(true)
        .build(k)
        .key(menu_key.into())
        .corners([0., radius, radius, 0.])
        .child(
            el().absolute(0., 7.)
                .size(1., 14.)
                .fill(k.c.submit_icon.alpha(0.38)),
        );
    row().items_center().child(action).child(secondary)
}

pub(crate) fn disclosure(arrow: &'static Icon, size: f32, ink: rune::Color, open: bool) -> El {
    rune::icon(arrow, size)
        .key("chevron")
        .color(ink)
        .rotate(if open { std::f32::consts::PI } else { 0. })
        .rotate_motion(rune::Curve::tween(0.22, rune::Easing::EASE_IN_OUT))
}

pub fn menu_transition(menu: El, direction: SplitDirection) -> El {
    let down = direction == SplitDirection::Down;
    menu.origin(0.5, if down { 0. } else { 1. })
        .transition(
            rune::Transition::scale(0.94)
                .combined(rune::Transition::offset(0., if down { -5. } else { 5. }))
                .combined(rune::Transition::opacity()),
        )
        .transition_motion(
            rune::Curve::tween(0.22, rune::Easing::EASE_OUT),
            rune::Curve::tween(0.15, rune::Easing::EASE_IN),
        )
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
