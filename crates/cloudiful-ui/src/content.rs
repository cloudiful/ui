use crate::{space, text_style};
use rune::{El, col, el, row, text};
use rune_kit::{Kit, Loader, Progress};

pub fn card(k: &Kit, key: impl Into<String>, children: Vec<El>) -> El {
    col()
        .key(key.into())
        .w_full()
        .gap(space::SM)
        .padding(space::MD)
        .radius(k.radius.lg)
        .fill(k.c.surface_base)
        .border(1., k.c.border_base)
        .children(children)
}

pub fn avatar(k: &Kit, name: &str) -> El {
    let initial = name.trim_start().chars().next().unwrap_or('?');
    el().size(34., 34.)
        .radius(k.radius.lg)
        .center()
        .fill(k.c.layer_03)
        .child(
            text(initial.to_string())
                .font(text_style(k, 15., 500.))
                .color(k.c.text_accent),
        )
        .a11y_hidden()
}

pub fn list_item(k: &Kit, key: impl Into<String>, label: impl Into<String>, selected: bool) -> El {
    row()
        .key(key.into())
        .role("button")
        .label(label.into())
        .focusable(true)
        .press_on_return()
        .gap(space::SM)
        .items_center()
        .padding(space::SM)
        .radius(k.radius.md)
        .fill(if selected {
            k.c.bg_accent
        } else {
            k.c.surface_base
        })
        .hover_fill(k.c.hover)
        .motion(k.motion.control)
        .child(
            el().key("selection")
                .pin(Some(0.), Some(6.), None, Some(6.))
                .w(3.)
                .radius(1.5)
                .fill(k.c.text_accent)
                .scale_xy(1., if selected { 1. } else { 0.12 })
                .scale_motion(rune::Spring::new(0.32, 0.15))
                .opacity(if selected { 1. } else { 0. })
                .opacity_motion(k.motion.control)
                .a11y_hidden(),
        )
}

pub fn empty_state(k: &Kit, message: impl Into<String>, key: impl Into<String>) -> El {
    text(message.into())
        .key(key.into())
        .transition(rune::Transition::opacity())
        .motion(k.motion.control)
        .font(k.ty.text_xsmall_medium)
        .color(k.c.text_muted)
        .w_full()
        .wrap()
        .wrap_anywhere()
}

pub fn progress_bar(k: &Kit, value: Option<f32>) -> El {
    progress_bar_color(k, value, value, k.c.border_active)
}

pub(crate) fn progress_bar_color(
    k: &Kit,
    value: Option<f32>,
    shown: Option<f32>,
    color: rune::Color,
) -> El {
    let Some(value) = value.filter(|v| v.is_finite()) else {
        return Progress::new(None)
            .height(space::XS)
            .track_color(k.c.border_base)
            .color(color)
            .build(k);
    };
    let value = value.clamp(0., 1.);
    let fill = el()
        .key("fill")
        .w_frac(shown.unwrap_or(value).clamp(0., 1.))
        .h_full()
        .radius(space::XS)
        .fill(color)
        .motion(rune::Spring::NONE);
    progress_track(k)
        .clip_soft(0.)
        .role("progressbar")
        .range_value(value.into(), 0., 1.)
        .a11y_value(format!("{:.0}%", value * 100.))
        .child(fill)
}

pub(crate) fn progress_track(k: &Kit) -> El {
    row()
        .w_full()
        .h(space::XS)
        .radius(space::XS)
        .fill(k.c.border_base)
}

pub fn skeleton(k: &Kit, lines: usize) -> El {
    rune_kit::Skeleton::new()
        .lines(lines.max(1))
        .height(10.)
        .radius(k.radius.sm)
        .color(k.c.border_base)
        .build(k)
        .a11y_hidden()
        .transition(rune::Transition::opacity())
}

pub fn loading(k: &Kit, label: impl Into<String>) -> El {
    let label = label.into();
    row()
        .role("status")
        .label(label.clone())
        .items_center()
        .gap(space::SM)
        .child(
            Loader::new()
                .size(16.)
                .color(k.c.text_accent)
                .build(k)
                .a11y_hidden(),
        )
        .child(
            text(label)
                .font(k.ty.text_xsmall_medium)
                .color(k.c.text_muted)
                .shrink()
                .wrap(),
        )
        .transition(rune::Transition::opacity())
        .motion(k.motion.control)
}

#[track_caller]
pub fn scroll_bar(k: &Kit, viewport: El) -> El {
    use rune_kit::{ScrollBar, ScrollBarStyle};
    let style = ScrollBarStyle::from_kit(k)
        .width(4.)
        .hover_width(7.)
        .min_thumb(24.)
        .thumb(k.c.text_muted.alpha(0.45))
        .thumb_hover(k.c.text_muted)
        .fade(k.motion.control, k.motion.disclosure);
    viewport.scroll_bar_styled(style)
}
