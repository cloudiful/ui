use crate::space;
use rune::{El, Tx};
use rune_kit::{Kit, RadioItem};

pub struct SelectionCard {
    item: RadioItem,
    selected: bool,
    disabled: bool,
}

pub fn selection_card(
    key: impl Into<String>,
    title: impl Into<String>,
    selected: bool,
) -> SelectionCard {
    SelectionCard {
        item: RadioItem::new(title, selected).key(key),
        selected,
        disabled: false,
    }
}

impl SelectionCard {
    pub fn secondary(mut self, text: impl Into<String>) -> Self {
        self.item = self.item.description(text);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select<S: 'static>(mut self, handler: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.item = self.item.on_select_tx(handler);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let c = &k.c;
        let (fill, border) = if self.disabled {
            (c.surface_weak, c.border_disabled)
        } else if self.selected {
            (c.bg_accent, c.border_active)
        } else {
            (c.bg_base, c.border_base)
        };
        self.item
            .disabled(self.disabled)
            .build(k)
            .press_on_return()
            .w_full()
            .padding(space::MD)
            .radius(k.radius.lg)
            .fill(fill)
            .border(1.0, border)
    }
}
