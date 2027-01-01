use rune::{Color, Shadow, TextStyle};
use rune_kit::{Elevation, Kit, Palette, Radius, StateColors, Type};

pub const FONT_SANS: &str = "system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif";
pub const FONT_SIZE: f32 = 13.0;

pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 24.0;
}

pub fn text_style(k: &Kit, size: f32, weight: f32) -> TextStyle {
    let size = k.text_size(size);
    TextStyle {
        size,
        weight,
        line_height: size * 1.5,
        ..k.ty.ui
    }
}

pub fn heading(k: &Kit) -> TextStyle {
    TextStyle::new(k.text_size(20.0), 600.0).lh(k.text_size(28.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub dark: bool,
    pub bg: Color,
    pub side: Color,
    pub ink: Color,
    pub muted: Color,
    pub line: Color,
    pub active: Color,
    pub accent: Color,
    pub accent_ink: Color,
    pub radius: f32,
    pub radius_sm: f32,
    pub radius_pill: f32,
    pub font_size: f32,
    pub line_height: f32,
}

impl Tokens {
    pub fn dark() -> Self {
        Self {
            dark: true,
            bg: Color::srgb(0x10141b),
            side: Color::srgb(0x181e28),
            ink: Color::srgb(0xe6ebf3),
            muted: Color::srgb(0xa5b1c3),
            line: Color::srgb(0x2a3240),
            active: Color::srgb(0x243956),
            accent: Color::srgb(0x99c4ff),
            accent_ink: Color::srgb(0x0b1220),
            radius: 6.0,
            radius_sm: 4.0,
            radius_pill: 999.0,
            font_size: FONT_SIZE,
            line_height: FONT_SIZE * 1.5,
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            bg: Color::srgb(0xf7f9fc),
            side: Color::srgb(0xeef2f7),
            ink: Color::srgb(0x10141b),
            muted: Color::srgb(0x4c5a6d),
            line: Color::srgb(0xcbd5e3),
            active: Color::srgb(0xdbe8fb),
            accent: Color::srgb(0x1b5fbd),
            accent_ink: Color::srgb(0xffffff),
            radius: 6.0,
            radius_sm: 4.0,
            radius_pill: 999.0,
            font_size: FONT_SIZE,
            line_height: FONT_SIZE * 1.5,
        }
    }
}

pub fn tokens(dark: bool) -> Tokens {
    if dark {
        Tokens::dark()
    } else {
        Tokens::light()
    }
}

fn state(bg: Color, fg: Color, border: Color, icon: Color) -> StateColors {
    StateColors {
        bg,
        fg,
        border,
        icon,
    }
}

fn palette_for(t: Tokens) -> Palette {
    let overlay = |a: f32| t.ink.alpha(a);
    let success = if t.dark {
        state(
            Color::srgb(0x163025),
            Color::srgb(0x8fe3b0),
            Color::srgb(0x2d6b4b),
            Color::srgb(0x8fe3b0),
        )
    } else {
        state(
            Color::srgb(0xe8f7ee),
            Color::srgb(0x17603a),
            Color::srgb(0xa5d9b9),
            Color::srgb(0x17603a),
        )
    };
    let warning = if t.dark {
        state(
            Color::srgb(0x35280f),
            Color::srgb(0xffd48a),
            Color::srgb(0x775b22),
            Color::srgb(0xffd48a),
        )
    } else {
        state(
            Color::srgb(0xfff4df),
            Color::srgb(0x7a4d00),
            Color::srgb(0xe3c27f),
            Color::srgb(0x7a4d00),
        )
    };
    let danger = if t.dark {
        state(
            Color::srgb(0x3a1d24),
            Color::srgb(0xffb4b4),
            Color::srgb(0x7a3542),
            Color::srgb(0xffb4b4),
        )
    } else {
        state(
            Color::srgb(0xfdecec),
            Color::srgb(0xb42318),
            Color::srgb(0xf0b4ae),
            Color::srgb(0xb42318),
        )
    };
    let info = if t.dark {
        state(
            Color::srgb(0x182c44),
            Color::srgb(0xb9d6ff),
            Color::srgb(0x35577f),
            Color::srgb(0xb9d6ff),
        )
    } else {
        state(
            Color::srgb(0xe9f2ff),
            Color::srgb(0x1753a6),
            Color::srgb(0xabc7ef),
            Color::srgb(0x1753a6),
        )
    };
    let white = Color::WHITE;
    let black = Color::BLACK;
    Palette {
        page: t.bg,
        bg_base: t.bg,
        bg_deep: t.side,
        layer_01: t.side,
        layer_02: t.line,
        layer_03: t.active,
        layer_04: t.active,
        bg_inverse: t.ink,
        bg_contrast: t.accent,
        bg_button_neutral: t.side,
        bg_icon_button_contrast: t.accent,
        bg_accent: t.active,
        submit_highlight: Color::TRANSPARENT,
        submit_hover: overlay(0.14),
        submit_fg: t.accent_ink,
        submit_icon: t.accent_ink,
        text_base: t.ink,
        text_muted: t.muted,
        text_faint: t.muted,
        text_inverse: t.bg,
        text_contrast: t.accent_ink,
        text_accent: t.accent,
        icon_base: t.ink,
        icon_muted: t.muted,
        icon_faint: t.muted,
        icon_inverse: t.bg,
        icon_contrast: t.accent_ink,
        icon_accent: t.accent,
        border_muted: t.line,
        border_base: t.line,
        border_strong: t.muted,
        border_focus: t.accent,
        hover: overlay(0.08),
        pressed: overlay(0.14),
        contrast_hover: overlay(0.12),
        contrast_pressed: overlay(0.20),
        scrim: black.alpha(if t.dark { 0.55 } else { 0.35 }),
        depth_top: white,
        depth_bottom: white.alpha(0.0),
        white,
        black,
        knob: if t.dark { t.ink } else { white },
        knob_on: t.accent,
        success,
        warning,
        danger,
        info,
        surface_base: t.side,
        surface_weak: t.side,
        surface_hover: t.line,
        surface_raised: t.side,
        surface_raised_base: t.side,
        surface_raised_hover: t.line,
        surface_float: t.side,
        surface_disabled: t.line,
        border_weak: t.line,
        border_hover: t.muted,
        border_active: t.accent,
        border_disabled: t.line,
        text_strong: t.ink,
        text_weak: t.muted,
        text_invert_strong: t.bg,
        icon_weaker: t.muted,
        std_border: t.line,
        std_icon: t.muted,
        std_icon_invert: t.bg,
        std_icon_strong: t.ink,
        std_text: t.ink,
    }
}

pub fn palette(dark: bool) -> Palette {
    palette_for(tokens(dark))
}

pub fn dark_palette() -> Palette {
    palette(true)
}

pub fn light_palette() -> Palette {
    palette(false)
}

fn ring(color: Color) -> Shadow {
    Shadow {
        spread: 0.5,
        color,
        ..Shadow::default()
    }
}

fn drop(y: f32, blur: f32, alpha: f32, dark: bool) -> Shadow {
    Shadow {
        y,
        blur,
        color: Color::BLACK.alpha(if dark { alpha * 1.35 } else { alpha }),
        ..Shadow::default()
    }
}

fn elevation_for(t: Tokens) -> Elevation {
    let mut elevation = Elevation::default().with_input(vec![ring(t.line)]);
    elevation.raised = vec![ring(t.line)];
    elevation.floating = vec![drop(4.0, 12.0, 0.14, t.dark), ring(t.line)];
    elevation.overlay = vec![drop(8.0, 32.0, 0.18, t.dark), ring(t.line)];
    elevation.button_neutral.clear();
    elevation.button_contrast.clear();
    elevation.elements = vec![drop(1.0, 2.0, 0.12, t.dark)];
    elevation.switch_off = vec![ring(t.line)];
    elevation.switch_on = vec![];
    elevation.md = vec![drop(4.0, 12.0, 0.14, t.dark)];
    elevation.knob.clear();
    elevation
}

fn type_for(t: Tokens) -> Type {
    let line = t.line_height;
    let ui = TextStyle::new(t.font_size, 400.0).lh(line);
    let ui_medium = TextStyle::new(t.font_size, 500.0).lh(line);
    Type {
        ui,
        ui_medium,
        ui_compact: ui.lh(16.0),
        small: TextStyle::new(11.0, 600.0).lh(16.5).tracking(0.33),
        small_medium: TextStyle::new(11.0, 600.0).lh(16.5).tracking(0.33),
        body: TextStyle::new(14.0, 400.0).lh(21.0),
        body_medium: TextStyle::new(14.0, 500.0).lh(21.0),
        text_small: TextStyle::new(13.0, 400.0).lh(19.5),
        text_small_medium: TextStyle::new(13.0, 500.0).lh(19.5),
        text_xsmall: TextStyle::new(12.0, 400.0).lh(18.0),
        text_xsmall_medium: TextStyle::new(12.0, 500.0).lh(18.0),
        mono: TextStyle::new(12.0, 400.0).mono().lh(18.0),
    }
}

pub fn kit(dark: bool) -> Kit {
    let t = tokens(dark);
    let base = Kit::neutral(dark);
    let mut k = Kit {
        c: palette_for(t),
        elevation: elevation_for(t),
        ty: type_for(t),
        radius: Radius {
            xs: 2.0,
            sm: t.radius_sm,
            md: t.radius,
            lg: 8.0,
            xl: 12.0,
        },
        invalid_text: true,
        ..base
    };
    k.motion.control = rune::Spring::new(0.26, 0.0);
    k.motion.overlay = rune::Spring::new(0.28, 0.0);
    k.motion.disclosure = rune::Spring::new(0.32, 0.0);
    k.motion = k
        .motion
        .hover_motion(rune::Spring::new(0.14, 0.), k.motion.control)
        .press_motion(rune::Spring::new(0.10, 0.), k.motion.control);
    let mut buttons = rune_kit::ButtonMetrics::kit(&k);
    buttons.small.height = 24.;
    buttons.regular.height = 28.;
    buttons.large.height = 32.;
    k.metrics.button = Some(buttons);
    k.metrics.radio_look = Some(rune_kit::RadioLook {
        checked_fill: Some(t.accent),
        checked_border: Some(t.accent),
        unchecked_border: Some(t.muted),
        dot_fill: Some(t.accent_ink),
        dot_size: 7.,
        border_width: 1.,
        ..rune_kit::RadioLook::flat(&k)
    });
    k.metrics.checkbox = Some(rune_kit::CheckboxColors {
        fill: t.accent,
        border: t.accent,
        mark: t.accent_ink,
        unchecked_border: Some(t.muted),
        ..rune_kit::CheckboxColors::kit(&k)
    });
    k.metrics.switch_look = Some(rune_kit::SwitchLook::flat(&k));
    k.metrics.segmented = Some(rune_kit::SegmentedMetrics {
        height: 30.,
        padding_x: 8.,
        radius: k.radius.lg,
        inset: 3.,
        gap: 3.,
    });
    k.metrics.segmented_look = Some(rune_kit::SegmentedLook {
        track_fill: t.ink.alpha(0.06),
        track_border_width: 0.,
        indicator_fill: if dark {
            t.line.mix(t.muted, 0.05)
        } else {
            Color::WHITE
        },
        hover_fill: t.ink.alpha(0.05),
        ..rune_kit::SegmentedLook::recessed(&k)
    });
    k.metrics.progress = Some(rune_kit::ProgressMetrics {
        border_width: 0.,
        height: space::XS,
        ..rune_kit::ProgressMetrics::kit(&k)
    });
    k
}
