//! Desktop GTK theming: a generated GTK 3 theme that follows Warm Moon's
//! live palette and shared background opacity, plus the matching GTK
//! settings and user font.
//!
//! GTK dialogs (the file picker used by browsers and other GTK apps) are
//! separate from the file manager. This module paints them with the same
//! Rosé Pine Moon palette as the Warm Moon shell: one translucent base
//! background across the window, with the opacity setting applied directly
//! (60% opacity is alpha 0.60, no conversion). The theme regenerates whenever
//! a colour or the opacity changes in Warm Moon Settings.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crabshell::prelude::Color;

use crate::config;
use crate::icons;

pub const THEME_NAME: &str = "WarmMoon";
const FONT_NAME: &str = "Rubik";
const FONT_SIZE: &str = "10.5";
const RUBIK: &[u8] = include_bytes!("assets/fonts/Rubik-VF.ttf");

fn hex(color: Color) -> String {
  format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

fn rgba(color: Color, alpha: f32) -> String {
  format!(
    "rgba({}, {}, {}, {:.2})",
    color.r,
    color.g,
    color.b,
    alpha.clamp(0.0, 1.0)
  )
}

/// Build the GTK 3 stylesheet for `palette`. The classes and tokens mirror
/// Warm Moon's shell styles (`theme.rs`) and Cajonera's semantic palette so
/// the picker, dialogs and shell all read as one desktop.
pub fn render_css(palette: &config::Palette, opacity: f32) -> String {
  let black = Color::hex("#000000");
  let base = palette.base;
  let panel = palette.panel;
  let border = palette.border;
  let text = palette.text;
  let muted = palette.muted;
  let accent = palette.accent;
  let danger = palette.danger;
  let highlight = palette.highlight;
  let info = palette.info;
  let secondary = palette.secondary;

  // Warm Moon's derived shell tones.
  let overlay = panel.mix(border, 0.42);
  let hover = panel.mix(border, 0.59);
  let strong = panel.mix(border, 0.70);
  let divider = border.mix(base, 0.35);
  let border_subtle = border.mix(base, 0.50);
  let border_strong = border.mix(text, 0.30);
  let inset = base.mix(black, 0.18);
  let disabled = muted.mix(base, 0.30);

  // Accent states.
  let accent_hover = accent.mix(text, 0.18);
  let accent_active = accent.mix(base, 0.11);
  let accent_tint = panel.mix(accent, 0.22);
  let accent_tint_hover = panel.mix(accent, 0.30);
  let accent_line = panel.mix(accent, 0.55);
  let accent_disabled = panel.mix(accent, 0.25);
  let row_selected = base.mix(accent, 0.26);
  let row_selected_hover = base.mix(accent, 0.34);
  let sidebar_selected = panel.mix(accent, 0.22);
  let sidebar_selected_hover = panel.mix(accent, 0.30);

  // Danger states.
  let danger_hover = danger.mix(text, 0.18);
  let danger_active = danger.mix(base, 0.12);
  let danger_disabled = panel.mix(danger, 0.25);

  let sidebar_text = text.mix(muted, 0.30);
  let secondary_text = text.mix(muted, 0.30);
  let link = accent;
  let link_hover = accent_hover;
  let link_visited = muted.mix(accent, 0.45);

  let outline = rgba(accent, 0.55);
  let shadow = rgba(black, 0.35);
  // The shared Warm Moon background opacity is a percentage: 60 -> alpha 0.60.
  let window_bg = rgba(base, opacity.clamp(0.0, 100.0) / 100.0);

  let css = CSS
    .replace("%%WINDOW_BG%%", &window_bg)
    .replace("%%BASE%%", &hex(base))
    .replace("%%PANEL%%", &hex(panel))
    .replace("%%BORDER%%", &hex(border))
    .replace("%%BORDER_SUBTLE%%", &hex(border_subtle))
    .replace("%%BORDER_STRONG%%", &hex(border_strong))
    .replace("%%DIVIDER%%", &hex(divider))
    .replace("%%OVERLAY%%", &hex(overlay))
    .replace("%%HOVER%%", &hex(hover))
    .replace("%%STRONG%%", &hex(strong))
    .replace("%%INSET%%", &hex(inset))
    .replace("%%TEXT%%", &hex(text))
    .replace("%%MUTED%%", &hex(muted))
    .replace("%%SIDEBAR_TEXT%%", &hex(sidebar_text))
    .replace("%%SECONDARY_TEXT%%", &hex(secondary_text))
    .replace("%%DISABLED%%", &hex(disabled))
    .replace("%%ACCENT%%", &hex(accent))
    .replace("%%ACCENT_HOVER%%", &hex(accent_hover))
    .replace("%%ACCENT_ACTIVE%%", &hex(accent_active))
    .replace("%%ACCENT_TINT%%", &hex(accent_tint))
    .replace("%%ACCENT_TINT_HOVER%%", &hex(accent_tint_hover))
    .replace("%%ACCENT_LINE%%", &hex(accent_line))
    .replace("%%ACCENT_DISABLED%%", &hex(accent_disabled))
    .replace("%%ROW_SELECTED%%", &hex(row_selected))
    .replace("%%ROW_SELECTED_HOVER%%", &hex(row_selected_hover))
    .replace("%%SIDEBAR_SELECTED%%", &hex(sidebar_selected))
    .replace("%%SIDEBAR_SELECTED_HOVER%%", &hex(sidebar_selected_hover))
    .replace("%%ON_ACCENT%%", &hex(base))
    .replace("%%DANGER%%", &hex(danger))
    .replace("%%DANGER_HOVER%%", &hex(danger_hover))
    .replace("%%DANGER_ACTIVE%%", &hex(danger_active))
    .replace("%%DANGER_DISABLED%%", &hex(danger_disabled))
    .replace("%%ON_DANGER%%", &hex(base))
    .replace("%%HIGHLIGHT%%", &hex(highlight))
    .replace("%%INFO%%", &hex(info))
    .replace("%%SECONDARY%%", &hex(secondary))
    .replace("%%LINK%%", &hex(link))
    .replace("%%LINK_HOVER%%", &hex(link_hover))
    .replace("%%LINK_VISITED%%", &hex(link_visited))
    .replace("%%OUTLINE%%", &outline)
    .replace("%%SHADOW%%", &shadow);
  debug_assert!(!css.contains("%%"));
  css
}

/// Writes the Warm Moon GTK theme, configures GTK 3/4 settings to use it and
/// (on the first call of a shell session) installs Rubik and syncs
/// gsettings. Existing unrelated keys in the settings files are preserved.
pub fn apply_to_desktop(palette: &config::Palette, opacity: f32, full: bool) {
  let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
    return;
  };
  let config_home = std::env::var_os("XDG_CONFIG_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .unwrap_or_else(|| home.join(".config"));
  let data_home = std::env::var_os("XDG_DATA_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .unwrap_or_else(|| home.join(".local/share"));

  let theme_css = data_home
    .join("themes")
    .join(THEME_NAME)
    .join("gtk-3.0")
    .join("gtk.css");
  if let Err(error) = write_if_changed(&theme_css, render_css(palette, opacity).as_bytes()) {
    eprintln!("warm-moon: couldn't write {}: {error}", theme_css.display());
  }

  let font = format!("{FONT_NAME} {FONT_SIZE}");
  for gtk in ["gtk-3.0", "gtk-4.0"] {
    let path = config_home.join(gtk).join("settings.ini");
    // GTK 4 has no Warm Moon theme yet (and GTK 4 is not installed on the
    // target desktop), so leave its theme name alone and share the font and
    // dark preference only.
    let keys: &[(&str, &str)] = if gtk == "gtk-3.0" {
      &[
        ("gtk-theme-name", THEME_NAME),
        ("gtk-application-prefer-dark-theme", "1"),
        ("gtk-font-name", font.as_str()),
      ]
    } else {
      &[
        ("gtk-application-prefer-dark-theme", "1"),
        ("gtk-font-name", font.as_str()),
      ]
    };
    for (key, value) in keys {
      if let Err(error) = icons::set_ini_key(&path, key, value) {
        eprintln!("warm-moon: couldn't write {}: {error}", path.display());
      }
    }
  }

  if !full {
    return;
  }
  if let Err(error) = install_font(&home) {
    eprintln!("warm-moon: couldn't install Rubik for GTK apps: {error}");
  }
  for (key, value) in [("gtk-theme", THEME_NAME), ("color-scheme", "prefer-dark")] {
    match Command::new("gsettings")
      .args(["set", "org.gnome.desktop.interface", key, value])
      .status()
    {
      Ok(status) if status.success() => {}
      Ok(status) => eprintln!("warm-moon: gsettings exited with {status} for {key}={value}"),
      Err(error) => eprintln!("warm-moon: couldn't run gsettings for {key}={value}: {error}"),
    }
  }
}

fn install_font(home: &Path) -> io::Result<()> {
  let dir = home.join(".local/share/fonts");
  let path = dir.join("Rubik-VF.ttf");
  if fs::read(&path).map(|bytes| bytes == RUBIK).unwrap_or(false) {
    return Ok(());
  }
  write_if_changed(&path, RUBIK)?;
  let status = Command::new("fc-cache").arg("-f").arg(&dir).status();
  match status {
    Ok(status) if status.success() => Ok(()),
    Ok(status) => Err(io::Error::other(format!("fc-cache exited with {status}"))),
    Err(error) => Err(error),
  }
}

fn write_if_changed(path: &Path, contents: &[u8]) -> io::Result<()> {
  if fs::read(path).map(|existing| existing == contents).unwrap_or(false) {
    return Ok(());
  }
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent)?;
  }
  let tmp = path.with_extension("tmp");
  fs::write(&tmp, contents)?;
  fs::rename(&tmp, path)?;
  Ok(())
}

