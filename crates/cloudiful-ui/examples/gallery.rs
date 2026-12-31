#[path = "gallery/record.rs"]
mod record;

use cloudiful_ui::{AnimationSpeed, SwitchMotion, ToastOverflow, ToastStack, password_toggle};
use cloudiful_ui::{
    BadgeTone, SplitDirection, badge, field, heading, info_button, kit, primary, secondary,
    segmented_bar, segmented_control, selection_card, settings_row, space, split_button, stepper,
};
use cloudiful_ui::{ButtonKind, button, icon_button, secure_field};
use cloudiful_ui::{
    avatar, card, checkbox, empty_state, list_item, progress_bar, search_field, select, slider,
    text_area,
};
use rune::{App, AppSpec, Cx, El, ScrollSpec, TextEdit, col, row, text};
use rune::{Tx, WakeKey};
use rune_kit::{SelectOption, SelectState, State, root};
use std::time::Duration;

#[derive(Default)]
struct Gallery {
    recording: Option<record::Recording>,
    count: usize,
    toast_menu: bool,
    dark: bool,
    help: bool,
    draft: TextEdit,
    filter: TextEdit,
    folder: usize,
    notes: TextEdit,
    include: bool,
    compression: f32,
    progress: cloudiful_ui::ProgressMotion,
    archive_format: SelectState,
    zip: bool,
    replace: bool,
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
    fn reset(&mut self) {
        *self = Self {
            recording: self.recording.take(),
            dark: self.dark,
            speed: self.speed,
            ..Self::default()
        };
    }

    fn toggle(&mut self) {
        self.encryption.toggle(self.encrypt, self.speed);
        self.encrypt = !self.encrypt;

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
    let width = cx.window_width();
    if s.recording.is_some() {
        // Keep exported motion independent of accessibility settings on the recording host.
        cx.reduced_motion(s.speed.disabled());
        return row()
            .w_full()
            .h_full()
            .child(pane(s, false, width / 2.).key("light").w_frac(0.5))
            .child(pane(s, true, width / 2.).key("dark").w_frac(0.5));
    }
    pane(s, s.dark, width)
}

fn pane(s: &Gallery, dark: bool, width: f32) -> El {
    let k = kit(dark);
    let c = &k.c;
    let mut overlays = vec![];
    let page = col()
        .w_full()
        .h_full()
        .fill(c.page)
        .scroll(ScrollSpec::default())
        .child(controls(s, &k, dark, &mut overlays));
    if !s.notices.is_empty() {
        overlays.push(
            s.notices
                .region(&k, width, 64., s.speed, |s: &mut Gallery| &mut s.notices),
        );
    }
    root(
        cloudiful_ui::scroll_bar(&k, page.key("gallery-page")),
        overlays,
    )
    .on_window_focus(|s: &mut Gallery, focused, _: &mut Tx| {
        if !focused {
            s.password.set_revealed(false);
        }
    })
}

fn controls(s: &Gallery, k: &rune_kit::Kit, dark: bool, overlays: &mut Vec<El>) -> El {
    let c = &k.c;
    let theme = segmented_control("theme", "Appearance", &["Light", "Dark"], usize::from(dark))
        .on_pick(|s: &mut Gallery, index, _| s.dark = index == 1)
        .build(k);
    let switch = s
        .encryption
        .control(k, "encryption", s.encrypt, s.speed)
        .label("Encrypt backup")
        .on_toggle(|s: &mut Gallery| {
            s.toggle();
        })
        .build();

    let visible = s.password.is_revealed();
    let eye = password_toggle(
        k,
        "reveal",
        visible,
        if visible {
            "Hide password"
        } else {
            "Show password"
        },
        Gallery::reveal,
    );
    let password = secure_field(&s.password)
        .revealed(visible)
        .input_label("Backup password")
        .placeholder("Backup password")
        .width(None)
        .trailing(eye)
        .on_edit(|s: &mut Gallery| &mut s.password)
        .build(k)
        .key("password")
        .w_full()
        .on_focus_within_change(|s: &mut Gallery, focused, _| {
            if !focused {
                s.password.set_revealed(false);
            }
        });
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
    .build(k);

    const DIRECTION: SplitDirection = SplitDirection::Down;
    if s.toast_menu {
        let mut menu = col()
            .key("toast-menu")
            .role("menu")
            .label("Add multiple toasts")
            .focus_group()
            .w(140.)
            .padding(space::XS)
            .fill(c.surface_raised)
            .border(1., c.border_muted)
            .radius(k.radius.lg)
            .anchored("burst", DIRECTION.side(), rune::Align::End, 6.)
            .anchored_flip(false)
            .modal(true, |s: &mut Gallery| s.toast_menu = false)
            .focus_return("burst");
        for count in [2, 4] {
            menu = menu.child(
                button(ButtonKind::Ghost, format!("Add {count} toasts"))
                    .key(format!("add-{count}"))
                    .on_press(move |s: &mut Gallery| {
                        s.toast_menu = false;
                        for _ in 0..count {
                            s.notify();
                        }
                    })
                    .build(k)
                    .w_full(),
            );
        }
        overlays.push(menu);
    }
    let toast_actions = row()
        .gap(space::SM)
        .flex_wrap()
        .child(split_button(
            k,
            primary("Add toast").key("add").on_press(Gallery::notify),
            "burst",
            "Add multiple toasts",
            DIRECTION,
            s.toast_menu,
            |s: &mut Gallery| s.toast_menu = true,
        ))
        .child(
            button(ButtonKind::Danger, "Dismiss all")
                .disabled(s.notices.items().is_empty())
                .key("dismiss")
                .on_press(|s: &mut Gallery| s.notices.dismiss())
                .build(k),
        );
    let name = field(&s.draft)
        .key("name")
        .label("Plan name")
        .placeholder("Weekly archive")
        .leading_icon(&rune_kit::glyphs::CURSOR_TEXT)
        .trailing(
            icon_button(k.glyph.close, "Clear plan name")
                .disabled(s.draft.text.is_empty())
                .on_press(|s: &mut Gallery, tx: &mut Tx| {
                    s.draft = TextEdit::default();
                    s.reviewed = false;
                    tx.focus_in("name", "input", false);
                })
                .build(k)
                .key("clear-name"),
        )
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
    let mut group = cloudiful_ui::radio_group(
        "storage",
        "Storage",
        s.destination,
        |s: &mut Gallery, i, _| {
            s.destination = i;
            s.reviewed = false;
        },
    );
    for (i, (title, description)) in [
        ("This device", "64 GB available"),
        ("External drive", "128 GB available"),
        ("Network folder", "Not connected"),
    ]
    .into_iter()
    .enumerate()
    {
        group = group.item(
            selection_card(format!("storage-{i}"), title, s.destination == i)
                .secondary(description)
                .disabled(i == 2)
                .into_item(k),
        );
    }
    destinations = destinations
        .child(group.build())
        .child(storage_breakdown(s, k));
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
            button(ButtonKind::GhostMuted, "Reset")
                .key("reset")
                .on_press(Gallery::reset)
                .build(k),
        )
        .child(
            if s.reviewed {
                secondary("Edit plan")
            } else {
                primary("Review plan")
            }
            .key("review")
            .on_press(|s: &mut Gallery| s.reviewed = !s.reviewed)
            .build(k),
        );

