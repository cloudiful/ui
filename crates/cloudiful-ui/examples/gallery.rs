use cloudiful_ui::{AnimationSpeed, SwitchMotion, ToastOverflow, ToastStack, password_toggle};
use cloudiful_ui::{
    BadgeTone, badge, field, heading, info_button, kit, primary, secondary, segmented_control,
    selection_card, settings_row, space, stepper,
};
use rune::{App, AppSpec, Cx, El, ScrollSpec, TextEdit, col, row, text};
use rune::{Tx, WakeKey};
use rune_kit::{State, TextInput, root};
use std::time::Duration;

#[derive(Default)]
struct Gallery {
    saved_plan: Option<Box<Gallery>>,
    count: usize,
    dark: bool,
    help: bool,
    draft: TextEdit,
    destination: usize,
    schedule: usize,
    reviewed: bool,
    encrypt: bool,
    encryption: SwitchMotion,
    password: TextEdit,
    speed: AnimationSpeed,
    notices: ToastStack,
}

impl Gallery {
    fn toggle(&mut self) {
        self.encryption.toggle(self.encrypt, self.speed);
        self.encrypt = !self.encrypt;
        if self.saved_plan.is_some() {
            return;
        }
        self.password = cloudiful_ui::secure_edit("");
        self.password.set_revealed(false);
        self.reviewed = false;
        let mode = if self.encrypt {
            "Encryption enabled"
        } else {
            "Encryption disabled"
        };
        self.notices.push(
            mode,
            false,
            Duration::from_secs(3),
            ToastOverflow::FadeOldest,
        );
    }
    fn reveal(&mut self, tx: &mut Tx) {
        self.password.set_revealed(!self.password.is_revealed());
        tx.focus_in("password", "input", false);
    }
    fn switch_label(&self) -> &'static str {
        if self.saved_plan.is_some() {
            "Auto sync"
        } else {
            "Encrypt backup"
        }
    }
    fn notify(&mut self) {
        self.count += 1;
        self.notices.push(
            format!("Notification {}", self.count),
            false,
            Duration::from_secs(3),
            ToastOverflow::FadeOldest,
        );
    }
}

fn view(s: &Gallery, cx: &mut Cx<Gallery>) -> El {
    cx.web_focus();
    s.speed.configure(cx);
    let k = kit(s.dark);
    let c = &k.c;
    let theme = segmented_control(
        "theme",
        "Appearance",
        &["Light", "Dark"],
        usize::from(s.dark),
    )
    .on_pick(|s: &mut Gallery, index, _| s.dark = index == 1)
    .build(&k);
    let header = row()
        .w_full()
        .center_y()
        .gap(space::SM)
        .flex_wrap()
        .child(
            text(if s.saved_plan.is_some() {
                "Interactions"
            } else {
                "Backup plan"
            })
            .font(heading(&k))
            .color(c.text_base)
            .grow(1.0),
        )
        .child(
            secondary(if s.saved_plan.is_some() {
                "Backup plan"
            } else {
                "Interactions"
            })
            .key("page")
            .on_press(|s: &mut Gallery| {
                s.password.set_revealed(false);
                s.notices.clear();
                if let Some(mut plan) = s.saved_plan.take() {
                    plan.dark = s.dark;
                    *s = *plan;
                } else {
                    let plan = std::mem::take(s);
                    s.dark = plan.dark;
                    s.saved_plan = Some(Box::new(plan));
                    s.password = cloudiful_ui::secure_edit("demo-only");
                }
            })
            .build(&k),
        )
        .child(theme);
    let switch = s
        .encryption
        .control(&k, "encryption", s.encrypt, s.speed)
        .label(s.switch_label())
        .on_toggle(|s: &mut Gallery| {
            s.toggle();
        })
        .build();
    let mut encryption = col().w_full().gap(space::SM);
    if s.saved_plan.is_some() {
        let speed = segmented_control(
            "speed",
            "Animation speed",
            &["Off", "0.1×", "1×", "3×"],
            [0., 0.1, 1., 3.]
                .iter()
                .position(|v| *v == s.speed.factor())
                .unwrap_or(2),
        )
        .on_pick(|s: &mut Gallery, i, _| s.speed = AnimationSpeed::from_tenths([0, 1, 10, 30][i]))
        .build(&k);
        encryption = encryption.child(settings_row("Animation speed", speed).build(&k));
    }
    encryption = encryption.child(settings_row(s.switch_label(), switch).build(&k));
    if s.saved_plan.is_some() || s.encrypt {
        let visible = s.password.is_revealed();
        let eye = password_toggle(
            &k,
            "reveal",
            visible,
            if visible {
                "Hide password"
            } else {
                "Show password"
            },
            Gallery::reveal,
        );
        encryption = encryption.child(
            TextInput::new(&s.password)
                .secure()
                .revealed(visible)
                .label("Backup password")
                .placeholder("Backup password")
                .width(None)
                .trailing(eye)
                .on_edit(|s: &mut Gallery| &mut s.password)
                .build(&k)
                .key("password")
                .w_full()
                .on_focus_within_change(|s: &mut Gallery, focused, _| {
                    if !focused {
                        s.password.set_revealed(false);
                    }
                }),
        );
    }
    let content = col()
        .w_full()
        .padding(space::XL)
        .gap(space::LG)
        .child(header);
    let content = if s.saved_plan.is_some() {
        content.child(encryption).child(
            row()
                .w_full()
                .gap(space::SM)
                .flex_wrap()
                .child(
                    primary("Add toast")
                        .key("add")
                        .on_press(|s: &mut Gallery| s.notify())
                        .build(&k),
                )
                .child(
                    secondary("Add four")
                        .key("burst")
                        .on_press(|s: &mut Gallery| {
                            for _ in 0..4 {
                                s.notify();
                            }
                        })
                        .build(&k),
                )
                .child(
                    secondary("Dismiss all")
                        .key("dismiss")
                        .on_press(|s: &mut Gallery| s.notices.dismiss())
                        .build(&k),
                ),
        )
    } else {
        plan(s, &k, content, encryption)
    };
    let page = col()
        .w_full()
        .h_full()
        .fill(c.page)
        .scroll(ScrollSpec::default())
        .child(content);
    let mut overlays = vec![];
    if !s.notices.is_empty() {
        overlays.push(s.notices.region(
            &k,
            cx.window_width(),
            if s.saved_plan.is_some() {
                (cx.window_height() - 230.).max(16.)
            } else {
                16.
            },
            s.speed,
            |s: &mut Gallery| &mut s.notices,
        ));
    }
    root(page, overlays).on_window_focus(|s: &mut Gallery, focused, _: &mut Tx| {
        if !focused {
            s.password.set_revealed(false);
        }
    })
}