const CSS: &str = r#"/* Warm Moon GTK 3 theme — generated from Warm Moon Settings. */
@import url("resource:///org/gtk/libgtk/theme/Adwaita/gtk-contained-dark.css");

/* Named colours for apps that theme themselves through GTK's palette. */
@define-color theme_fg_color %%TEXT%%;
@define-color theme_text_color %%TEXT%%;
@define-color theme_bg_color %%BASE%%;
@define-color theme_base_color %%BASE%%;
@define-color theme_selected_bg_color %%ACCENT%%;
@define-color theme_selected_fg_color %%ON_ACCENT%%;
@define-color insensitive_bg_color %%PANEL%%;
@define-color insensitive_fg_color %%MUTED%%;
@define-color insensitive_base_color %%BASE%%;
@define-color theme_unfocused_fg_color %%MUTED%%;
@define-color theme_unfocused_text_color %%TEXT%%;
@define-color theme_unfocused_bg_color %%BASE%%;
@define-color theme_unfocused_base_color %%BASE%%;
@define-color theme_unfocused_selected_bg_color %%ACCENT%%;
@define-color theme_unfocused_selected_fg_color %%ON_ACCENT%%;
@define-color unfocused_insensitive_color %%DISABLED%%;
@define-color borders %%BORDER_SUBTLE%%;
@define-color unfocused_borders %%BORDER_SUBTLE%%;
@define-color warning_color %%HIGHLIGHT%%;
@define-color error_color %%DANGER%%;
@define-color success_color %%INFO%%;
@define-color content_view_bg %%BASE%%;
@define-color text_view_bg %%INSET%%;

* {
  outline-color: %%OUTLINE%%;
}

/* Windows and surfaces. The root window paints the single translucent base
 * background; panes, sidebars and list views stay transparent so the whole
 * window shares one background without stacking alpha. */
.background {
  background-color: %%WINDOW_BG%%;
  color: %%TEXT%%;
}
.background:backdrop {
  background-color: %%WINDOW_BG%%;
  color: %%MUTED%%;
}
.background.popup {
  background-color: transparent;
}
.content-view {
  background-color: transparent;
}
.content-view:hover,
.content-view:backdrop {
  background-color: transparent;
}
separator {
  background-color: %%DIVIDER%%;
  min-width: 1px;
  min-height: 1px;
}

/* Typography. Label colour is inherited so buttons, selected rows and
 * suggested actions keep their own foreground colour. */
label {
  caret-color: %%ACCENT%%;
}
.dim-label,
.titlebar:not(headerbar) .subtitle,
headerbar .subtitle,
label.separator {
  color: %%MUTED%%;
  opacity: 0.9;
}
label.error,
label.error:disabled {
  color: %%DANGER%%;
}
label.warning,
label.warning:disabled {
  color: %%HIGHLIGHT%%;
}
label selection,
entry selection,
spinbutton:not(.vertical) selection,
textview text selection,
.view text selection,
.card selection {
  background-color: %%ACCENT%%;
  color: %%ON_ACCENT%%;
}

