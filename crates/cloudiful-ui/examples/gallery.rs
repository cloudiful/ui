#[path = "gallery/record.rs"]
mod record;

use cloudiful_ui::{AnimationSpeed, SwitchMotion, ToastOverflow, ToastStack, password_toggle};
use cloudiful_ui::{
    BadgeTone, SplitDirection, ToastTone, badge, field, heading, info_button, kit, primary,
    secondary, segmented_bar, segmented_control, selection_card, space, split_button, stepper,
};
use cloudiful_ui::{ButtonKind, button, icon_button, secure_field};
use cloudiful_ui::{
    avatar, card, checkbox, empty_state, list_item, progress_bar, search_field, select, slider,
    text_area,
};
use rune::{App, AppSpec, Cx, El, ScrollSpec, TextEdit, col, row, text};
use rune::{Tx, WakeKey};
use rune_kit::{SelectOption, SelectState, State, root};
use std::time::{Duration, Instant};

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Buttons,
    Inputs,
    #[default]
    Choices,
    Navigation,
    Data,
    Feedback,
}

const PAGES: [(Page, &str); 6] = [
    (Page::Buttons, "Buttons"),
    (Page::Inputs, "Inputs"),
    (Page::Choices, "Selection"),
    (Page::Navigation, "Navigation"),
    (Page::Data, "Data"),
    (Page::Feedback, "Feedback"),
];
#[derive(Default)]
struct Gallery {
    recording: Option<record::Recording>,
    count: usize,
    toast_menu: bool,
    preview_until: Option<Instant>,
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
    page: Page,
    step: usize,
    tab: usize,
    status: usize,
    paused: bool,
    reduced: std::cell::Cell<bool>,
    next: Option<Instant>,
    loading_until: Option<Instant>,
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
    }
    fn reload(&mut self) {
        self.loading_until = Some(Instant::now() + Duration::from_millis(1200));
    }
    fn cycle(&mut self) {
        match self.page {
            Page::Choices => {
                self.toggle();
                self.include = !self.include;
                self.replace = !self.replace;
                self.archive_format.open();
                self.preview_until = Some(Instant::now() + Duration::from_millis(1050));
            }
            Page::Navigation => {
                self.step = (self.step + 1) % 3;
                self.tab = self.step;
                self.schedule = 1 - self.schedule;
            }
            Page::Data => {
                self.destination = 1 - self.destination;
                self.compression = if self.destination == 0 { 20. } else { 90. };
                self.folder = (self.folder + 1) % 2;
            }
            Page::Feedback => {
                self.toast_menu = true;
                self.preview_until = Some(Instant::now() + Duration::from_millis(1050));
                self.reload();
                self.notices.push(
                    "Preview",
                    ToastTone::Info,
                    Duration::from_millis(1400),
                    ToastOverflow::FadeOldest,
                );
            }
            Page::Buttons => {
                self.help = !self.help;
                self.status = (self.status + 1) % 5;
            }
            Page::Inputs => {}
        }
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
    s.reduced
        .set(cx.system_reduced_motion() || s.speed.disabled());
    let width = cx.window_width();
    if s.recording.is_some() {
        // Keep exported motion independent of accessibility settings on the recording host.
        cx.reduced_motion(s.speed.disabled());
        return row()
            .w_full()
            .h_full()
            .child(overview(s, false, width / 2.).key("light").w_frac(0.5))
            .child(overview(s, true, width / 2.).key("dark").w_frac(0.5));
    }
    pane(s, s.dark, width)
}

fn overview(s: &Gallery, dark: bool, width: f32) -> El {
    let k = kit(dark);
    let mut overlays = vec![];
    let mut columns = row().w_full().gap(space::MD);
    for pages in [
        &[Page::Navigation, Page::Choices, Page::Inputs, Page::Buttons][..],
        &[Page::Data, Page::Feedback][..],
    ] {
        let mut column = col().grow(1.).w(0.).gap(space::MD);
        for &page in pages {
            column = column.child(card(
                &k,
                format!("{page:?}"),
                vec![controls(s, page, &k, &mut overlays)],
            ));
        }
        columns = columns.child(column);
    }
    if !s.notices.is_empty() {
        overlays.push(
            s.notices
                .region(&k, width, 6., s.speed, |s: &mut Gallery| &mut s.notices),
        );
    }
    root(
        col()
            .w_full()
            .h_full()
            .padding(space::MD)
            .gap(space::MD)
            .fill(k.c.page)
            .child(
                text(if dark {
                    "Cloudiful UI   /   Dark"
                } else {
                    "Cloudiful UI   /   Light"
                })
                .font(heading(&k))
                .color(k.c.text_base),
            )
            .child(columns),
        overlays,
    )
}

