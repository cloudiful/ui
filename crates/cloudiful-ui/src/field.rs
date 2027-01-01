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

pub struct CheckboxBuilder {
    inner: rune_kit::Checkbox,
    checked: bool,
    disabled: bool,
}

pub fn checkbox(checked: bool, label: impl Into<String>) -> CheckboxBuilder {
    CheckboxBuilder {
        inner: rune_kit::Checkbox::new(checked).label(label.into()).wrap(),
        checked,
        disabled: false,
    }
}

impl CheckboxBuilder {
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.inner = self.inner.disabled(disabled);
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.inner = self.inner.on_toggle(f);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let mut root = self.inner.build(k);
        if self.disabled {
            return root;
        }
        // Keep Rune's label layout, focus ring and toggle semantics.
        if let Some(mark) = root
            .children
            .iter_mut()
            .find(|e| e.key_ref() == Some("control"))
            .and_then(|control| {
                control
                    .children
                    .iter_mut()
                    .find(|e| e.key_ref() == Some("mark"))
            })
        {
            let ink = k
                .metrics
                .checkbox
                .unwrap_or_else(|| rune_kit::CheckboxColors::kit(k))
                .mark;
            let goal = if self.checked { 1.0_f32 } else { 0. };
            *mark = rune::el().key("mark").size(10., 10.).shape_between_morph(
                [],
                goal,
                rune::Spring::new(0.38, 0.),
                |a, b, t| a + (b - a) * t,
                move |_, pose, shape| {
                    let p = pose.copied().unwrap_or(goal).clamp(0., 1.);
                    if p == 0. {
                        return shape;
                    }
                    let start = [1., 5.];
                    let bend = [3.75, 7.75];
                    let x = 1. + 8. * p;
                    if x < bend[0] {
                        shape.stroke([start, [x, start[1] + x - start[0]]], 1.65, ink)
                    } else {
                        shape.stroke([start, bend, [x, bend[1] - (x - bend[0])]], 1.65, ink)
                    }
                },
            );
        }
        root
    }
}

pub fn select(
    key: impl Into<String>,
    label: impl Into<String>,
    options: impl IntoIterator<Item = impl Into<rune_kit::SelectOption>>,
) -> SelectBuilder {
    let inner = rune_kit::Select::options(key, options)
        .label(label.into())
        .appearance(rune_kit::SelectAppearance::Field)
        .control_size(rune_kit::ControlSize::Regular)
        .press_on_return(true)
        .popup_autofocus(true);
    SelectBuilder { inner }
}

pub struct SelectBuilder {
    inner: rune_kit::Select,
}

impl SelectBuilder {
    pub fn current(mut self, id: Option<&str>) -> Self {
        self.inner = self.inner.current(id);
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.inner = self.inner.width(width);
        self
    }
    pub fn max_height(mut self, height: f32) -> Self {
        self.inner = self.inner.max_height(height);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }
    pub fn open_state<S: 'static>(
        mut self,
        state: &rune_kit::SelectState,
        access: impl Fn(&mut S) -> &mut rune_kit::SelectState + 'static,
    ) -> Self {
        self.inner = self.inner.open_state(state, access);
        self
    }
    pub fn on_choose<S: 'static>(
        mut self,
        choose: impl Fn(&mut S, &str, &mut Tx) + Clone + 'static,
    ) -> Self {
        self.inner = self.inner.on_choose(choose);
        self
    }
    pub fn build(self, k: &Kit, overlays: &mut Vec<El>) -> El {
        let start = overlays.len();
        let mut trigger = self.inner.build(k, overlays);
        let open = overlays.len() > start;
        if open {
            let menu = overlays.pop().unwrap();
            overlays.push(crate::menu_transition(menu, crate::SplitDirection::Down));
        }
        if let Some(icon) = trigger
            .children
            .iter_mut()
            .flat_map(|slot| &mut slot.children)
            .find(|e| e.key_ref() == Some("chevron"))
        {
            *icon = crate::button::disclosure(
                k.glyph.chevron_down,
                k.metrics
                    .select
                    .unwrap_or_else(|| rune_kit::SelectMetrics::kit(k))
                    .chevron,
                k.c.icon_muted,
                open,
            );
        }
        trigger
    }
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