/* Links */
button:link > label,
button:visited > label,
button:link,
button:visited,
*:link {
  color: %%LINK%%;
}
button:link:hover,
button:visited:hover,
button:hover:link,
button:hover:visited,
*:link:hover {
  color: %%LINK_HOVER%%;
}
button:link:visited,
button:visited:visited,
*:link:visited {
  color: %%LINK_VISITED%%;
}
button:link:active,
button:visited:active,
button:active:link,
button:active:visited,
*:link:active {
  color: %%LINK%%;
}
button:link:disabled,
button:visited:disabled,
*:link:disabled,
*:link:disabled:backdrop {
  color: %%DISABLED%%;
}

/* Views, file lists and selected rows */
.view,
iconview,
.view text,
iconview text,
textview text {
  color: %%TEXT%%;
  caret-color: %%ACCENT%%;
  background-color: transparent;
}
.view:backdrop,
iconview:backdrop,
.view text:backdrop,
iconview text:backdrop,
textview text:backdrop {
  color: %%TEXT%%;
  background-color: transparent;
}
.view:disabled,
iconview:disabled,
.view text:disabled,
iconview text:disabled,
textview text:disabled {
  color: %%DISABLED%%;
  background-color: transparent;
}
.view:backdrop:disabled,
iconview:backdrop:disabled,
.view text:backdrop:disabled,
iconview text:backdrop:disabled,
textview text:backdrop:disabled {
  color: %%DISABLED%%;
}
.rubberband,
rubberband,
.content-view rubberband,
.content-view .rubberband,
treeview.view rubberband,
flowbox rubberband {
  border: 1px solid %%ACCENT%%;
  background-color: %%OUTLINE%%;
}
flowbox flowboxchild:selected,
iconview:selected,
iconview:selected:focus,
iconview text:selected,
flowbox flowboxchild:selected,
treeview.view:selected,
treeview.view:selected:focus,
row:selected,
.view:selected,
.view:selected:focus,
.view text:selected,
.view text:selected:focus {
  background-color: %%ROW_SELECTED%%;
  color: %%TEXT%%;
}
.view:backdrop:selected,
.view text:backdrop:selected,
iconview:backdrop:selected,
flowbox flowboxchild:backdrop:selected,
treeview.view:backdrop:selected,
row:backdrop:selected {
  background-color: %%ROW_SELECTED%%;
  color: %%TEXT%%;
}
.view:disabled:selected,
.view text:disabled:selected,
iconview:disabled:selected,
flowbox flowboxchild:disabled:selected,
treeview.view:disabled:selected,
row:disabled:selected {
  background-color: %%ROW_SELECTED%%;
  color: %%MUTED%%;
}
row.activatable:selected:hover,
row.activatable:selected.has-open-popup {
  background-color: %%ROW_SELECTED_HOVER%%;
  color: %%TEXT%%;
}

/* Entries */
spinbutton:not(.vertical),
entry {
  min-height: 32px;
  border: 1px solid %%BORDER_SUBTLE%%;
  border-radius: 8px;
  color: %%TEXT%%;
  background-color: %%INSET%%;
  background-image: none;
  box-shadow: none;
  caret-color: %%ACCENT%%;
}
spinbutton:not(.vertical):hover,
entry:hover {
  border-color: %%BORDER%%;
  background-color: %%INSET%%;
}
spinbutton:focus:not(.vertical),
entry:focus {
  border-color: %%ACCENT%%;
  background-color: %%INSET%%;
  box-shadow: inset 0 0 0 1px %%ACCENT%%;
}
spinbutton:disabled:not(.vertical),
entry:disabled {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
  box-shadow: none;
}
spinbutton:backdrop:not(.vertical),
entry:backdrop {
  color: %%TEXT%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%INSET%%;
  box-shadow: none;
}
spinbutton:backdrop:disabled:not(.vertical),
entry:backdrop:disabled {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
}
spinbutton:not(.vertical) image,
entry image {
  color: %%MUTED%%;
}
spinbutton:not(.vertical) image:hover,
entry image:hover {
  color: %%TEXT%%;
}
spinbutton:not(.vertical) image:active,
entry image:active {
  color: %%ACCENT%%;
}
spinbutton:not(.vertical) image:backdrop,
entry image:backdrop {
  color: %%MUTED%%;
}
entry.error,
spinbutton.error:not(.vertical) {
  color: %%DANGER%%;
  border-color: %%DANGER%%;
}
entry.error selection,
spinbutton.error:not(.vertical) selection {
  background-color: %%DANGER%%;
  color: %%ON_DANGER%%;
}
entry.warning,
spinbutton.warning:not(.vertical) {
  color: %%HIGHLIGHT%%;
  border-color: %%HIGHLIGHT%%;
}
entry.warning selection,
spinbutton.warning:not(.vertical) selection {
  background-color: %%HIGHLIGHT%%;
  color: %%ON_ACCENT%%;
}
entry progress {
  border-color: %%ACCENT%%;
  background-color: transparent;
  box-shadow: none;
}
entry.flat,
entry.flat:focus,
entry.flat:backdrop,
entry.flat:disabled,
spinbutton.flat:not(.vertical) {
  min-height: 0;
  padding: 2px;
  background-color: transparent;
  border-color: transparent;
  border-radius: 0;
  box-shadow: none;
}

/* Buttons */
button,
notebook > header > tabs > arrow {
  min-height: 24px;
  min-width: 16px;
  padding: 4px 12px;
  border: 1px solid %%BORDER_SUBTLE%%;
  border-radius: 8px;
  color: %%TEXT%%;
  background-color: %%PANEL%%;
  background-image: none;
  box-shadow: none;
  text-shadow: none;
  -gtk-icon-shadow: none;
  outline-color: %%OUTLINE%%;
}
button:hover,
notebook > header > tabs > arrow:hover {
  color: %%TEXT%%;
  border-color: %%BORDER%%;
  background-color: %%HOVER%%;
  background-image: none;
  box-shadow: none;
}
button:active,
button:checked,
notebook > header > tabs > arrow:active,
notebook > header > tabs > arrow:checked {
  color: %%TEXT%%;
  border-color: %%ACCENT_LINE%%;
  background-color: %%ACCENT_TINT%%;
  background-image: none;
  box-shadow: none;
}
button:disabled,
notebook > header > tabs > arrow:disabled {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
  background-image: none;
  box-shadow: none;
}
button:backdrop,
notebook > header > tabs > arrow:backdrop {
  color: %%TEXT%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
  background-image: none;
  box-shadow: none;
}
button:backdrop:active,
button:backdrop:checked,
notebook > header > tabs > arrow:backdrop:active,
notebook > header > tabs > arrow:backdrop:checked {
  color: %%TEXT%%;
  border-color: %%ACCENT_LINE%%;
  background-color: %%ACCENT_TINT%%;
  background-image: none;
}
button:backdrop:disabled,
notebook > header > tabs > arrow:backdrop:disabled {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
  background-image: none;
}
button:disabled:active,
button:disabled:checked {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
  background-image: none;
}
button.text-button.image-button label {
  padding-left: 8px;
  padding-right: 8px;
}
button.circular {
  border-radius: 9999px;
  padding: 4px;
}
button.circular:not(.flat):not(.osd):not(:checked):not(:active):not(:disabled):not(:backdrop) {
  color: %%TEXT%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
  background-image: none;
  box-shadow: none;
}
button.circular:hover:not(.osd):not(:checked):not(:active):not(:disabled):not(:backdrop) {
  color: %%TEXT%%;
  border-color: %%BORDER%%;
  background-color: %%HOVER%%;
  background-image: none;
  box-shadow: none;
}

