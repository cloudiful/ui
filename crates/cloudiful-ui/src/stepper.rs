use crate::space;
use rune::{El, icon, row, text};
use rune_kit::Kit;

pub struct Stepper {
    labels: Vec<String>,
    current: usize,
    action: Option<Box<dyn Fn(El, usize) -> El>>,
}

pub fn stepper(labels: impl IntoIterator<Item = impl Into<String>>, current: usize) -> Stepper {
    Stepper {
        labels: labels.into_iter().map(Into::into).collect(),
        current,
        action: None,
    }
}

impl Stepper {
    pub fn on_pick<S: 'static>(mut self, pick: impl Fn(&mut S, usize) + Copy + 'static) -> Self {
        self.action = Some(Box::new(move |item, i| {
            item.role("button")
                .focusable(true)
                .press_on_return()
                .on_press(move |s: &mut S| pick(s, i))
        }));
        self
    }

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
            let complete = i < self.current;
            let mark = |glyph: El, visible: bool| {
                row()
                    .pin(Some(0.), Some(0.), Some(0.), Some(0.))
                    .center()
                    .scale(if visible { 1. } else { 0.45 })
                    .scale_motion(rune::Spring::new(0.32, 0.25))
                    .opacity(if visible { 1. } else { 0. })
                    .opacity_motion(k.motion.control)
                    .child(glyph)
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
            let item = match &self.action {
                Some(action) => action(item, i),
                None => item,
            };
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
                            .motion(k.motion.control)
                            .scale(if active { 1.1 } else { 1. })
                            .scale_motion(rune::Spring::new(0.36, 0.32))
                            .child(
                                mark(
                                    text((i + 1).to_string()).font(k.ty.small).color(color),
                                    !complete,
                                )
                                .key("number"),
                            )
                            .child(
                                mark(icon(k.glyph.check, 14.).color(c.success.fg), complete)
                                    .key("done")
                                    .a11y_hidden(),
                            ),
                    )
                    .child(
                        text(label)
                            .font(k.ty.ui_medium)
                            .motion(k.motion.control)
                            .color(if active { c.text_accent } else { c.text_muted })
                            .shrink()
                            .wrap_anywhere(),
                    ),
            );
        }
        steps
    }
}
