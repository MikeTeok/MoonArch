//! Keeps Aurora's Warm Moon theme in sync with Warm Moon's live palette and
//! background opacity, and enables Aurora's theme hot reload.

use crate::config::Palette;
use crabshell::prelude::Color;
use std::fs;
use std::path::PathBuf;

const THEME_ID: &str = "warm-moon";

fn config_home() -> Option<PathBuf> {
  std::env::var_os("XDG_CONFIG_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .or_else(|| {
      std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
    })
}

fn data_home() -> Option<PathBuf> {
  std::env::var_os("XDG_DATA_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .or_else(|| {
      std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
    })
}

fn theme_path() -> Option<PathBuf> {
  config_home().map(|dir| dir.join("steaminrust/themes").join(THEME_ID).join("theme.toml"))
}

fn app_ron_path() -> Option<PathBuf> {
  data_home().map(|dir| dir.join("steaminrust/app.ron"))
}

fn hex(color: Color) -> String {
  format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

fn hex_alpha(color: Color, alpha: f32) -> String {
  let byte = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
  if byte >= 255 {
    hex(color)
  } else {
    format!("#{:02x}{:02x}{:02x}{:02x}", color.r, color.g, color.b, byte)
  }
}

/// Generates the Aurora `theme.toml` for the live Warm Moon palette. The
/// background/panel alpha values preserve a single 60% outer layer at Warm
/// Moon's default opacity while keeping cards slightly more opaque.
pub fn theme_toml(palette: &Palette, opacity: f32) -> String {
  let shell_alpha = opacity.clamp(0.0, 100.0) / 100.0;
  let card_alpha = (shell_alpha + 0.20).min(1.0);
  let raised_alpha = (shell_alpha + 0.27).min(1.0);
  let hover = palette.panel.mix(palette.border, 0.42);
  let faint = palette.muted.mix(palette.base, 0.32);

  format!(
    r#"[meta]
id = "warm-moon"
name = "Warm Moon"
version = "1.0.0"
author = "MikeTeok"
description = "Rosé Pine Moon palette synced automatically from Warm Moon settings."

[theme]
base = "NEVKO"
dark = true

# Background/panel colors come from Warm Moon settings and its opacity slider.
bg = "{bg}"
chrome = "{bg}"
surface = "{surface}"
surface_hover = "{surface_hover}"
raised = "{raised}"
border = "{border}"

text = "{text}"
text_dim = "{muted}"
text_faint = "{faint}"

accent = "{accent}"
accent_2 = "{active}"
on_accent = "{base}"

play = "{accent}"
online = "{info}"
in_game = "{active}"
away = "{highlight}"
danger = "{danger}"
discount = "{secondary}"

radius = 12
weight_preset = "balanced"
font_scale = 1.0
"#,
    bg = hex_alpha(palette.base, shell_alpha),
    surface = hex_alpha(palette.panel, card_alpha),
    surface_hover = hex_alpha(hover, raised_alpha),
    raised = hex_alpha(palette.panel, raised_alpha),
    border = hex_alpha(palette.border, card_alpha),
    text = hex(palette.text),
    muted = hex(palette.muted),
    faint = hex(faint),
    accent = hex(palette.accent),
    active = hex(palette.active),
    base = hex(palette.base),
    info = hex(palette.info),
    highlight = hex(palette.highlight),
    danger = hex(palette.danger),
    secondary = hex(palette.secondary),
  )
}

fn write_atomic(path: &std::path::Path, text: &str) -> Result<(), String> {
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent)
      .map_err(|error| format!("Couldn't create {}: {error}", parent.display()))?;
  }
  let temp = path.with_extension("toml.tmp");
  fs::write(&temp, text)
    .map_err(|error| format!("Couldn't write {}: {error}", temp.display()))?;
  fs::rename(&temp, path)
    .map_err(|error| format!("Couldn't update {}: {error}", path.display()))?;
  Ok(())
}

/// Writes the current Warm Moon palette into Aurora's `warm-moon` theme and
/// makes sure Aurora has that theme active with live hot reload enabled.
pub fn sync_theme(palette: &Palette, opacity: f32) {
  if let Some(path) = theme_path() {
    let text = theme_toml(palette, opacity);
    let current = fs::read_to_string(&path).unwrap_or_default();
    if text != current
      && let Err(error) = write_atomic(&path, &text)
    {
      eprintln!("warm-moon: couldn't sync Aurora theme: {error}");
    }
  }
  ensure_config();
}