/* Flat, sidebar and titlebar buttons */
button.flat,
button.sidebar-button,
button.titlebutton,
notebook > header > tabs > arrow.flat {
  background-color: transparent;
  background-image: none;
  border-color: transparent;
  box-shadow: none;
  text-shadow: none;
  -gtk-icon-shadow: none;
}
button.flat:hover,
button.sidebar-button:hover,
button.titlebutton:hover {
  background-color: %%HOVER%%;
  border-color: transparent;
  color: %%TEXT%%;
  box-shadow: none;
}
button.flat:active,
button.flat:checked,
button.sidebar-button:active,
button.titlebutton:active {
  background-color: %%ACCENT_TINT%%;
  border-color: transparent;
  color: %%TEXT%%;
  box-shadow: none;
}
button.flat:disabled,
button.sidebar-button:disabled,
button.titlebutton:disabled {
  background-color: transparent;
  color: %%MUTED%%;
  box-shadow: none;
}
button.flat:backdrop,
button.sidebar-button:backdrop,
button.titlebutton:backdrop {
  background-color: transparent;
  color: %%TEXT%%;
  border-color: transparent;
  box-shadow: none;
}
button.flat:backdrop:hover,
button.sidebar-button:backdrop:hover {
  background-color: %%HOVER%%;
  color: %%TEXT%%;
}
button.titlebutton {
  min-width: 0;
  min-height: 0;
  padding: 6px;
  margin: 0 2px;
  border-radius: 9999px;
  color: %%MUTED%%;
}
button.titlebutton:hover {
  color: %%TEXT%%;
}
button.titlebutton.close:hover {
  background-color: %%DANGER%%;
  color: %%ON_DANGER%%;
}
button.titlebutton.close:active {
  background-color: %%DANGER_ACTIVE%%;
  color: %%ON_DANGER%%;
}
button.sidebar-button {
  min-width: 26px;
  min-height: 26px;
  padding: 0;
  margin-top: 3px;
  margin-bottom: 3px;
  border-radius: 9999px;
}

/* Suggested and destructive actions */
button.suggested-action {
  color: %%ON_ACCENT%%;
  border-color: %%ACCENT%%;
  background-color: %%ACCENT%%;
  background-image: none;
  box-shadow: none;
  text-shadow: none;
  -gtk-icon-shadow: none;
  font-weight: bold;
}
button.suggested-action:hover {
  color: %%ON_ACCENT%%;
  border-color: %%ACCENT_HOVER%%;
  background-color: %%ACCENT_HOVER%%;
  background-image: none;
  box-shadow: none;
}
button.suggested-action:active,
button.suggested-action:checked {
  color: %%ON_ACCENT%%;
  border-color: %%ACCENT_ACTIVE%%;
  background-color: %%ACCENT_ACTIVE%%;
  background-image: none;
  box-shadow: none;
}
button.suggested-action:disabled {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%ACCENT_DISABLED%%;
  background-image: none;
  box-shadow: none;
}
button.suggested-action:backdrop {
  color: %%ON_ACCENT%%;
  border-color: %%ACCENT%%;
  background-color: %%ACCENT%%;
  background-image: none;
  box-shadow: none;
}
button.suggested-action:backdrop:active,
button.suggested-action:backdrop:checked {
  color: %%ON_ACCENT%%;
  border-color: %%ACCENT_ACTIVE%%;
  background-color: %%ACCENT_ACTIVE%%;
  background-image: none;
  box-shadow: none;
}
button.suggested-action:backdrop:disabled {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%ACCENT_DISABLED%%;
  background-image: none;
  box-shadow: none;
}
button.suggested-action.flat {
  color: %%ACCENT%%;
  border-color: transparent;
  background-color: transparent;
  background-image: none;
  box-shadow: none;
}
button.suggested-action.flat:hover {
  background-color: %%ACCENT_TINT%%;
  color: %%ACCENT%%;
}
button.suggested-action.flat:disabled,
button.suggested-action.flat:backdrop {
  color: %%DISABLED%%;
  border-color: transparent;
  background-color: transparent;
  background-image: none;
  box-shadow: none;
}
button.destructive-action {
  color: %%ON_DANGER%%;
  border-color: %%DANGER%%;
  background-color: %%DANGER%%;
  background-image: none;
  box-shadow: none;
  text-shadow: none;
  -gtk-icon-shadow: none;
}
button.destructive-action:hover {
  color: %%ON_DANGER%%;
  border-color: %%DANGER_HOVER%%;
  background-color: %%DANGER_HOVER%%;
  background-image: none;
  box-shadow: none;
}
button.destructive-action:active,
button.destructive-action:checked {
  color: %%ON_DANGER%%;
  border-color: %%DANGER_ACTIVE%%;
  background-color: %%DANGER_ACTIVE%%;
  background-image: none;
  box-shadow: none;
}
button.destructive-action:disabled {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%DANGER_DISABLED%%;
  background-image: none;
  box-shadow: none;
}
button.destructive-action:backdrop {
  color: %%ON_DANGER%%;
  border-color: %%DANGER%%;
  background-color: %%DANGER%%;
  background-image: none;
  box-shadow: none;
}
button.destructive-action:backdrop:disabled {
  color: %%MUTED%%;
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%DANGER_DISABLED%%;
  background-image: none;
  box-shadow: none;
}
button.destructive-action.flat {
  color: %%DANGER%%;
  border-color: transparent;
  background-color: transparent;
  background-image: none;
  box-shadow: none;
}