fn plan(s: &Gallery, k: &rune_kit::Kit, content: El, encryption: El) -> El {
    let c = &k.c;
    let name = field(&s.draft)
        .key("name")
        .label("Plan name")
        .placeholder("Weekly archive")
        .on_edit(|s: &mut Gallery| &mut s.draft)
        .on_change(|s: &mut Gallery, _| s.reviewed = false)
        .build(k);
    let help = info_button(
        "help",
        if s.help {
            "Close storage help"
        } else {
            "Storage help"
        },
        s.help,
    )
    .on_press(|s: &mut Gallery| s.help = !s.help)
    .build(k);
    let mut destinations = col().w_full().gap(space::SM).child(
        row()
            .center_y()
            .gap(space::XS)
            .child(text("Storage").font(k.ty.body_medium).color(c.text_base))
            .child(help),
    );
    if s.help {
        destinations = destinations.child(
            text("Local copies stay on this device. Use a removable drive for an offline copy.")
                .key("details")
                .w_full()
                .wrap_anywhere()
                .font(k.ty.ui)
                .color(c.info.fg)
                .on_escape(|s: &mut Gallery, tx| {
                    s.help = false;
                    tx.focus("help", true);
                }),
        );
    }
    for (i, (title, description)) in [
        ("This device", "64 GB available"),
        ("External drive", "128 GB available"),
        ("Network folder", "Not connected"),
    ]
    .into_iter()
    .enumerate()
    {
        destinations = destinations.child(
            selection_card(format!("storage-{i}"), title, s.destination == i)
                .secondary(description)
                .disabled(i == 2)
                .on_select(move |s: &mut Gallery, _| {
                    s.destination = i;
                    s.reviewed = false;
                })
                .build(k),
        );
    }
    let schedule = segmented_control(
        "schedule",
        "Frequency",
        &["Daily", "Weekly", "Hourly"],
        s.schedule,
    )
    .segment_state(2, State::Disabled)
    .on_pick(|s: &mut Gallery, index, _| {
        s.schedule = index;
        s.reviewed = false;
    })
    .build(k);
    let frequency = settings_row("Automatic backup frequency", schedule)
        .secondary("Missed backups run the next time the selected storage is available.")
        .build(k);
    let mut statuses = row().w_full().gap(space::SM).flex_wrap();
    for (label, tone) in [
        ("Idle", BadgeTone::Neutral),
        ("Running", BadgeTone::Info),
        ("Saved", BadgeTone::Success),
        ("Delayed", BadgeTone::Warning),
        ("Failed", BadgeTone::Error),
    ] {
        statuses = statuses.child(badge(label, tone).build(k));
    }
    let mut actions = row()
        .w_full()
        .center_y()
        .gap(space::SM)
        .flex_wrap()
        .justify_end();
    if s.reviewed {
        let destination = if s.destination == 0 {
            "This device"
        } else {
            "External drive"
        };
        let schedule = if s.schedule == 0 { "Daily" } else { "Weekly" };
        actions = actions.child(
            text(format!("{destination} · {schedule}"))
                .font(k.ty.ui_medium)
                .color(c.text_base)
                .grow(1.0),
        );
    }
    let actions = actions
        .child(
            secondary("Reset")
                .key("reset")
                .on_press(|s: &mut Gallery| {
                    *s = Gallery {
                        dark: s.dark,
                        ..Gallery::default()
                    }
                })
                .build(k),
        )
        .child(
            primary(if s.reviewed {
                "Edit plan"
            } else {
                "Review plan"
            })
            .key("review")
            .on_press(|s: &mut Gallery| s.reviewed = !s.reviewed)
            .build(k),
        );
    content
        .child(stepper(["Source", "Plan", "Review"], if s.reviewed { 2 } else { 1 }).build(k))
        .child(name)
        .child(encryption)
        .child(destinations)
        .child(frequency)
        .child(
            col()
                .w_full()
                .gap(space::SM)
                .child(
                    text("Backup statuses")
                        .font(k.ty.ui_medium)
                        .color(c.text_base),
                )
                .child(statuses),
        )
        .child(actions)
}

fn main() {
    let mut spec = AppSpec::new("Cloudiful controls", (620.0, 660.0), Gallery::default, view);
    spec.poll = Some(|s, _, tx| {
        let changed = s.notices.poll(tx, WakeKey::new(1), s.speed, true);
        if s.encryption.poll(s.speed) {
            tx.wake_after_key(WakeKey::new(2), Duration::from_millis(16));
            return true;
        }
        changed
    });
    App::new(spec).run();
}
