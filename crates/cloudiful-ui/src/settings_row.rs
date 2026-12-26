use crate::space;
use rune::{El, col, row, text};
use rune_kit::Kit;

pub struct SettingsRow {
    title: String,
    secondary: Option<String>,
    trailing: El,
}

pub fn settings_row(title: impl Into<String>, trailing: El) -> SettingsRow {
    SettingsRow {
        title: title.into(),
        secondary: None,
        trailing,
    }
}

impl SettingsRow {
    pub fn secondary(mut self, text: impl Into<String>) -> Self {
        self.secondary = Some(text.into());
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let mut labels = col().min_w(180.0).grow(1.0).gap(space::XS).child(
            text(self.title)
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .w_full()
                .wrap_anywhere(),
        );
        if let Some(description) = self.secondary {
            labels = labels.child(
                text(description)
                    .font(k.ty.text_xsmall)
                    .color(k.c.text_muted)
                    .w_full()
                    .wrap_anywhere(),
            );
        }
        row()
            .w_full()
            .center_y()
            .gap(space::SM)
            .flex_wrap()
            .child(labels)
            .child(self.trailing)
    }
}