/* Linked button groups */
.linked:not(.vertical) > button:first-child {
  border-top-right-radius: 0;
  border-bottom-right-radius: 0;
}
.linked:not(.vertical) > button:last-child {
  border-top-left-radius: 0;
  border-bottom-left-radius: 0;
}
.linked:not(.vertical) > button:only-child {
  border-radius: 8px;
}
.linked.vertical > button:first-child {
  border-bottom-left-radius: 0;
  border-bottom-right-radius: 0;
}
.linked.vertical > button:last-child {
  border-top-left-radius: 0;
  border-top-right-radius: 0;
}

/* Header bars */
headerbar,
.titlebar:not(headerbar) {
  padding: 0 6px;
  min-height: 46px;
  border-width: 0 0 1px;
  border-style: solid;
  border-color: %%DIVIDER%%;
  border-radius: 0;
  background-color: %%WINDOW_BG%%;
  background-image: none;
  color: %%TEXT%%;
  box-shadow: none;
  text-shadow: none;
  -gtk-icon-shadow: none;
}
headerbar:backdrop,
.titlebar:backdrop:not(headerbar) {
  border-color: %%DIVIDER%%;
  background-color: %%WINDOW_BG%%;
  background-image: none;
  color: %%TEXT%%;
  box-shadow: none;
  transition: none;
}
.titlebar:not(headerbar) .title,
headerbar .title {
  padding-left: 12px;
  padding-right: 12px;
  color: %%TEXT%%;
  font-weight: bold;
}
.titlebar:not(headerbar) .subtitle,
headerbar .subtitle {
  color: %%MUTED%%;
}
.titlebar:backdrop:not(headerbar) .title,
headerbar:backdrop .title {
  color: %%MUTED%%;
}
headerbar entry,
headerbar spinbutton,
headerbar separator:not(.sidebar),
headerbar button {
  margin-top: 6px;
  margin-bottom: 6px;
}
headerbar stackswitcher button:checked,
headerbar button.toggle:checked {
  background-color: %%ACCENT_TINT%%;
  border-color: %%ACCENT_LINE%%;
  color: %%TEXT%%;
}
headerbar stackswitcher button:checked:backdrop,
headerbar button.toggle:checked:backdrop {
  background-color: %%ACCENT_TINT%%;
  border-color: %%ACCENT_LINE%%;
  color: %%TEXT%%;
  box-shadow: none;
}
window.csd > .titlebar:not(headerbar) {
  background-color: %%WINDOW_BG%%;
  background-image: none;
  border-style: none;
  border-color: transparent;
  box-shadow: none;
}

/* Search bars, path bars and toolbars */
searchbar > revealer > box,
.location-bar,
.inline-toolbar,
toolbar {
  border-color: %%DIVIDER%%;
  background-color: transparent;
  background-image: none;
  box-shadow: none;
}
.inline-toolbar,
searchbar > revealer > box,
.location-bar {
  border-style: solid;
  border-color: %%DIVIDER%%;
  background-color: transparent;
}
.inline-toolbar:backdrop,
searchbar > revealer > box:backdrop,
.location-bar:backdrop {
  border-color: %%DIVIDER%%;
  background-color: transparent;
  box-shadow: none;
  transition: none;
}
filechooser .dialog-action-box {
  border-top: 1px solid %%DIVIDER%%;
  background-color: transparent;
}
filechooser .dialog-action-box:backdrop {
  border-top-color: %%DIVIDER%%;
}
filechooser #pathbarbox {
  border-bottom: 1px solid %%DIVIDER%%;
  background-color: transparent;
}
filechooser .path-bar button,
.path-bar button {
  border-radius: 8px;
}
filechooser .path-bar.linked > button,
.path-bar.linked > button {
  border-radius: 8px;
  border-right-style: solid;
  margin-right: 4px;
}
filechooser .path-bar.linked > button:last-child,
.path-bar.linked > button:last-child {
  margin-right: 0;
}

/* Sidebars and file chooser places */
.sidebar {
  border-style: none;
  background-color: transparent;
}
stacksidebar.sidebar:dir(ltr) list,
stacksidebar.sidebar.left list,
stacksidebar.sidebar.left:dir(rtl) list,
.sidebar:not(separator):dir(ltr),
.sidebar:not(separator).left {
  border-right: 1px solid %%DIVIDER%%;
  border-left-style: none;
}
stacksidebar.sidebar:dir(rtl) list,
stacksidebar.sidebar.right list,
.sidebar:not(separator):dir(rtl),
.sidebar:not(separator).right {
  border-left: 1px solid %%DIVIDER%%;
  border-right-style: none;
}
.sidebar:backdrop {
  background-color: transparent;
  border-color: %%DIVIDER%%;
  transition: none;
}
.sidebar list {
  background-color: transparent;
}
separator.sidebar {
  background-color: %%DIVIDER%%;
}
separator.sidebar:backdrop {
  background-color: %%DIVIDER%%;
}
placessidebar,
placessidebar viewport,
placessidebar viewport.frame,
placessidebar > viewport.frame,
placessidebar list {
  background-color: transparent;
  border-style: none;
}
placessidebar row {
  min-height: 34px;
  margin: 1px 8px;
  padding: 0;
  border-radius: 8px;
  color: %%SIDEBAR_TEXT%%;
  background-color: transparent;
}
placessidebar row > revealer {
  padding: 0 10px;
}
placessidebar row:hover {
  background-color: %%OVERLAY%%;
  color: %%TEXT%%;
}
placessidebar row:selected,
placessidebar row:selected:focus {
  background-color: %%SIDEBAR_SELECTED%%;
  color: %%TEXT%%;
}
placessidebar row:selected:hover {
  background-color: %%SIDEBAR_SELECTED_HOVER%%;
  color: %%TEXT%%;
}
placessidebar row:backdrop {
  color: %%SIDEBAR_TEXT%%;
}
placessidebar row:backdrop:selected {
  background-color: %%SIDEBAR_SELECTED%%;
  color: %%TEXT%%;
}
placessidebar row:disabled,
placessidebar row:backdrop:disabled {
  color: %%DISABLED%%;
}
placessidebar row image.sidebar-icon {
  color: %%MUTED%%;
  opacity: 1;
}
placessidebar row:hover image.sidebar-icon {
  color: %%TEXT%%;
}
placessidebar row:selected image.sidebar-icon,
placessidebar row:selected:focus image.sidebar-icon {
  color: %%ACCENT%%;
}
placessidebar row:selected label,
placessidebar row:selected:focus label {
  color: %%TEXT%%;
  font-weight: bold;
}
placessidebar row.sidebar-placeholder-row {
  background-color: %%ACCENT%%;
}
placessidebar row.sidebar-new-bookmark-row {
  color: %%ACCENT%%;
}
placessidebar row:drop(active):not(:disabled) {
  color: %%ACCENT%%;
  box-shadow: inset 0 1px %%ACCENT%%, inset 0 -1px %%ACCENT%%;
}
placessidebar row:drop(active):not(:disabled):selected {
  color: %%ON_ACCENT%%;
  background-color: %%ACCENT%%;
}
row image.sidebar-icon {
  opacity: 0.9;
}
assistant .sidebar {
  background-color: transparent;
  border-top: 1px solid %%DIVIDER%%;
}
assistant .sidebar:backdrop {
  background-color: transparent;
  border-color: %%DIVIDER%%;
}
assistant .sidebar label.highlight {
  background-color: %%ACCENT_TINT%%;
  color: %%TEXT%%;
}

