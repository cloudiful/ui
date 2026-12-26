use rune::{El, IntoPressHandler};
use rune_kit::{ControlSize, IconButton, IconButtonVariant, Kit};

/// The caller controls the secure editor, focus restoration and reveal lifetime.
pub fn password_toggle<M>(
    k: &Kit,
    key: impl Into<String>,
    visible: bool,
    label: impl Into<String>,
    handler: impl IntoPressHandler<M>,
) -> El {
    IconButton::new(if visible {
        k.glyph.eye_off
    } else {
        k.glyph.eye
    })
    .label(label.into())
    .variant(IconButtonVariant::GhostMuted)
    .control_size(ControlSize::Small)
    .on_press(handler)
    .build(k)
    .key(key.into())
}