    let section = |title: &'static str, control: El| {
        row()
            .w_full()
            .center_y()
            .gap(space::SM)
            .flex_wrap()
            .child(text(title).font(heading(k)).color(c.text_base).grow(1.0))
            .child(control)
    };
    let static_controls = col()
        .w_full()
        .gap(space::SM)
        .child(section("Static controls", theme))
        .child(stepper(["Source", "Plan", "Review"], if s.reviewed { 2 } else { 1 }).build(k))
        .child(statuses);
    let animated_controls = col()
        .w_full()
        .gap(space::MD)
        .child(section("Animated controls", speed))
        .child(name)
        .child(settings_row("Encrypt backup", switch).build(k))
        .child(password)
        .child(settings_row("Toast notifications", toast_actions).build(k))
        .child(destinations)
        .child(frequency)
        .child(
            row()
                .items_center()
                .gap(space::MD)
                .child(cloudiful_ui::loading(k, "Preparing archive"))
                .child(cloudiful_ui::skeleton(k, 2).w(98.))
                .child(
                    progress_bar(k, None)
                        .label("Preparing archive")
                        .grow(1.)
                        .shrink(),
                ),
        )
        .child(archive_options(s, k, overlays))
        .child(actions);
    col()
        .w_full()
        .padding(space::XL)
        .gap(space::XL)
        .child(static_controls)
        .child(animated_controls)
}

fn storage_breakdown(s: &Gallery, k: &rune_kit::Kit) -> El {
    let (backups, other, free) = if s.destination == 0 {
        (112, 80, 64)
    } else {
        (64, 320, 128)
    };
    let mut bar = segmented_bar("storage-usage");
    let mut legend = row().w_full().flex_wrap().gap(space::MD);
    for (label, value, color) in [
        ("Backups", backups, k.c.text_accent),
        ("Other files", other, k.c.warning.fg),
        ("Free", free, k.c.success.fg),
    ] {
        bar = bar.segment(value.into(), color);
        legend = legend.child(
            row()
                .center_y()
                .gap(space::XS)
                .child(rune::el().size(8., 8.).radius(4.).fill(color))
                .child(
                    text(format!("{label} {value} GB"))
                        .font(k.ty.text_xsmall)
                        .color(k.c.text_muted),
                ),
        );
    }
    col()
        .w_full()
        .gap(space::SM)
        .child(bar.build(k).a11y_hidden())
        .child(legend)
}