/* Tree views / file chooser list */
treeview.view {
  border-left-color: %%DIVIDER%%;
  border-top-color: %%DIVIDER%%;
}
treeview.view:backdrop {
  border-left-color: %%DIVIDER%%;
  border-top-color: %%DIVIDER%%;
}
treeview.view.separator {
  color: %%DIVIDER%%;
}
treeview.view.expander {
  color: %%MUTED%%;
}
treeview.view.expander:hover {
  color: %%TEXT%%;
}
treeview.view.expander:selected {
  color: %%TEXT%%;
}
treeview.view header button {
  color: %%MUTED%%;
  background-color: transparent;
  background-image: none;
  border-style: none solid solid none;
  border-color: %%DIVIDER%%;
  border-radius: 0;
  box-shadow: none;
  padding: 5px 8px;
  font-weight: bold;
  text-shadow: none;
}
treeview.view header button:hover {
  color: %%TEXT%%;
  background-color: %%OVERLAY%%;
  box-shadow: none;
}
treeview.view header button:active {
  color: %%TEXT%%;
  background-color: transparent;
}
treeview.view header button:backdrop {
  color: %%MUTED%%;
  background-color: transparent;
  border-color: %%DIVIDER%%;
  background-image: none;
}
treeview.view header button:backdrop:disabled {
  border-color: %%DIVIDER%%;
  background-image: none;
}
treeview.view header button:disabled {
  border-color: %%DIVIDER%%;
  background-image: none;
}
treeview.view progressbar {
  background-color: %%ACCENT%%;
  background-image: none;
  box-shadow: none;
}
treeview.view trough {
  background-color: %%OVERLAY%%;
}
treeview.view.progressbar:selected,
treeview.view.progressbar:selected:focus,
treeview.view.progressbar:selected:backdrop {
  background-color: %%PANEL%%;
  background-image: none;
}
treeview ~ scrollbar.vertical {
  border-top-color: %%DIVIDER%%;
}

/* Scrollbars */
scrollbar {
  background-color: transparent;
  border-color: transparent;
  transition: none;
}
scrollbar.top,
scrollbar.bottom,
scrollbar.left,
scrollbar.right {
  border-color: transparent;
}
scrollbar:backdrop {
  background-color: transparent;
  border-color: transparent;
  transition: none;
}
scrollbar slider {
  background-color: %%MUTED%%;
  border-color: transparent;
  box-shadow: none;
}
scrollbar slider:hover {
  background-color: %%TEXT%%;
}
scrollbar slider:hover:active {
  background-color: %%ACCENT%%;
}
scrollbar slider:backdrop {
  background-color: %%DISABLED%%;
}
scrollbar slider:disabled {
  background-color: transparent;
}
scrollbar.overlay-indicator:not(.dragging):not(.hovering) {
  background-color: transparent;
  border-color: transparent;
}
scrollbar.overlay-indicator:not(.dragging):not(.hovering) slider {
  background-color: %%MUTED%%;
  border-color: transparent;
}
scrollbar.overlay-indicator:not(.dragging):not(.hovering) button {
  background-color: %%MUTED%%;
  border-color: transparent;
}

/* Menus, context menus and popovers */
menu,
.menu,
.context-menu {
  margin: 4px;
  padding: 4px 0;
  background-color: %%PANEL%%;
  border: 1px solid %%BORDER_SUBTLE%%;
  color: %%TEXT%%;
}
.csd menu,
.csd .menu,
.csd .context-menu {
  border-radius: 10px;
  border-color: %%BORDER_SUBTLE%%;
  background-clip: padding-box;
}
menu:backdrop,
.menu:backdrop,
.context-menu:backdrop {
  background-color: %%PANEL%%;
}
menu menuitem,
.menu menuitem,
.context-menu menuitem {
  min-height: 16px;
  min-width: 40px;
  padding: 5px 8px;
  color: %%TEXT%%;
  text-shadow: none;
}
menu menuitem:hover,
.menu menuitem:hover,
.context-menu menuitem:hover {
  color: %%TEXT%%;
  background-color: %%HOVER%%;
}
menu menuitem:disabled,
.menu menuitem:disabled,
.context-menu menuitem:disabled {
  color: %%MUTED%%;
}
menu menuitem:disabled:backdrop,
.menu menuitem:disabled:backdrop,
.context-menu menuitem:disabled:backdrop {
  color: %%DISABLED%%;
}
menu menuitem:backdrop,
menu menuitem:backdrop:hover,
.menu menuitem:backdrop,
.menu menuitem:backdrop:hover,
.context-menu menuitem:backdrop,
.context-menu menuitem:backdrop:hover {
  color: %%MUTED%%;
  background-color: transparent;
}
menu > arrow,
.menu > arrow,
.context-menu > arrow {
  background-color: %%PANEL%%;
  border-color: transparent;
  box-shadow: none;
}
menu > arrow.top,
.menu > arrow.top,
.context-menu > arrow.top {
  border-bottom-color: %%DIVIDER%%;
}
menu > arrow.bottom,
.menu > arrow.bottom,
.context-menu > arrow.bottom {
  border-top-color: %%DIVIDER%%;
}
menu > arrow:hover,
.menu > arrow:hover,
.context-menu > arrow:hover {
  background-color: %%HOVER%%;
}
menu > arrow:backdrop,
.menu > arrow:backdrop,
.context-menu > arrow:backdrop {
  background-color: %%PANEL%%;
}
menubar > menuitem:hover {
  color: %%ACCENT%%;
  box-shadow: inset 0 -3px %%ACCENT%%;
}
modelbutton.flat,
.menuitem.button.flat {
  min-height: 26px;
  color: %%TEXT%%;
  border-radius: 6px;
  background-color: transparent;
  background-image: none;
  box-shadow: none;
}
modelbutton.flat:hover,
.menuitem.button.flat:hover {
  background-color: %%HOVER%%;
  color: %%TEXT%%;
}
modelbutton.flat:selected,
.menuitem.button.flat:selected {
  background-color: %%ROW_SELECTED%%;
  color: %%TEXT%%;
}
modelbutton.flat:disabled,
.menuitem.button.flat:disabled {
  color: %%MUTED%%;
}
popover.background {
  padding: 2px;
  background-color: %%PANEL%%;
  color: %%TEXT%%;
  border: 1px solid %%BORDER_SUBTLE%%;
  border-radius: 10px;
  background-clip: padding-box;
  box-shadow: 0 8px 24px %%SHADOW%%;
}
popover.background:backdrop {
  background-color: %%PANEL%%;
  box-shadow: none;
}
popover.background > list,
popover.background > .view,
popover.background > iconview,
popover.background > toolbar {
  background-color: transparent;
  border-style: none;
}
popover.background separator {
  margin: 3px;
  background-color: %%DIVIDER%%;
}
popover.background list separator {
  margin: 0;
}

