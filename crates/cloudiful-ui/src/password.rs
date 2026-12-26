use crate::icon_button;
use rune::{El, IntoPressHandler};
use rune_kit::{ControlSize, Kit};

/// The caller controls the secure editor, focus restoration and reveal lifetime.
pub fn password_toggle<M>(
    k: &Kit,
    key: impl Into<String>,
    visible: bool,
    label: impl Into<String>,
    handler: impl IntoPressHandler<M>,
) -> El {
    icon_button(
        if visible {
            k.glyph.eye_off
        } else {
            k.glyph.eye
        },
        label,
    )
    .control_size(ControlSize::Small)
    .on_press(handler)
    .build(k)
    .key(key.into())
}
