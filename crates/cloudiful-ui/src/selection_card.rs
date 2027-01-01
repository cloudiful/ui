use crate::space;
use rune::{El, Tx, col, el, row, text};
use rune_kit::{Kit, headless};

pub struct SelectionCard {
    item: headless::RadioItem,
    key: String,
    title: String,
    description: Option<String>,
    selected: bool,
    disabled: bool,
    compact: bool,
}

pub fn selection_card(
    key: impl Into<String>,
    title: impl Into<String>,
    selected: bool,
) -> SelectionCard {
    let key = key.into();
    let title = title.into();
    SelectionCard {
        item: headless::RadioItem::new(&key, &title)
            .checked(selected)
            .press_on_return(true),
        key,
        title,
        description: None,
        selected,
        disabled: false,
        compact: false,
    }
}

pub fn radio(key: impl Into<String>, title: impl Into<String>, selected: bool) -> SelectionCard {
    let mut item = selection_card(key, title, selected);
    item.compact = true;
    item
}

pub fn radio_group<S: 'static>(
    key: impl Into<String>,
    label: impl Into<String>,
    selected: usize,
    handler: impl Fn(&mut S, usize, &mut Tx) + 'static,
) -> headless::RadioGroup {
    headless::RadioGroup::new(key)
        .label(label)
        .selected(selected)
        .press_on_return(true)
        .items_container(col().w_full().gap(space::SM))
        .on_select_tx(move |s, i, _, tx| {
            tx.animated();
            handler(s, i, tx);
        })
}

impl SelectionCard {
    pub fn secondary(mut self, text: impl Into<String>) -> Self {
        let text = text.into();
        self.item = self.item.description(&text);
        self.description = Some(text);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select<S: 'static>(mut self, handler: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.item = self.item.on_select_tx(move |s, tx| {
            tx.animated();
            handler(s, tx);
        });
        self
    }

    pub fn into_item(self, k: &Kit) -> headless::RadioItem {
        let c = &k.c;
        let look = k
            .metrics
            .radio_look
            .unwrap_or_else(|| rune_kit::RadioLook::flat(k));
        let accent = look.checked_fill.unwrap_or(c.text_accent);
        let ring = if self.selected {
            accent
        } else {
            look.unchecked_border.unwrap_or(c.text_muted)
        };
        let dot = el()
            .key("dot")
            .size(look.dot_size, look.dot_size)
            .radius(look.dot_size / 2.)
            .fill(look.dot_fill.unwrap_or(c.text_contrast))
            .scale(if self.selected { 1. } else { 0.28 })
            .opacity(if self.selected { 1. } else { 0. })
            .scale_motion(if self.selected {
                rune::Spring::new(0.42, 0.65)
            } else {
                rune::Spring::new(0.34, 0.60)
            })
            .opacity_motion(rune::Curve::tween(
                if self.selected { 0.10 } else { 0.22 },
                rune::Easing::EASE_IN_OUT,
            ));
        let indicator = el()
            .key("indicator")
            .size(look.size, look.size)
            .radius(look.size / 2.)
            .center()
            .fill(if self.selected { accent } else { c.bg_base })
            .border(look.border_width, ring)
            .motion(k.motion.control)
            .scale(if self.selected { 1.08 } else { 1. })
            .scale_motion(rune::Spring::new(0.36, 0.58))
            .child(dot);
        let mut words = col().shrink().gap(space::XS).child(
            text(self.title)
                .font(k.ty.ui_medium)
                .color(c.text_base)
                .wrap(),
        );
        if let Some(description) = self.description {
            words = words.child(
                text(description)
                    .font(k.ty.text_xsmall)
                    .color(c.text_muted)
                    .wrap(),
            );
        }
        let mut root = row()
            .key(self.key)
            .items_center()
            .gap(space::SM)
            .radius(k.radius.lg)
            .motion(k.motion.control)
            .child(indicator.a11y_hidden())
            .child(words.a11y_hidden());
        if self.compact {
            root = root.padding(space::XS);
        } else {
            root = root.w_full().padding(space::MD).fill(if self.selected {
                c.bg_accent
            } else {
                c.surface_base
            });
        }
        if self.disabled {
            root = root.opacity(0.5);
        } else {
            root = k.apply_interaction_motion(root.hover_fill(c.hover));
        }
        self.item.disabled(self.disabled).visual(root)
    }

    pub fn build(self, k: &Kit) -> El {
        self.into_item(k).build()
    }
}
