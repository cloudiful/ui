use cloudiful_ui::{
    BadgeTone, badge, field, heading, info_button, kit, primary, secondary, segmented_control,
    selection_card, settings_row, space, stepper,
};
use rune::{App, AppSpec, Cx, El, ScrollSpec, TextEdit, col, row, text};
use rune_kit::State;

#[derive(Default)]
struct Gallery {
    dark: bool,
    help: bool,
    draft: TextEdit,
    destination: usize,
    schedule: usize,
    reviewed: bool,
}

fn view(s: &Gallery, cx: &mut Cx<Gallery>) -> El {
    cx.web_focus();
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
            text("Backup plan")
                .font(heading(&k))
                .color(c.text_base)
                .grow(1.0),
        )
        .child(theme);
    let name = field(&s.draft)
        .key("name")
        .label("Plan name")
        .placeholder("Weekly archive")
        .on_edit(|s: &mut Gallery| &mut s.draft)
        .on_change(|s: &mut Gallery, _| s.reviewed = false)
        .build(&k);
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
    .build(&k);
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
                .build(&k),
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
    .build(&k);
    let frequency = settings_row("Automatic backup frequency", schedule)
        .secondary("Missed backups run the next time the selected storage is available.")
        .build(&k);
    let mut statuses = row().w_full().gap(space::SM).flex_wrap();
    for (label, tone) in [
        ("Idle", BadgeTone::Neutral),
        ("Running", BadgeTone::Info),
        ("Saved", BadgeTone::Success),
        ("Delayed", BadgeTone::Warning),
        ("Failed", BadgeTone::Error),
    ] {
        statuses = statuses.child(badge(label, tone).build(&k));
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
                .build(&k),
        )
        .child(
            primary(if s.reviewed {
                "Edit plan"
            } else {
                "Review plan"
            })
            .key("review")
            .on_press(|s: &mut Gallery| s.reviewed = !s.reviewed)
            .build(&k),
        );
    let content = col()
        .w_full()
        .padding(space::XL)
        .gap(space::LG)
        .child(header)
        .child(stepper(["Source", "Plan", "Review"], if s.reviewed { 2 } else { 1 }).build(&k))
        .child(name)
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
        .child(actions);
    col()
        .w_full()
        .h_full()
        .fill(c.page)
        .scroll(ScrollSpec::default())
        .child(content)
}

fn main() {
    App::new(AppSpec::new(
        "Cloudiful controls",
        (620.0, 660.0),
        Gallery::default,
        view,
    ))
    .run();
}
