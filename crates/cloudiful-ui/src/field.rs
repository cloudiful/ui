use std::cell::Cell;
use std::rc::Rc;

use rune::{El, Icon, KeyEvent, TextEdit, Tx};
use rune_kit::{Field, Kit, State, TextInput};

pub fn secure_edit(text: impl Into<String>) -> TextEdit {
    TextEdit::new(text).secure()
}

pub struct FieldBuilder {
    input: TextInput,
    key: Option<String>,
    label: Option<String>,
    help: Option<String>,
    suffix: Option<String>,
    error: Option<String>,
    info: bool,
    invalid: bool,
    secure: Rc<Cell<bool>>,
}

impl FieldBuilder {
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        self.input = self.input.label(label.clone());
        self.label = Some(label);
        self
    }

    pub fn input_label(mut self, label: impl Into<String>) -> Self {
        self.input = self.input.label(label.into());
        self
    }

    pub fn leading_icon(mut self, icon: &'static Icon) -> Self {
        self.input = self.input.leading_icon(icon);
        self
    }

    pub fn trailing(mut self, control: El) -> Self {
        self.input = self.input.trailing(control);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.input = self.input.placeholder(placeholder);
        self
    }

    pub fn help(mut self, help: impl Into<String>) -> Self {
        let help = help.into();
        self.input = self.input.description(help.clone());
        self.help = Some(help);
        self
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn error(mut self, error: impl Into<String>) -> Self {
        let error = error.into();
        self.invalid = !error.trim().is_empty() || self.invalid;
        self.error = Some(error);
        self
    }

    pub fn error_opt(mut self, error: Option<impl Into<String>>) -> Self {
        match error {
            Some(error) => self.error(error),
            None => {
                self.error = None;
                self
            }
        }
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn info(mut self) -> Self {
        self.info = true;
        self
    }

    pub fn secure(self) -> Self {
        self.secure.set(true);
        self
    }

    pub fn revealed(mut self, revealed: bool) -> Self {
        self.input = self.input.revealed(revealed);
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.input = self.input.required(required);
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.input = self.input.read_only(read_only);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.input = self.input.disabled(disabled);
        self
    }

    pub fn state(mut self, state: State) -> Self {
        self.input = self.input.state(state);
        self
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.input = self.input.width(width);
        self
    }

    pub fn autofocus(mut self) -> Self {
        self.input = self.input.autofocus();
        self
    }

    pub fn max_len(mut self, max_len: usize) -> Self {
        self.input = self.input.max_len(max_len);
        self
    }

    pub fn on_edit<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        let secure = Rc::clone(&self.secure);
        self.input = self.input.on_edit(move |s: &mut S| {
            let edit = f(s);
            if secure.get() {
                edit.set_secure(true);
            }
            edit
        });
        self
    }

    pub fn on_edit_opt<S: 'static>(
        mut self,
        f: impl for<'a> Fn(&'a mut S) -> Option<&'a mut TextEdit> + 'static,
    ) -> Self {
        let secure = Rc::clone(&self.secure);
        self.input = self.input.on_edit_opt(move |s: &mut S| {
            let edit = f(s)?;
            if secure.get() {
                edit.set_secure(true);
            }
            Some(edit)
        });
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.input = self.input.on_change(f);
        self
    }

    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.input = self.input.on_submit(f);
        self
    }

    pub fn on_key<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.input = self.input.on_key(f);
        self
    }

    pub fn on_key_preview<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.input = self.input.on_key_preview(f);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let secure = self.secure.get();
        let mut input = self.input;
        if secure {
            input = input.secure();
        }
        if self.invalid {
            input = input.invalid(true);
        }
        let control = input.build(k).motion(k.motion.control);
        if self.label.is_none()
            && self.help.is_none()
            && self.suffix.is_none()
            && self.error.is_none()
            && !self.info
        {
            return match self.key {
                Some(key) => control.key(key),
                None => control,
            };
        }
        let mut field = Field::new();
        if let Some(label) = self.label {
            field = field.label(label);
        }
        if self.info {
            field = field.info();
        }
        if let Some(help) = self.help {
            field = field.prefix(help);
        }
        if let Some(suffix) = self.suffix {
            field = field.suffix(suffix);
        }
        field = field.error_opt(self.error);
        let built = field.control(control).build(k);
        match self.key {
            Some(key) => built.key(key),
            None => built,
        }
    }
}

pub fn field(edit: &TextEdit) -> FieldBuilder {
    FieldBuilder {
        input: TextInput::new(edit).width(None),
        key: None,
        label: None,
        help: None,
        suffix: None,
        error: None,
        info: false,
        invalid: false,
        secure: Rc::new(Cell::new(false)),
    }
}

pub fn secure_field(edit: &TextEdit) -> FieldBuilder {
    field(edit).secure()
}

pub fn search_field(k: &Kit, edit: &TextEdit, label: impl Into<String>) -> FieldBuilder {
    let label = label.into();
    field(edit)
        .input_label(label.clone())
        .placeholder(label)
        .leading_icon(k.glyph.search)
}

pub fn checkbox(checked: bool, label: impl Into<String>) -> rune_kit::Checkbox {
    rune_kit::Checkbox::new(checked).label(label.into()).wrap()
}

pub fn select(
    key: impl Into<String>,
    label: impl Into<String>,
    options: impl IntoIterator<Item = impl Into<rune_kit::SelectOption>>,
) -> rune_kit::Select {
    rune_kit::Select::options(key, options)
        .label(label.into())
        .appearance(rune_kit::SelectAppearance::Field)
        .control_size(rune_kit::ControlSize::Small)
        .press_on_return(true)
        .popup_autofocus(true)
}

pub fn slider(
    key: &'static str,
    label: impl Into<String>,
    value: f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
) -> rune_kit::Slider {
    rune_kit::Slider::new(key, value)
        .label(label.into())
        .range(range)
        .step(step)
        .keyboard_step(step)
}

pub fn text_area(edit: &TextEdit, label: impl Into<String>) -> rune_kit::TextArea {
    rune_kit::TextArea::new(edit)
        .label(label.into())
        .width(None)
        .auto_grow(2, 6)
}