/* Tooltips */
tooltip.background {
  background-color: %%PANEL%%;
  border: 1px solid %%BORDER_SUBTLE%%;
  border-radius: 8px;
  box-shadow: 0 2px 10px %%SHADOW%%;
}
tooltip * {
  color: %%TEXT%%;
}

/* Check buttons, radio buttons and switches */
check,
radio {
  min-height: 14px;
  min-width: 14px;
  margin: 0 4px;
  border: 1px solid %%BORDER%%;
  border-radius: 4px;
  background-color: %%INSET%%;
  background-image: none;
  box-shadow: none;
  color: %%TEXT%%;
}
radio {
  border-radius: 100%;
}
check:hover,
radio:hover {
  background-color: %%OVERLAY%%;
  border-color: %%BORDER_STRONG%%;
  background-image: none;
}
check:active,
radio:active {
  box-shadow: inset 0 1px 2px %%SHADOW%%;
}
check:checked,
radio:checked,
check:indeterminate,
radio:indeterminate {
  background-color: %%ACCENT%%;
  border-color: %%ACCENT%%;
  color: %%ON_ACCENT%%;
  background-image: none;
  box-shadow: none;
}
check:checked:hover,
radio:checked:hover,
check:indeterminate:hover,
radio:indeterminate:hover {
  background-color: %%ACCENT_HOVER%%;
  border-color: %%ACCENT_HOVER%%;
  color: %%ON_ACCENT%%;
  background-image: none;
}
check:checked:active,
radio:checked:active,
check:indeterminate:active,
radio:indeterminate:active {
  background-color: %%ACCENT_ACTIVE%%;
  border-color: %%ACCENT_ACTIVE%%;
  box-shadow: none;
}
check:disabled,
radio:disabled {
  background-color: %%PANEL%%;
  border-color: %%BORDER_SUBTLE%%;
  color: %%MUTED%%;
  background-image: none;
  box-shadow: none;
}
check:checked:disabled,
radio:checked:disabled,
check:indeterminate:disabled,
radio:indeterminate:disabled {
  background-color: %%ACCENT_DISABLED%%;
  border-color: %%BORDER_SUBTLE%%;
  color: %%MUTED%%;
  background-image: none;
}
check:backdrop,
radio:backdrop {
  background-color: %%INSET%%;
  border-color: %%BORDER_SUBTLE%%;
  background-image: none;
  box-shadow: none;
}
check:checked:backdrop,
radio:checked:backdrop,
check:indeterminate:backdrop,
radio:indeterminate:backdrop {
  background-color: %%ACCENT%%;
  border-color: %%ACCENT%%;
  color: %%ON_ACCENT%%;
  background-image: none;
}
menu menuitem check,
menu menuitem check:hover,
menu menuitem check:disabled,
menu menuitem check:checked,
menu menuitem check:checked:hover,
menu menuitem check:checked:disabled,
menu menuitem check:indeterminate,
menu menuitem check:indeterminate:hover,
menu menuitem check:indeterminate:disabled,
menu menuitem radio,
menu menuitem radio:hover,
menu menuitem radio:disabled,
menu menuitem radio:checked,
menu menuitem radio:checked:hover,
menu menuitem radio:checked:disabled,
menu menuitem radio:indeterminate,
menu menuitem radio:indeterminate:hover,
menu menuitem radio:indeterminate:disabled {
  border-color: %%ACCENT%%;
  background-color: transparent;
  color: %%ACCENT%%;
}
menu menuitem check:checked,
menu menuitem radio:checked {
  color: %%ACCENT%%;
}

switch {
  border: 1px solid %%BORDER_SUBTLE%%;
  border-radius: 14px;
  background-color: %%INSET%%;
  background-image: none;
  color: %%TEXT%%;
  text-shadow: none;
}
switch:checked {
  border-color: %%ACCENT%%;
  background-color: %%ACCENT%%;
  color: %%ON_ACCENT%%;
  background-image: none;
}
switch:backdrop {
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%INSET%%;
  background-image: none;
  color: %%MUTED%%;
}
switch:backdrop:checked {
  border-color: %%ACCENT%%;
  background-color: %%ACCENT%%;
  color: %%ON_ACCENT%%;
}
switch:disabled {
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
  color: %%MUTED%%;
  background-image: none;
}
switch slider {
  margin: -1px;
  min-width: 24px;
  min-height: 24px;
  border: 1px solid %%BORDER_SUBTLE%%;
  border-radius: 50%;
  background-color: %%TEXT%%;
  background-image: none;
  box-shadow: 0 1px 2px %%SHADOW%%;
  color: %%TEXT%%;
}
switch:checked slider {
  border-color: %%ACCENT%%;
  background-color: %%BASE%%;
  color: %%ON_ACCENT%%;
  background-image: none;
}
switch:disabled slider,
switch:backdrop slider {
  background-image: none;
  box-shadow: none;
}