fn pane(s: &Gallery, dark: bool, width: f32) -> El {
    let k = kit(dark);
    let c = &k.c;
    let mut overlays = vec![];
    let compact = width < 560.;
    let theme = segmented_control("theme", "Appearance", &["Light", "Dark"], usize::from(dark))
        .on_pick(|s: &mut Gallery, i, _| s.dark = i == 1)
        .build(&k);
    let rates = [0, 2, 5, 10, 20];
    let speed = segmented_control(
        "speed",
        "Animation speed",
        &["Off", "0.2×", "0.5×", "1×", "2×"],
        rates
            .iter()
            .position(|&v| AnimationSpeed::from_tenths(v) == s.speed)
            .unwrap_or(3),
    )
    .on_pick(move |s: &mut Gallery, i, _| s.speed = AnimationSpeed::from_tenths(rates[i]))
    .build(&k);
    let mut header = row()
        .w_full()
        .center_y()
        .flex_wrap()
        .gap(space::SM)
        .padding(space::MD)
        .fill(c.surface_base);
    if !compact {
        header = header.child(
            text("Cloudiful UI")
                .font(heading(&k))
                .color(c.text_base)
                .grow(1.),
        );
    }
    header = header.child(theme).child(speed);
    if s.recording.is_none() {
        header = header.child(
            secondary(if s.paused { "Play" } else { "Pause" })
                .disabled(s.reduced.get() || s.page == Page::Inputs)
                .key("play")
                .on_press(|s: &mut Gallery| {
                    s.paused = !s.paused;
                    s.next = None;
                })
                .build(&k)
                .w(66.),
        );
    }
    let mut nav = if compact {
        row().w_full().flex_wrap()
    } else {
        col().w(124.)
    };
    for (page, title) in PAGES {
        nav = nav.child(
            list_item(&k, title, title, page == s.page)
                .on_press(move |s: &mut Gallery| {
                    s.page = page;
                    s.preview_until = None;
                    s.notices.clear();
                    s.next = None;
                    s.archive_format.close();
                    s.toast_menu = false;
                    s.password.set_revealed(false);
                })
                .child(text(title).font(k.ty.ui_medium).color(if page == s.page {
                    c.text_accent
                } else {
                    c.text_base
                })),
        );
    }
    let body = col()
        .key(format!("page-{:?}", s.page))
        .grow(1.)
        .min_w(0.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .child(controls(s, s.page, &k, &mut overlays));
    let layout = if compact { col() } else { row() };
    let page = col().w_full().h_full().fill(c.page).child(header).child(
        layout
            .w_full()
            .grow(1.)
            .min_h(0.)
            .padding(space::MD)
            .gap(space::MD)
            .child(nav.gap(space::XS))
            .child(cloudiful_ui::scroll_bar(&k, body)),
    );
    if !s.notices.is_empty() {
        overlays.push(s.notices.region(
            &k,
            width,
            if compact { 170. } else { 64. },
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

fn controls(s: &Gallery, page: Page, k: &rune_kit::Kit, overlays: &mut Vec<El>) -> El {
    let c = &k.c;
    let stack = col().w_full().gap(space::MD);
    let section = |title: &'static str, control: El| {
        if s.recording.is_some() {
            return control;
        }
        card(
            k,
            title,
            vec![
                text(title).font(k.ty.body_medium).color(c.text_base),
                control,
            ],
        )
    };
    let line = || row().w_full().center_y().gap(space::SM).flex_wrap();
    match page {
        Page::Choices => {
            let switch = s
                .encryption
                .control(k, "encryption", s.encrypt, s.speed)
                .label("Switch")
                .on_toggle(|s: &mut Gallery| {
                    s.toggle();
                })
                .build();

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

            stack
                .child(section("Switch", switch))
                .child(section("Checkbox", include))
                .child(section("Radio", conflicts))
                .child(section("Select", format))
        }
        Page::Inputs => {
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
                .input_label("Password")
                .placeholder("Password")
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
                            tx.focus_in("name", "input", false);
                        })
                        .build(k)
                        .key("clear-name"),
                )
                .on_edit(|s: &mut Gallery| &mut s.draft)
                .build(k);
            let notes = text_area(&s.notes, "Archive notes")
                .placeholder("Archive notes")
                .on_edit(|s: &mut Gallery| &mut s.notes)
                .build(k);

            stack
                .child(section("Text field", name))
                .child(section("Password", password))
                .child(section("Text area", notes))
        }
        Page::Navigation => {
            let schedule = segmented_control(
                "schedule",
                "Frequency",
                &["Daily", "Weekly", "Hourly"],
                s.schedule,
            )
            .segment_state(2, State::Disabled)
            .on_pick(|s: &mut Gallery, index, _| {
                s.schedule = index;
            })
            .build(k);

            let tabs = segmented_control("tabs", "Tabs", &["Files", "Media", "Links"], s.tab)
                .as_tabs()
                .width(None)
                .on_pick(|s: &mut Gallery, i, _| s.tab = i)
                .build(k);
            stack
                .child(section("Tabs", tabs))
                .child(section("Segmented · disabled option", schedule))
                .child(section(
                    "Stepper",
                    stepper(["Source", "Plan", "Review"], s.step)
                        .on_pick(|s: &mut Gallery, i| s.step = i)
                        .build(k),
                ))
        }
        Page::Buttons => {
            let help = info_button("help", if s.help { "Close help" } else { "Help" }, s.help)
                .on_press(|s: &mut Gallery| s.help = !s.help)
                .build(k)
                .on_escape(|s: &mut Gallery, _| s.help = false);
            let mut destinations = col().w_full().gap(space::SM).child(
                row()
                    .center_y()
                    .gap(space::XS)
                    .child(text("Details").font(k.ty.body_medium).color(c.text_base))
                    .child(help),
            );
            if s.help {
                destinations = destinations.child(
                    text("Press Escape to hide details")
                        .key("details")
                        .transition(rune::Transition::opacity())
                        .motion(k.motion.control)
                        .w_full()
                        .wrap_anywhere()
                        .font(k.ty.ui)
                        .color(c.info.fg),
                );
            }

            let (label, tone) = [
                ("Idle", BadgeTone::Neutral),
                ("Running", BadgeTone::Info),
                ("Saved", BadgeTone::Success),
                ("Delayed", BadgeTone::Warning),
                ("Failed", BadgeTone::Error),
            ][s.status];
            stack
                .child(section(
                    "Buttons",
                    line()
                        .child(primary("Primary").on_press(Gallery::notify).build(k))
                        .child(secondary("Secondary").on_press(Gallery::notify).build(k))
                        .child(secondary("Disabled").disabled(true).build(k)),
                ))
                .child(section(
                    "Badge",
                    line()
                        .child(
                            secondary("Next status")
                                .on_press(|s: &mut Gallery| s.status = (s.status + 1) % 5)
                                .build(k),
                        )
                        .child(badge(label, tone).build(k)),
                ))
                .child(section("Info button", destinations))
        }
        Page::Feedback => {
            let anchor = if k.dark { "burst-dark" } else { "burst-light" };
            let direction = if s.recording.is_some() {
                SplitDirection::Up
            } else {
                SplitDirection::Down
            };
            if s.toast_menu {
                let mut menu = col()
                    .key(format!("{anchor}-menu"))
                    .role("menu")
                    .label("Add multiple toasts")
                    .focus_group()
                    .w(140.)
                    .padding(space::XS)
                    .fill(c.surface_raised)
                    .border(1., c.border_muted)
                    .radius(k.radius.lg)
                    .anchored(anchor, direction.side(), rune::Align::End, 6.)
                    .anchored_flip(false)
                    .modal(true, |s: &mut Gallery| s.toast_menu = false)
                    .focus_return(anchor);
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
                overlays.push(cloudiful_ui::menu_transition(menu, direction));
            }
            let toast_actions = row()
                .gap(space::SM)
                .flex_wrap()
                .child(split_button(
                    k,
                    primary("Add toast").key("add").on_press(Gallery::notify),
                    anchor,
                    "Add multiple toasts",
                    direction,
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

            let mut tones = line();
            for (label, tone) in [
                ("Info", ToastTone::Info),
                ("Warning", ToastTone::Warning),
                ("Error", ToastTone::Error),
            ] {
                tones = tones.child(
                    secondary(label)
                        .on_press(move |s: &mut Gallery| {
                            s.notices.push(
                                label,
                                tone,
                                Duration::from_secs(3),
                                ToastOverflow::FadeOldest,
                            )
                        })
                        .build(k),
                );
            }
            let preview = if s.loading_until.is_some() {
                col()
                    .key("busy")
                    .gap(space::SM)
                    .child(
                        line()
                            .child(cloudiful_ui::loading(k, "Loading"))
                            .child(cloudiful_ui::skeleton(k, 2).w(120.)),
                    )
                    .child(progress_bar(k, None).w_full())
            } else {
                line()
                    .key("ready")
                    .child(avatar(k, "Alex"))
                    .child(text("Alex").font(k.ty.ui).color(c.text_base))
            };
            stack
                .child(section(
                    "Loading",
                    col()
                        .gap(space::MD)
                        .child(secondary("Reload").on_press(Gallery::reload).build(k))
                        .child(
                            preview
                                .transition(rune::Transition::opacity())
                                .motion(k.motion.control),
                        ),
                ))
                .child(section(
                    "Toast",
                    col().gap(space::SM).child(tones).child(toast_actions),
                ))
        }
        Page::Data => {
            let mut group = cloudiful_ui::radio_group(
                "storage",
                "Storage",
                s.destination,
                |s: &mut Gallery, i, _| {
                    s.destination = i;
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
            let compression = slider("compression", "Compression", s.compression, 0.0..=100.0, 1.)
                .width(140.)
                .hide_label()
                .on_change(|s: &mut Gallery, value, _| s.compression = value)
                .build(k);

            let mut presets = line();
            for value in [0, 30, 70, 100] {
                presets = presets.child(
                    secondary(format!("{value}%"))
                        .on_press(move |s: &mut Gallery| s.compression = value as f32)
                        .build(k),
                );
            }
            stack
                .child(section(
                    "Progress",
                    col()
                        .gap(space::SM)
                        .child(presets)
                        .child(
                            line()
                                .child(s.progress.ring(k, s.compression / 100., s.speed))
                                .child(compression),
                        )
                        .child(s.progress.bar(
                            k,
                            Some(s.compression / 100.),
                            s.speed,
                            c.border_active,
                        )),
                ))
                .child(section(
                    "Selection cards",
                    col()
                        .gap(space::SM)
                        .child(group.build())
                        .child(storage_breakdown(s, k)),
                ))
                .child(section(
                    "List",
                    col().gap(space::SM).child(filter).child(folder),
                ))
        }
    }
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

// Run with `cargo run --example gallery -- --record-gif gallery.gif` and FFmpeg on PATH.
fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let record = args.next().as_deref() == Some(std::ffi::OsStr::new("--record-gif"));
    let width = if record { 1360. } else { 760. };
    let height = if record { 810. } else { 620. };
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
        let now = Instant::now();
        if let Some(end) = s.preview_until {
            if end <= now {
                if s.archive_format.is_open() {
                    s.zip = !s.zip;
                    s.archive_format.close();
                }
                s.toast_menu = false;
                s.preview_until = None;
                changed = true;
            } else {
                tx.wake_after_key(WakeKey::new(6), end - now);
            }
        }
        if s.recording.is_none()
            && !s.paused
            && !s.reduced.get()
            && !s.speed.disabled()
            && s.page != Page::Inputs
            && (s.preview_until.is_some() || (!s.archive_format.is_open() && !s.toast_menu))
        {
            let interval = Duration::from_millis(3000);
            let mut due = s.next.unwrap_or(now + interval);
            if now >= due {
                s.cycle();
                changed = true;
                due = now + interval;
            }
            s.next = Some(due);
            tx.wake_after_key(WakeKey::new(4), due - now);
        } else {
            s.next = None;
        }
        if let Some(end) = s.loading_until {
            if end <= now {
                s.loading_until = None;
                changed = true;
            } else {
                tx.wake_after_key(WakeKey::new(5), end - now);
            }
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
