use rune::El;
use rune_kit::{Badge, Kit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeTone {
    Neutral,
    Info,
    Success,
    Warning,
    Error,
}

pub struct BadgeBuilder {
    label: String,
    tone: BadgeTone,
}

pub fn badge(label: impl Into<String>, tone: BadgeTone) -> BadgeBuilder {
    BadgeBuilder {
        label: label.into(),
        tone,
    }
}

impl BadgeBuilder {
    pub fn build(self, k: &Kit) -> El {
        let c = &k.c;
        let badge = Badge::new(self.label)
            .font(k.ty.text_xsmall_medium)
            .non_live();
        let colors = match self.tone {
            BadgeTone::Neutral => {
                return badge
                    .colors(c.layer_01, c.text_base, Some(c.border_base))
                    .build(k)
                    .motion(k.motion.control);
            }
            BadgeTone::Info => c.info,
            BadgeTone::Success => c.success,
            BadgeTone::Warning => c.warning,
            BadgeTone::Error => c.danger,
        };
        badge
            .colors(colors.bg, colors.fg, Some(colors.border))
            .build(k)
            .motion(k.motion.control)
    }
}