fn ensure_config() {
  let Some(path) = app_ron_path() else {
    return;
  };
  let Ok(text) = fs::read_to_string(&path) else {
    return;
  };
  let mut out = text.clone();
  if parse_active_theme(&out).as_deref() != Some(THEME_ID)
    && let Ok(updated) = replace_active_theme(&out, THEME_ID)
  {
    out = updated;
  }
  out = out.replace("hot_reload_themes:false", "hot_reload_themes:true");
  if out != text
    && let Err(error) = write_atomic(&path, &out)
  {
    eprintln!("warm-moon: couldn't update Aurora theme config: {error}");
  }
}

fn parse_active_theme(text: &str) -> Option<String> {
  const KEY: &str = "active_theme_id:";
  let start = text.find(KEY)? + KEY.len();
  let rest = &text[start..];
  if rest.starts_with("None") {
    return None;
  }
  let after = rest.strip_prefix("Some(")?;
  let end = after.find(')')?;
  let inner = after[..end].trim();
  let value = inner
    .strip_prefix("\\\"")
    .or_else(|| inner.strip_prefix('"'))?;
  let value = value
    .strip_suffix("\\\"")
    .or_else(|| value.strip_suffix('"'))?;
  valid_id(value).then(|| value.to_owned())
}

fn valid_id(id: &str) -> bool {
  !id.is_empty()
    && id.len() <= 64
    && id
      .chars()
      .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

fn replace_active_theme(text: &str, id: &str) -> Result<String, String> {
  if !valid_id(id) {
    return Err(format!("Invalid Aurora theme id: {id:?}"));
  }
  const KEY: &str = "active_theme_id:";
  let start = text
    .find(KEY)
    .ok_or_else(|| String::from("Aurora config has no active_theme_id field"))?
    + KEY.len();
  let rest = &text[start..];
  let value_len = if rest.starts_with("None") {
    4
  } else if rest.starts_with("Some(") {
    rest.find(')')
      .map(|end| end + 1)
      .ok_or_else(|| String::from("Malformed active_theme_id in Aurora config"))?
  } else {
    return Err(String::from("Malformed active_theme_id in Aurora config"));
  };
  let replacement = format!("Some(\\\"{id}\\\")");
  let mut out = String::with_capacity(text.len() + replacement.len());
  out.push_str(&text[..start]);
  out.push_str(&replacement);
  out.push_str(&text[start + value_len..]);
  Ok(out)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn reads_escaped_and_plain_theme_values() {
    assert_eq!(
      parse_active_theme("x,active_theme_id:Some(\\\"warm-moon\\\"),y"),
      Some(String::from("warm-moon"))
    );
    assert_eq!(
      parse_active_theme("active_theme_id:Some(\"metro\")"),
      Some(String::from("metro"))
    );
    assert_eq!(parse_active_theme("active_theme_id:None,other"), None);
  }

  #[test]
  fn replaces_none_and_existing_theme_values() {
    let replaced = replace_active_theme("prefix,active_theme_id:None,suffix", "warm-moon").unwrap();
    assert_eq!(
      replaced,
      "prefix,active_theme_id:Some(\\\"warm-moon\\\"),suffix"
    );
    let replaced = replace_active_theme("a,active_theme_id:Some(\\\"metro\\\"),b", "warm-moon").unwrap();
    assert_eq!(
      replaced,
      "a,active_theme_id:Some(\\\"warm-moon\\\"),b"
    );
  }

  #[test]
  fn theme_uses_live_palette_and_opacity() {
    let mut palette = Palette::default();
    palette.base = Color::hex("#112233");
    palette.panel = Color::hex("#223344");
    palette.accent = Color::hex("#abcdef");
    palette.active = Color::hex("#123456");
    let theme = theme_toml(&palette, 60.0);
    assert!(theme.contains("bg = \"#11223399\""));
    assert!(theme.contains("chrome = \"#11223399\""));
    assert!(theme.contains("surface = \"#223344cc\""));
    assert!(theme.contains("accent = \"#abcdef\""));
    assert!(theme.contains("accent_2 = \"#123456\""));
    assert!(theme.contains("on_accent = \"#112233\""));
  }
}