fn archive_options(s: &Gallery, k: &rune_kit::Kit, overlays: &mut Vec<El>) -> El {
    let filter = search_field(k, &s.filter, "Filter folders")
        .key("filter")
        .on_edit(|s: &mut Gallery| &mut s.filter)
        .build(k);
    let mut folders = col()
        .key(if k.dark {
            "folders-dark"
        } else {
            "folders-light"
        })
        .h(100.)
        .w_full()
        .gap(space::XS)
        .scroll(ScrollSpec::default());
    let query = s.filter.text.trim().to_lowercase();
    let mut found = false;
    for (i, name) in ["Documents", "Photos", "Music", "Projects", "Videos"]
        .iter()
        .copied()
        .enumerate()
    {
        if !name.to_lowercase().contains(&query) {
            continue;
        }
        found = true;
        folders = folders.child(
            list_item(k, name, name, s.folder == i)
                .on_press(move |s: &mut Gallery| s.folder = i)
                .child(avatar(k, name))
                .child(text(name).font(k.ty.ui_medium).color(k.c.text_base)),
        );
    }
    if !found {
        folders = folders.child(empty_state(k, "No matching folders", "empty"));
    }
    let folder = cloudiful_ui::scroll_bar(k, folders);
    let format = select(
        if k.dark {
            "format-dark"
        } else {
            "format-light"
        },
        "Archive format",
        [
            SelectOption::new("tar", "TAR"),
            SelectOption::new("zip", "ZIP"),
        ],
    )
    .current(Some(if s.zip { "zip" } else { "tar" }))
    .width(100.)
    .open_state(&s.archive_format, |s: &mut Gallery| &mut s.archive_format)
    .on_choose(|s: &mut Gallery, id: &str, _: &mut Tx| s.zip = id == "zip")
    .build(k, overlays);
    let include = checkbox(s.include, "Include hidden files")
        .on_toggle(|s: &mut Gallery| s.include = !s.include)
        .build(k);
    let compression = slider("compression", "Compression", s.compression, 0.0..=100.0, 1.)
        .width(140.)
        .hide_label()
        .on_change(|s: &mut Gallery, value, _| s.compression = value)
        .build(k);
    let conflicts = cloudiful_ui::radio_group(
        "conflicts",
        "File conflicts",
        usize::from(s.replace),
        |s: &mut Gallery, i, _| s.replace = i == 1,
    )
    .items_container(row().items_center().gap(space::SM))
    .item(cloudiful_ui::radio("skip", "Skip", !s.replace).into_item(k))
    .item(cloudiful_ui::radio("replace", "Replace", s.replace).into_item(k))
    .build();
    let notes = text_area(&s.notes, "Archive notes")
        .placeholder("Archive notes")
        .on_edit(|s: &mut Gallery| &mut s.notes)
        .build(k);
    card(
        k,
        "archive-options",
        vec![
            row()
                .w_full()
                .gap(space::MD)
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .gap(space::XS)
                        .child(filter)
                        .child(folder),
                )
                .child(
                    col()
                        .grow(1.)
                        .min_w(0.)
                        .gap(space::SM)
                        .child(settings_row("Format", format).build(k))
                        .child(include)
                        .child(conflicts),
                ),
            settings_row(
                format!("Compression · {:.0}%", s.compression),
                row()
                    .items_center()
                    .gap(space::MD)
                    .child(
                        s.progress
                            .ring(k, s.compression / 100., s.speed)
                            .label("Compression"),
                    )
                    .child(compression),
            )
            .build(k),
            s.progress
                .bar(k, Some(s.compression / 100.), s.speed, k.c.border_active)
                .label("Compression level")
                .motion(k.motion.control),
            notes,
        ],
    )
}

// Run with `cargo run --example gallery -- --record-gif gallery.gif` and FFmpeg on PATH.
fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let record = args.next().as_deref() == Some(std::ffi::OsStr::new("--record-gif"));
    let width = if record { 1240. } else { 620. };
    let height = if record { 1120. } else { 840. };
    let mut spec = AppSpec::new(
        "Cloudiful controls",
        (width, height),
        Gallery::default,
        view,
    );
    spec.poll = Some(|s, _, tx| {
        let mut changed = false;
        if let Some(mut recording) = s.recording.take() {
            changed = recording.poll(s, tx);
            s.recording = Some(recording);
        }
        changed |= s.notices.poll(tx, WakeKey::new(1), s.speed, true);
        if s.encryption.poll(s.speed) | s.progress.poll(Some(s.compression / 100.), s.speed) {
            tx.wake_after_key(WakeKey::new(2), Duration::from_millis(16));
            return true;
        }
        changed
    });
    let app = App::new(spec);
    if !record {
        app.run();
        return Ok(());
    }
    let path = std::path::PathBuf::from(args.next().unwrap_or_else(|| "gallery.gif".into()));
    if path.exists() || args.next().is_some() {
        return Err("Usage: gallery --record-gif [new-output.gif] (requires ffmpeg)".into());
    }
    let (recording, writer) = record::Recording::new(path);
    let state = Gallery {
        recording: Some(recording),
        password: cloudiful_ui::secure_edit("demo-only"),
        ..Default::default()
    };
    let result = app.args([]).with_state(state).try_run();
    let encoded = writer.join().map_err(|_| "GIF writer panicked")?;
    result?;
    encoded.map_err(|e| format!("Gallery recording failed: {e}"))
}
