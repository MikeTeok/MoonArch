//! Warm Moon palette and styles. The colours read the live settings palette
//! from `config`, so every style closure that calls these helpers follows
//! theme changes. Rosé Pine Moon is the default palette.

use crate::config;
use crabshell::prelude::*;

/// Default shell background colour. Its alpha seeds the default Shell >
/// Theme > Background opacity; the live opacity lives in settings and is
/// shared by the top bar, dock, popovers (control center, calendar, launcher,
/// music, settings, session), volume OSD and lock screen pill.
pub const SHELL_BG: Color = Color::rgba(0x23, 0x21, 0x36, 0x88);
/// Border alpha for the bar and panels; RGB comes from Theme > Border.
pub const BAR_BORDER: Color = Color::rgba(0x56, 0x52, 0x6e, 0x0);

pub const CLEAR: Color = Color::rgba(0, 0, 0, 0);
/// Fixed white for the dock launcher icon and focused-app pill.
pub const WHITE: Color = Color::rgb(255, 255, 255);

fn pal() -> config::Palette {
    config::palette()
}

pub fn base() -> Color {
    pal().base
}
pub fn surface() -> Color {
    pal().panel
}
pub fn border() -> Color {
    pal().border
}
pub fn text() -> Color {
    pal().text
}
pub fn muted() -> Color {
    pal().muted
}
pub fn accent() -> Color {
    pal().accent
}
pub fn secondary() -> Color {
    pal().secondary
}
pub fn highlight() -> Color {
    pal().highlight
}
pub fn danger() -> Color {
    pal().danger
}
pub fn info() -> Color {
    pal().info
}
pub fn active() -> Color {
    pal().active
}

/// Derived tones built from the eleven editable colours, keeping the same
/// role the extended Rosé Pine Moon tones had.
pub fn overlay() -> Color {
    let p = pal();
    p.panel.mix(p.border, 0.42)
}
pub fn muted_hl() -> Color {
    let p = pal();
    p.panel.mix(p.border, 0.7)
}
pub fn faint() -> Color {
    pal().muted.mix(pal().base, 0.32)
}
pub fn highlight_low() -> Color {
    pal().base.mix(pal().panel, 0.5)
}
pub fn highlight_med() -> Color {
    let p = pal();
    p.panel.mix(p.border, 0.59)
}
pub fn hover() -> Color {
    highlight_med()
}
pub fn selected() -> Color {
    highlight_med()
}
pub fn divider() -> Color {
    highlight_med()
}
pub fn pill() -> Color {
    overlay()
}
pub fn track() -> Color {
    overlay()
}
pub fn accent_deep() -> Color {
    pal().accent.mix(pal().base, 0.11)
}
pub fn on_accent() -> Color {
    pal().base
}

/// The shared translucent shell background: the live base colour with the
/// Shell > Theme > Background opacity, used by the bar, dock, panels, OSD
/// and lock pill so they always match.
pub fn shell_bg() -> Color {
    let b = pal().base;
    let opacity = config::opacity().clamp(0.0, 100.0) / 100.0;
    Color::rgba(b.r, b.g, b.b, (opacity * 255.0).round() as u8)
}
pub fn bar_border() -> Color {
    let b = pal().border;
    Color::rgba(b.r, b.g, b.b, BAR_BORDER.a)
}

/// Warm Moon's GTK font on the reference desktop resolves to Noto Sans, with
/// Iosevka Nerd Font as the fallback that draws the bar's Nerd Font glyphs.
pub const SANS: &str = "Noto Sans";
pub const NERD: &str = "Iosevka Nerd Font";
pub const MONO: &str = "Cascadia Code";

pub const fn sans(size: f32) -> Font {
    Font::new(SANS, size)
}
pub const fn medium(size: f32) -> Font {
    Font::new(SANS, size).weight(500)
}
pub const fn nerd(size: f32) -> Font {
    Font::new(NERD, size)
}
pub const fn mono(size: f32) -> Font {
    Font::new(MONO, size)
}