/* Progress bars and scales */
progressbar trough,
scale trough {
  border: 1px solid %%BORDER_SUBTLE%%;
  border-radius: 6px;
  background-color: %%OVERLAY%%;
  box-shadow: none;
}
progressbar progress,
scale highlight {
  border: 1px solid %%ACCENT%%;
  border-radius: 6px;
  background-color: %%ACCENT%%;
  box-shadow: none;
}
progressbar trough:disabled,
scale trough:disabled {
  border-color: %%BORDER_SUBTLE%%;
  background-color: %%PANEL%%;
}
scale slider {
  border: 1px solid %%BORDER_SUBTLE%%;
  background-color: %%TEXT%%;
  background-image: none;
  box-shadow: 0 1px 2px %%SHADOW%%;
}
scale slider:hover {
  background-color: %%TEXT%%;
  border-color: %%ACCENT%%;
}
scale slider:active {
  border-color: %%ACCENT%%;
  background-color: %%ACCENT%%;
}

/* Dialogs and decorations */
messagedialog .titlebar {
  min-height: 20px;
  background-color: %%PANEL%%;
  background-image: none;
  border-style: none;
  border-top-left-radius: 7px;
  border-top-right-radius: 7px;
}
messagedialog.csd.background {
  background-color: %%BASE%%;
  border-bottom-left-radius: 9px;
  border-bottom-right-radius: 9px;
}
messagedialog.csd decoration {
  border-radius: 8px;
  box-shadow: 0 2px 8px 2px %%SHADOW%%, 0 0 0 1px %%BORDER_SUBTLE%%;
}
decoration {
  border-radius: 10px 10px 0 0;
  box-shadow: 0 6px 24px 2px %%SHADOW%%, 0 0 0 1px %%BORDER_SUBTLE%%;
}
.solid-csd decoration {
  margin: 0;
  padding: 4px;
  background-color: %%PANEL%%;
  border: solid 1px %%DIVIDER%%;
  border-radius: 0;
  box-shadow: inset 0 0 0 3px %%BASE%%;
}
.solid-csd decoration:backdrop {
  box-shadow: inset 0 0 0 3px %%BASE%%;
}

/* Notebooks and tabs */
notebook > header {
  border-color: %%DIVIDER%%;
  background-color: %%PANEL%%;
}
notebook > header:backdrop {
  border-color: %%DIVIDER%%;
  background-color: %%PANEL%%;
}
notebook > header tab:hover {
  color: %%TEXT%%;
  background-color: %%HOVER%%;
}
notebook > header tab:checked {
  color: %%TEXT%%;
  background-color: %%ACCENT_TINT%%;
}
notebook > header.top > tabs > tab:checked,
notebook > header.bottom > tabs > tab:checked,
notebook > header.left > tabs > tab:checked,
notebook > header.right > tabs > tab:checked {
  box-shadow: inset 0 -4px %%ACCENT%%;
}
notebook > header.bottom > tabs > tab:checked {
  box-shadow: inset 0 4px %%ACCENT%%;
}
notebook > header.left > tabs > tab:checked {
  box-shadow: inset -4px 0 %%ACCENT%%;
}
notebook > header.right > tabs > tab:checked {
  box-shadow: inset 4px 0 %%ACCENT%%;
}
notebook > stack:not(:only-child) {
  background-color: %%BASE%%;
}
notebook > stack:not(:only-child):backdrop {
  background-color: %%BASE%%;
}

/* Popovers and menus keep their shadow clip; cards inside use panel. */
.card {
  background-color: %%PANEL%%;
  color: %%TEXT%%;
}
"#;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn renders_warm_moon_palette_and_replaces_every_token() {
    let palette = config::Palette::default();
    let css = render_css(&palette, 60.0);
    assert!(css.contains("@import url(\"resource:///org/gtk/libgtk/theme/Adwaita/gtk-contained-dark.css\");"));
    assert!(css.contains("@define-color theme_bg_color #232136;"));
    assert!(css.contains("background-color: rgba(35, 33, 54, 0.60);"));
    assert!(css.contains("background-color: #2a273f;"));
    assert!(css.contains("background-color: #c4a7e7;"));
    assert!(!css.contains("%%"));
    if let Some(path) = std::env::var_os("WM_DUMP_CSS") {
      fs::write(path, css).unwrap();
    }
  }

  #[test]
  fn palette_changes_flow_into_generated_css() {
    let mut palette = config::Palette::default();
    palette.base = Color::hex("#101112");
    palette.panel = Color::hex("#202122");
    palette.accent = Color::hex("#ff8800");
    palette.muted = Color::hex("#a0a0a0");
    palette.danger = Color::hex("#ee3344");
    let css = render_css(&palette, 60.0);
    assert!(css.contains("background-color: rgba(16, 17, 18, 0.60);"));
    assert!(css.contains("background-color: #202122;"));
    assert!(css.contains("background-color: #ff8800;"));
    assert!(css.contains("color: #a0a0a0;"));
    assert!(css.contains("background-color: #ee3344;"));
    assert!(!css.contains("%%"));
  }

  #[test]
  fn opacity_is_used_directly_as_percent_alpha() {
    let palette = config::Palette::default();
    let css = render_css(&palette, 60.0);
    assert!(css.contains(".background {\n  background-color: rgba(35, 33, 54, 0.60);"));
    assert!(css.contains(".background:backdrop {\n  background-color: rgba(35, 33, 54, 0.60);"));
    // Headerbar/titlebar are a separate CSD surface and paint the same
    // translucent base once; content panes stay transparent over the root.
    assert!(css.contains("headerbar,\n.titlebar:not(headerbar) {"));
    assert!(css.contains("  background-color: rgba(35, 33, 54, 0.60);\n  background-image: none;\n  color: #e0def4;"));
    assert!(css.contains(".sidebar {\n  border-style: none;\n  background-color: transparent;"));
    let dim = render_css(&palette, 35.0);
    assert!(dim.contains("background-color: rgba(35, 33, 54, 0.35);"));
    assert!(!dim.contains("rgba(35, 33, 54, 0.60)"));
  }

  #[test]
  fn writes_theme_atomically_to_data_home() {
    let dir = std::env::temp_dir().join(format!("warm-moon-gtk-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let path = dir.join("themes/WarmMoon/gtk-3.0/gtk.css");
    let css = render_css(&config::Palette::default(), 60.0);
    write_if_changed(&path, css.as_bytes()).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), css);
    // Re-writing identical content is a no-op and leaves the file intact.
    write_if_changed(&path, css.as_bytes()).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), css);
    let _ = fs::remove_dir_all(&dir);
  }
}
