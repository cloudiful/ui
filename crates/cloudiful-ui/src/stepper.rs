use crate::space;
use rune::{El, icon, row, text};
use rune_kit::Kit;

pub struct Stepper {
    labels: Vec<String>,
    current: usize,
}

pub fn stepper(labels: impl IntoIterator<Item = impl Into<String>>, current: usize) -> Stepper {
    Stepper {
        labels: labels.into_iter().map(Into::into).collect(),
        current,
    }
}

impl Stepper {
    pub fn build(self, k: &Kit) -> El {
        let c = &k.c;
        let mut steps = row().role("list").flex_wrap().gap(space::LG).w_full();
        for (i, label) in self.labels.into_iter().enumerate() {
            let active = i == self.current;
            let color = if active {
                c.text_contrast
            } else {
                c.text_muted
            };
            let mark = if i < self.current {
                icon(k.glyph.check, 14.0).color(c.success.fg)
            } else {
                text((i + 1).to_string()).font(k.ty.small).color(color)
            };
            let fill = if active {
                c.bg_contrast
            } else if i < self.current {
                c.success.bg
            } else {
                c.layer_01
            };
            let item = row()
                .key(format!("step-{i}"))
                .role("listitem")
                .motion(k.motion.control);
            let item = if active {
                item.current(rune::Current::Step)
            } else {
                item
            };
            steps = steps.child(
                item.center_y()
                    .gap(space::SM)
                    .child(
                        row()
                            .size(22.0, 22.0)
                            .radius(11.0)
                            .center()
                            .fill(fill)
                            .child(mark),
                    )
                    .child(
                        text(label)
                            .font(if active { k.ty.ui_medium } else { k.ty.ui })
                            .color(if active { c.text_accent } else { c.text_muted })
                            .shrink()
                            .wrap_anywhere(),
                    ),
            );
        }
        steps
    }
}