pub const BODY: Font = sans(14.0);
pub fn root_style() -> Style {
    Style::new().color(text()).font(sans(14.0))
}
pub fn card_style() -> Style {
    Style::new()
        .background(surface())
        .radius(18.0)
        .color(text())
        .font(sans(14.0))
}
pub fn label_style() -> Style {
    Style::new().font(sans(14.0)).color(text())
}
pub fn caption_style() -> Style {
    Style::new().font(sans(12.0)).color(muted())
}

pub fn bar_style() -> Style {
    Style::new()
        .background(shell_bg())
        .radius(config::bar().radius)
        .border(1.0, bar_border())
        .color(text())
        .font(sans(14.0))
}
pub fn panel_style() -> Style {
    Style::new()
        .background(shell_bg())
        .radius(18.0)
        .border(1.0, bar_border())
        .color(text())
        .font(sans(14.0))
}
pub fn pill_style() -> Style {
    Style::new()
        .background(overlay().with_alpha(0.8))
        .radius(10.0)
}
pub fn tile_style() -> Style {
    Style::new()
        .background(overlay().with_alpha(0.6))
        .radius(10.0)
}

/// Soft drop shadow, cut out under the box so a translucent background never
/// shows the shadow through itself — only the soft edge outside the rounded
/// shape is drawn.
pub const SHADOW: Shadow = Shadow::new(0.0, 5.0, 26.0, Color::rgba(0, 0, 0, 0x59)).cut_out();

pub const OPEN: Transition = Transition::new(260).easing(Easing::Bezier(0.05, 0.7, 0.1, 1.0));
pub const FADE: Transition = Transition::new(140);
pub const MORPH: Transition = Transition::new(360).easing(Easing::Bezier(0.2, 0.0, 0.0, 1.0));

/// A symbolic icon tinted with the theme text colour.
pub fn icon(name: &'static str, size: u32, tint: impl IntoProp<Option<Color>>) -> Icon {
    Icon::new(name).size(size).tint(tint)
}

/// An application icon for a desktop entry id at `size` logical pixels,
/// falling back to the generic executable icon. PNG overrides placed in
/// `~/.local/share/icons/hicolor/<size>x<size>/apps/<icon>.png` win over a
/// theme icon of the same name, since some app SVGs don't rasterise.
pub fn app_icon(cx: &Cx, id: &str, size: u32) -> IconSource {
    // Re-evaluate icon lookups when the icon theme setting changes.
    let _ = config::icon_theme();
    let resolved = cx.app_icon(id, size);
    if let Some(IconSource::Name(name)) = &resolved {
        if let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) {
            for s in [size, 48, 64] {
                let path = home.join(format!(
                    ".local/share/icons/hicolor/{s}x{s}/apps/{name}.png"
                ));
                if path.is_file() {
                    return IconSource::File(path);
                }
            }
        }
        // Resolve themed icons to one concrete file at the resting size.
        // Otherwise a theme lookup inside a CSS-scaled layer can ask for a
        // different scale and switch to another file (SVG at rest, 512x512
        // PNG while zoomed on hover), changing the icon when hovered.
        if let Some(path) = cx.icon_path(name, size) {
            return IconSource::File(path);
        }
    }
    resolved.unwrap_or_else(|| IconSource::Name("application-x-executable-symbolic".into()))
}

pub fn named(name: &str) -> IconSource {
    IconSource::Name(name.into())
}

pub fn speaker(muted: bool, percent: u32) -> &'static str {
    match (muted, percent) {
        (true, _) | (_, 0) => "audio-volume-muted-symbolic",
        (_, ..34) => "audio-volume-low-symbolic",
        (_, ..67) => "audio-volume-medium-symbolic",
        _ => "audio-volume-high-symbolic",
    }
}
