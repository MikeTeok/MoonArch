//! Keeps the companion apps' themes in sync with Warm Moon's live palette and
//! background opacity: Rio, Gram, OpenCode and Zen Browser. Aurora lives in
//! `aurora.rs`; Cajonera reads Warm Moon's saved state directly.

use crate::config::{self, Palette};
use crabshell::prelude::Color;
use crabshell::serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

const GRAM_THEME_TEMPLATE: &str = include_str!("assets/gram-theme-template.json");

fn config_home() -> Option<PathBuf> {
  std::env::var_os("XDG_CONFIG_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
}

fn alpha_for(opacity: f32) -> f32 {
  opacity.clamp(0.0, 100.0) / 100.0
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

fn rgba(color: Color, alpha: f32) -> String {
  format!(
    "rgba({}, {}, {}, {:.2})",
    color.r,
    color.g,
    color.b,
    alpha.clamp(0.0, 1.0)
  )
}

/// Rosé Pine Moon reads best in Rio with this slightly darker, warmer
/// background; other themes use the palette's own background colour.
fn effective_background(palette: &Palette) -> Color {
  if palette.base == config::ThemePreset::RosePineMoon.palette().base {
    Color::hex("#201727")
  } else {
    palette.base
  }
}

fn write_if_changed(path: &Path, text: &str) {
  let current = fs::read_to_string(path).unwrap_or_default();
  if current == text {
    return;
  }
  if let Some(parent) = path.parent()
    && let Err(error) = fs::create_dir_all(parent)
  {
    eprintln!("warm-moon: couldn't create {}: {error}", parent.display());
    return;
  }
  if let Err(error) = fs::write(path, text) {
    eprintln!("warm-moon: couldn't write {}: {error}", path.display());
  }
}

fn set_json_string(root: &mut Map<String, Value>, path: &[&str], value: &str) -> bool {
  let Some((key, parents)) = path.split_last() else {
    return false;
  };
  let mut object = root;
  for parent in parents {
    let Some(next) = object.get_mut(*parent).and_then(|v| v.as_object_mut()) else {
      return false;
    };
    object = next;
  }
  if object.get(*key).and_then(|v| v.as_str()) == Some(value) {
    return false;
  }
  object.insert(
    (*key).to_owned(),
    Value::String(value.to_owned()),
  );
  true
}

// ---------------------------------------------------------------------------
// Rio
// ---------------------------------------------------------------------------

pub fn rio_theme_toml(palette: &Palette) -> String {
  let background = hex(effective_background(palette));
  let text = hex(palette.text);
  let muted = hex(palette.muted);
  let accent = hex(palette.accent);
  let secondary = hex(palette.secondary);
  let highlight = hex(palette.highlight);
  let danger = hex(palette.danger);
  let info = hex(palette.info);
  let active = hex(palette.active);
  let black = hex(palette.panel.mix(palette.border, 0.40));
  let faint = hex(palette.muted.mix(palette.base, 0.32));
  format!(
    r#"[colors]
background = '{background}'
foreground = '{text}'
selection-background = '{accent}'
selection-foreground = '{background}'

cursor = '{text}'

tabs = '{muted}'
tabs-active = '{text}'

black = '{black}'
red = '{danger}'
green = '{secondary}'
yellow = '{highlight}'
blue = '{info}'
magenta = '{accent}'
cyan = '{active}'
white = '{text}'

dim-black = '{faint}'
dim-red = '{danger}'
dim-green = '{secondary}'
dim-yellow = '{highlight}'
dim-blue = '{info}'
dim-magenta = '{accent}'
dim-cyan = '{active}'
dim-white = '{text}'

light-black = '{faint}'
light-red = '{danger}'
light-green = '{secondary}'
light-yellow = '{highlight}'
light-blue = '{info}'
light-magenta = '{accent}'
light-cyan = '{active}'
light-white = '{text}'
"#
  )
}

fn toml_root_string(text: &str, key: &str) -> Option<String> {
  for line in text.lines() {
    let trimmed = line.trim();
    if trimmed.starts_with('[') {
      break;
    }
    if trimmed.is_empty() || trimmed.starts_with('#') {
      continue;
    }
    let (name, value) = trimmed.split_once('=')?;
    if name.trim() != key {
      continue;
    }
    let value = value.split('#').next()?.trim();
    let value = value
      .strip_prefix('"')
      .and_then(|v| v.strip_suffix('"'))
      .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))?;
    return Some(value.to_owned());
  }
  None
}

fn toml_table_value(text: &str, section: &str, key: &str, value: &str) -> String {
  let header = format!("[{section}]");
  let mut out = String::with_capacity(text.len() + 32);
  let mut in_section = false;
  let mut replaced = false;
  for line in text.split_inclusive('\n') {
    let (content, newline) = match line.strip_suffix('\n') {
      Some(content) => (content, "\n"),
      None => (line, ""),
    };
    let trimmed = content.trim();
    if trimmed.starts_with('[') {
      in_section = trimmed == header;
      out.push_str(line);
      continue;
    }
    if in_section && !replaced {
      let comment_at = content.find('#').unwrap_or(content.len());
      let code = &content[..comment_at];
      if let Some(eq) = code.find('=')
        && code[..eq].trim() == key
      {
        let lhs = code[..eq].trim_end();
        let trailing = code.len().saturating_sub(code.trim_end().len());
        out.push_str(lhs);
        out.push_str(" = ");
        out.push_str(value);
        if comment_at < content.len() {
          out.push_str(&" ".repeat(trailing.max(1)));
          out.push_str(&content[comment_at..]);
        }
        out.push_str(newline);
        replaced = true;
        continue;
      }
    }
    out.push_str(line);
  }
  if !replaced {
    if let Some(start) = out.find(&header) {
      let insert_at = out[start..]
        .find('\n')
        .map(|pos| start + pos + 1)
        .unwrap_or(out.len());
      out.insert_str(insert_at, &format!("{key} = {value}\n"));
    } else {
      let prefix = if out.ends_with('\n') || out.is_empty() { "" } else { "\n" };
      out.push_str(&format!("{prefix}{header}\n{key} = {value}\n"));
    }
  }
  out
}

fn rio_config_with_sync(text: &str, alpha: f32) -> String {
  let value = format!("{alpha:.2}");
  let mut out = toml_table_value(text, "window", "opacity", &value);
  // Rio 0.6's default native Vulkan backend renders translucent light themes
  // as opaque white/washed out; the WebGPU backend keeps the alpha intact.
  out = toml_table_value(&out, "renderer", "backend", "\"Webgpu\"");
  out
}

pub fn sync_rio(palette: &Palette, opacity: f32) {
  let Some(config_home) = config_home() else {
    return;
  };
  let rio_dir = config_home.join("rio");
  let config_path = rio_dir.join("config.toml");
  let Ok(text) = fs::read_to_string(&config_path) else {
    return;
  };
  let theme_name = toml_root_string(&text, "theme").unwrap_or_else(|| "warm-moon.toml".into());
  let theme_file = if Path::new(&theme_name).is_absolute() {
    PathBuf::from(theme_name)
  } else if Path::new(&theme_name).components().count() > 1 {
    config_home.join(theme_name)
  } else {
    let name = if theme_name.ends_with(".toml") {
      theme_name
    } else {
      format!("{theme_name}.toml")
    };
    rio_dir.join("themes").join(name)
  };
  write_if_changed(&theme_file, &rio_theme_toml(palette));
  let updated = rio_config_with_sync(&text, alpha_for(opacity));
  if updated != text {
    write_if_changed(&config_path, &updated);
  }
}

// ---------------------------------------------------------------------------
// OpenCode
// ---------------------------------------------------------------------------

fn opencode_theme_map(palette: &Palette, opacity: f32) -> Vec<Vec<String>> {
  let black = Color::hex("#000000");
  let text = hex(palette.text);
  let muted = hex(palette.muted);
  let accent = hex(palette.accent);
  let secondary = hex(palette.secondary);
  let highlight = hex(palette.highlight);
  let danger = hex(palette.danger);
  let info = hex(palette.info);
  let active = hex(palette.active);
  let border = hex(palette.border);
  let selection_fg = hex(effective_background(palette));
  let text_muted = hex(palette.muted.mix(palette.text, 0.20));
  let faint = muted.clone();
  let disabled = hex(palette.muted.mix(palette.base, 0.30));
  let comment = hex(palette.muted.mix(palette.base, 0.32));
  let line_number = hex(palette.border.mix(palette.base, 0.15));
  let low = hex(palette.base.mix(palette.panel, 0.50));
  let raised_high = hex(palette.panel);
  let raised_max = hex(palette.panel.mix(palette.border, 0.42));
  let focus_surface = hex(palette.panel.mix(palette.border, 0.18));
  let dialog_bg = hex(palette.base.mix(black, 0.12));
  let diff_bg = hex(palette.base.mix(palette.panel, 0.35));
  let blue = hex(palette.secondary.mix(palette.base, 0.20));
  let _ = opacity;
  let map: Vec<(Vec<&str>, String)> = vec![
    (vec!["base", "background", "base"], "transparent".into()),
    (vec!["base", "background", "selection"], accent.clone()),
    (vec!["base", "background", "raised", "base"], low.clone()),
    (vec!["base", "background", "raised", "high"], raised_high.clone()),
    (vec!["base", "background", "raised", "max"], raised_max.clone()),
    (vec!["base", "background", "action", "primary", "base"], "transparent".into()),
    (vec!["base", "background", "action", "primary", "$hovered"], raised_max.clone()),
    (vec!["base", "background", "action", "primary", "$focused"], focus_surface),
    (vec!["base", "background", "action", "primary", "$selected"], "transparent".into()),
    (vec!["base", "background", "action", "secondary", "base"], "transparent".into()),
    (vec!["base", "background", "action", "secondary", "$hovered"], low.clone()),
    (vec!["base", "background", "action", "destructive", "base"], danger.clone()),
    (vec!["base", "background", "formfield", "base"], low.clone()),
    (vec!["base", "text", "base"], text.clone()),
    (vec!["base", "text", "muted"], text_muted.clone()),
    (vec!["base", "text", "faint"], faint.clone()),
    (vec!["base", "text", "selection"], selection_fg.clone()),
    (vec!["base", "text", "action", "primary", "base"], text.clone()),
    (vec!["base", "text", "action", "primary", "$disabled"], disabled.clone()),
    (vec!["base", "text", "action", "primary", "$focused"], text.clone()),
    (vec!["base", "text", "action", "primary", "$selected"], accent.clone()),
    (vec!["base", "text", "action", "secondary", "base"], text_muted.clone()),
    (vec!["base", "text", "action", "secondary", "$hovered"], text.clone()),
    (vec!["base", "text", "action", "secondary", "$focused"], accent.clone()),
    (vec!["base", "text", "action", "destructive", "base"], selection_fg.clone()),
    (vec!["base", "text", "action", "destructive", "$disabled"], disabled.clone()),
    (vec!["base", "text", "formfield", "base"], text.clone()),
    (vec!["base", "text", "formfield", "$hovered"], accent.clone()),
    (vec!["base", "text", "formfield", "$focused"], accent.clone()),
    (vec!["base", "text", "formfield", "$pressed"], accent.clone()),
    (vec!["base", "text", "formfield", "$selected"], accent.clone()),
    (vec!["base", "text", "formfield", "$disabled"], disabled.clone()),
    (vec!["base", "text", "feedback", "error", "base"], danger.clone()),
    (vec!["base", "text", "feedback", "warning", "base"], highlight.clone()),
    (vec!["base", "text", "feedback", "success", "base"], secondary.clone()),
    (vec!["base", "text", "feedback", "info", "base"], info.clone()),
    (vec!["base", "border", "base"], border.clone()),
    (vec!["base", "scrollbar", "base"], info.clone()),
    (vec!["base", "diff", "text", "added"], secondary.clone()),
    (vec!["base", "diff", "text", "removed"], danger.clone()),
    (vec!["base", "diff", "text", "context"], comment.clone()),
    (vec!["base", "diff", "text", "hunkHeader"], comment.clone()),
    (vec!["base", "diff", "background", "added"], diff_bg.clone()),
    (vec!["base", "diff", "background", "removed"], diff_bg.clone()),
    (vec!["base", "diff", "background", "context"], diff_bg.clone()),
    (vec!["base", "diff", "highlight", "added"], secondary.clone()),
    (vec!["base", "diff", "highlight", "removed"], danger.clone()),
    (vec!["base", "diff", "lineNumber", "text"], line_number.clone()),
    (vec!["base", "diff", "lineNumber", "background", "added"], diff_bg.clone()),
    (vec!["base", "diff", "lineNumber", "background", "removed"], diff_bg.clone()),
    (vec!["base", "syntax", "comment"], comment.clone()),
    (vec!["base", "syntax", "keyword"], secondary.clone()),
    (vec!["base", "syntax", "function"], info.clone()),
    (vec!["base", "syntax", "variable"], text.clone()),
    (vec!["base", "syntax", "string"], highlight.clone()),
    (vec!["base", "syntax", "number"], accent.clone()),
    (vec!["base", "syntax", "type"], info.clone()),
    (vec!["base", "syntax", "operator"], muted.clone()),
    (vec!["base", "syntax", "punctuation"], muted.clone()),
    (vec!["base", "markdown", "text"], text.clone()),
    (vec!["base", "markdown", "heading"], accent.clone()),
    (vec!["base", "markdown", "link"], info.clone()),
    (vec!["base", "markdown", "linkText"], active.clone()),
    (vec!["base", "markdown", "code"], secondary.clone()),
    (vec!["base", "markdown", "blockQuote"], comment.clone()),
    (vec!["base", "markdown", "emphasis"], highlight.clone()),
    (vec!["base", "markdown", "strong"], danger.clone()),
    (vec!["base", "markdown", "horizontalRule"], border.clone()),
    (vec!["base", "markdown", "listItem"], info.clone()),
    (vec!["base", "markdown", "listEnumeration"], active.clone()),
    (vec!["base", "markdown", "image"], info.clone()),
    (vec!["base", "markdown", "imageText"], active.clone()),
    (vec!["base", "markdown", "codeBlock"], text),
    (vec!["base", "@dialog", "background", "base"], dialog_bg),
    (vec!["base", "@dialog", "background", "action", "primary", "$hovered"], raised_max.clone()),
    (vec!["base", "@dialog", "background", "action", "secondary", "$hovered"], raised_max),
    (vec!["dark", "hue", "gray", "400"], faint.clone()),
    (vec!["dark", "hue", "red", "400"], danger),
    (vec!["dark", "hue", "orange", "400"], active),
    (vec!["dark", "hue", "yellow", "400"], highlight),
    (vec!["dark", "hue", "green", "400"], secondary),
    (vec!["dark", "hue", "cyan", "400"], info),
    (vec!["dark", "hue", "blue", "400"], blue),
    (vec!["dark", "hue", "purple", "400"], accent),
    (vec!["dark", "hue", "accent"], "$hue.orange".into()),
    (vec!["dark", "hue", "interactive"], "$hue.purple".into()),
    (vec!["dark", "hue", "neutral"], "$hue.gray".into()),
  ];
  // The list above keeps string literals in one readable place; convert to
  // owned strings for the generic path setter.
  map
    .into_iter()
    .map(|(path, value)| {
      let mut owned: Vec<String> = path.into_iter().map(str::to_owned).collect();
      owned.push(value);
      owned
    })
    .collect()
}

pub fn sync_opencode(palette: &Palette, opacity: f32) {
  let Some(config_home) = config_home() else {
    return;
  };
  let path = config_home.join("opencode/themes/rosepine-transparent.json");
  let Ok(text) = fs::read_to_string(&path) else {
    return;
  };
  let Ok(mut json) = crabshell::serde_json::from_str::<Value>(&text) else {
    return;
  };
  let Some(root) = json.as_object_mut() else {
    return;
  };
  let mut changed = false;
  if root.contains_key("base") {
    for entry in opencode_theme_map(palette, opacity) {
      let (value, path) = entry.split_last().expect("map entry has a value");
      let path: Vec<&str> = path.iter().map(String::as_str).collect();
      changed |= set_json_string(root, &path, value);
    }
  } else if let Some(defs) = root.get_mut("defs").and_then(|v| v.as_object_mut()) {
    // Keep supporting any old V1 theme copy.
    let accent = hex(palette.accent);
    if defs.get("wmAccent").and_then(|v| v.as_str()) != Some(accent.as_str()) {
      defs.insert("wmAccent".into(), Value::String(accent));
      changed = true;
    }
    if let Some(theme) = root.get_mut("theme").and_then(|v| v.as_object_mut())
      && let Some(secondary) = theme.get_mut("secondary").and_then(|v| v.as_object_mut())
    {
      for mode in ["dark", "light"] {
        if secondary.get(mode).and_then(|v| v.as_str()) != Some("wmAccent") {
          secondary.insert(mode.into(), "wmAccent".into());
          changed = true;
        }
      }
    }
  }
  if changed
    && let Ok(pretty) = crabshell::serde_json::to_string_pretty(&json)
  {
    let out = format!("{pretty}\n");
    if out != text {
      write_if_changed(&path, &out);
    }
  }
}

// ---------------------------------------------------------------------------
// Gram
// ---------------------------------------------------------------------------

fn replace_gram_colors(value: &mut Value, colors: &[(&str, String)]) {
  match value {
    Value::String(text) => {
      let Some(rest) = text.strip_prefix('#') else {
        return;
      };
      if rest.len() != 6 && rest.len() != 8 {
        return;
      }
      let base = &text[..7];
      let alpha = &text[7..];
      if let Some((_, replacement)) = colors
        .iter()
        .find(|(old, _)| old.eq_ignore_ascii_case(base))
      {
        *text = format!("{replacement}{alpha}");
      }
    }
    Value::Array(items) => {
      for item in items {
        replace_gram_colors(item, colors);
      }
    }
    Value::Object(object) => {
      for item in object.values_mut() {
        replace_gram_colors(item, colors);
      }
    }
    _ => {}
  }
}

fn gram_theme_json(palette: &Palette, opacity: f32) -> String {
  let Ok(mut json) =
    crabshell::serde_json::from_str::<Value>(GRAM_THEME_TEMPLATE)
  else {
    return String::new();
  };
  let faint = palette.muted.mix(palette.base, 0.32);
  let panel_low = palette.panel.mix(palette.base, 0.35);
  let overlay = palette.panel.mix(palette.border, 0.42);
  let divider = palette.border.mix(palette.base, 0.35);
  let colors = [
    ("#232136", hex(palette.base)),
    ("#2a273f", hex(palette.panel)),
    ("#2a283e", hex(panel_low)),
    ("#393552", hex(overlay)),
    ("#3e8fb0", hex(palette.secondary)),
    ("#44415a", hex(divider)),
    ("#56526e", hex(palette.border)),
    ("#6e6a86", hex(faint)),
    ("#908caa", hex(palette.muted)),
    ("#9ccfd8", hex(palette.info)),
    ("#c4a7e7", hex(palette.accent)),
    ("#e0def4", hex(palette.text)),
    ("#ea9a97", hex(palette.active)),
    ("#eb6f92", hex(palette.danger)),
    ("#f6c177", hex(palette.highlight)),
  ];
  replace_gram_colors(&mut json, &colors);
  {
    let alpha = alpha_for(opacity);
    let shell_bg = hex_alpha(palette.base, alpha);
    let line_bg = hex_alpha(palette.panel, 0.40);
    let clear = String::from("#00000000");
    let panel = hex(palette.panel);
    if let Some(root) = json.as_object_mut() {
      root.insert("name".into(), Value::String("Warm Moon".into()));
      root.insert("author".into(), Value::String("Warm Moon".into()));
      if let Some(themes) = root.get_mut("themes").and_then(Value::as_array_mut)
        && let Some(theme) = themes.first_mut().and_then(Value::as_object_mut)
      {
        theme.insert("name".into(), Value::String("Warm Moon".into()));
        if let Some(style) = theme.get_mut("style").and_then(Value::as_object_mut) {
          let entries: [(&str, &str); 19] = [
            ("background.appearance", "transparent"),
            ("background", &shell_bg),
            ("editor.background", &clear),
            ("editor.gutter.background", &clear),
            ("editor.active_line.background", &line_bg),
            ("editor.highlighted_line.background", &line_bg),
            ("panel.background", &clear),
            ("surface.background", &clear),
            ("elevated_surface.background", &panel),
            ("element.background", &clear),
            ("status_bar.background", &shell_bg),
            ("title_bar.background", &shell_bg),
            ("title_bar.inactive_background", &shell_bg),
            ("toolbar.background", &clear),
            ("tab_bar.background", &clear),
            ("tab.inactive_background", &clear),
            ("tab.active_background", &clear),
            ("terminal.background", &clear),
            ("scrollbar.track.background", &clear),
          ];
          for (key, value) in entries {
            style.insert(key.into(), Value::String(value.into()));
          }
        }
      }
    }
  }
  crabshell::serde_json::to_string_pretty(&json)
    .map(|mut text| {
      text.push('\n');
      text
    })
    .unwrap_or_default()
}

fn gram_settings_with_theme(text: &str, name: &str) -> String {
  let mut out = String::with_capacity(text.len() + 16);
  let mut in_theme = false;
  let mut depth = 0_i32;
  let mut changed = false;
  for line in text.split_inclusive('\n') {
    let (content, newline) = match line.strip_suffix('\n') {
      Some(content) => (content, "\n"),
      None => (line, ""),
    };
    if !in_theme {
      if let Some(pos) = content.find("\"theme\"")
        && content[pos..].contains('{')
      {
        in_theme = true;
        depth = content.matches('{').count() as i32 - content.matches('}').count() as i32;
      }
      out.push_str(line);
      continue;
    }
    if let Some(colon) = content.find(':') {
      let key = content[..colon].trim_end();
      if key.ends_with("\"dark\"")
        && let Some(open) = content[colon + 1..].find('"').map(|p| colon + 1 + p)
        && let Some(close) = content[open + 1..].find('"').map(|p| open + 1 + p)
      {
        let replacement = format!("\"{name}\"");
        if &content[open..=close] != replacement {
          out.push_str(&content[..open]);
          out.push_str(&replacement);
          out.push_str(&content[close + 1..]);
          out.push_str(newline);
          changed = true;
        } else {
          out.push_str(line);
        }
        depth += content.matches('{').count() as i32 - content.matches('}').count() as i32;
        if depth <= 0 {
          in_theme = false;
        }
        continue;
      }
    }
    depth += content.matches('{').count() as i32 - content.matches('}').count() as i32;
    if depth <= 0 {
      in_theme = false;
    }
    out.push_str(line);
  }
  if changed { out } else { text.to_owned() }
}

pub fn sync_gram(palette: &Palette, opacity: f32) {
  let Some(config_home) = config_home() else {
    return;
  };
  let gram_dir = config_home.join("gram");
  let theme = gram_theme_json(palette, opacity);
  if !theme.is_empty() {
    write_if_changed(&gram_dir.join("themes/warm-moon.json"), &theme);
  }
  let settings_path = gram_dir.join("settings.jsonc");
  let Ok(text) = fs::read_to_string(&settings_path) else {
    return;
  };
  let updated = gram_settings_with_theme(&text, "Warm Moon");
  if updated != text {
    write_if_changed(&settings_path, &updated);
  }
}

// ---------------------------------------------------------------------------
// Zen Browser
// ---------------------------------------------------------------------------

fn zen_profile_dir() -> Option<PathBuf> {
  let root = config_home()?.join("zen");
  if let Ok(installs) = fs::read_to_string(root.join("installs.ini")) {
    for line in installs.lines() {
      if let Some(path) = line.trim().strip_prefix("Default=") {
        let profile = root.join(path.trim());
        if profile.join("chrome/userChrome.css").exists() {
          return Some(profile);
        }
      }
    }
  }
  if let Ok(profiles) = fs::read_to_string(root.join("profiles.ini")) {
    let mut path = None;
    for line in profiles.lines() {
      if let Some(value) = line.trim().strip_prefix("Path=") {
        let profile = root.join(value.trim());
        if profile.join("chrome/userChrome.css").exists() {
          path = Some(profile);
        }
      }
    }
    if path.is_some() {
      return path;
    }
  }
  let entries = fs::read_dir(&root).ok()?;
  for entry in entries.flatten() {
    let profile = entry.path();
    if profile.join("chrome/userChrome.css").exists() {
      return Some(profile);
    }
  }
  None
}

pub fn zen_user_chrome_css(palette: &Palette, opacity: f32) -> String {
  let alpha = alpha_for(opacity);
  let base = rgba(palette.base, alpha);
  let panel = rgba(palette.panel, alpha);
  let border = rgba(palette.border, 0.65);
  let preset = config::ThemePreset::matching(*palette)
    .map(config::ThemePreset::label)
    .unwrap_or("Warm Moon");
  let percent = opacity.clamp(0.0, 100.0).round() as i32;
  format!(
    r#"/* Warm Moon: rounded corners for Zen's web content viewport. */
:root {{
  --zen-webview-border-radius: 12px !important;
}}

/* Warm Moon: match the Zen browser background to the shell theme
   ({preset} base {base_hex} at {percent}% opacity). */
.zen-browser-generic-background {{
  --zen-main-browser-background: {base} !important;
  --zen-main-browser-background-toolbar: {base} !important;
  --zen-main-browser-background-old: {base} !important;
  --zen-main-browser-background-toolbar-old: {base} !important;
}}

/* Warm Moon: theme-colored, translucent Zen sidebar media controls card. */
.zen-media-card {{
  background-color: {panel} !important;
  outline: 1px solid {border} !important;
  box-shadow: 0 4px 18px rgba(0, 0, 0, 0.35) !important;
  backdrop-filter: blur(14px);
}}

/* The original opaque gradient fade would show as a patch on a translucent
   card; clip the overflowing title without painting an opaque strip. */
.zen-media-card .zen-media-info-vbox::before {{
  display: none !important;
}}
"#,
    base_hex = hex(palette.base),
  )
}

pub fn sync_zen(palette: &Palette, opacity: f32) {
  let Some(profile) = zen_profile_dir() else {
    return;
  };
  let path = profile.join("chrome/userChrome.css");
  write_if_changed(&path, &zen_user_chrome_css(palette, opacity));
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

pub fn sync_all(palette: &Palette, opacity: f32) {
  sync_rio(palette, opacity);
  sync_opencode(palette, opacity);
  sync_gram(palette, opacity);
  sync_zen(palette, opacity);
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::config::ThemePreset;

  #[test]
  fn rio_keeps_rose_pine_moon_manual_background() {
    let theme = rio_theme_toml(&ThemePreset::RosePineMoon.palette());
    assert!(theme.contains("background = '#201727'"));
    assert!(theme.contains("selection-background = '#c4a7e7'"));
    assert!(theme.contains("selection-foreground = '#201727'"));
  }

  #[test]
  fn rio_uses_other_theme_background() {
    let theme = rio_theme_toml(&ThemePreset::Dracula.palette());
    assert!(theme.contains("background = '#282a36'"));
    assert!(theme.contains("selection-foreground = '#282a36'"));
  }

  #[test]
  fn rio_opacity_updates_in_place_and_keeps_comment() {
    let config = "[window]\nopacity = 0.7   # translucent\nblur = true\n";
    let updated = rio_config_with_sync(config, 0.6);
    assert!(updated.contains("[window]\nopacity = 0.60   # translucent\nblur = true\n"));
    assert!(updated.contains("[renderer]\nbackend = \"Webgpu\"\n"));
  }

  #[test]
  fn rio_renderer_backend_is_updated_without_duplicating_section() {
    let config = "[window]\nopacity = 0.60\n\n[renderer]\nbackend = \"Vulkan\"\nuse-cpu = false\n";
    let updated = rio_config_with_sync(config, 0.6);
    assert!(updated.contains("[renderer]\nbackend = \"Webgpu\"\nuse-cpu = false\n"));
    assert_eq!(updated.matches("[renderer]").count(), 1);
  }

  #[test]
  fn zen_uses_live_palette_and_opacity() {
    let css = zen_user_chrome_css(&ThemePreset::RosePineMoon.palette(), 60.0);
    assert!(css.contains("rgba(35, 33, 54, 0.60)"));
    assert!(css.contains("rgba(42, 39, 63, 0.60)"));
    assert!(css.contains("rgba(86, 82, 110, 0.65)"));
  }

  #[test]
  fn gram_theme_keeps_transparency_and_uses_palette() {
    let theme = gram_theme_json(&ThemePreset::Dracula.palette(), 60.0);
    let json: Value = crabshell::serde_json::from_str(&theme).unwrap();
    let style = &json["themes"][0]["style"];
    assert_eq!(style["background.appearance"], "transparent");
    assert_eq!(style["background"], "#282a3699");
    assert_eq!(style["editor.background"], "#00000000");
    assert_eq!(style["elevated_surface.background"], "#44475a");
    assert_eq!(style["text"], "#f8f8f2");
  }

  #[test]
  fn gram_settings_switches_dark_theme() {
    let settings = "{\n  \"theme\": {\n    \"mode\": \"dark\",\n    \"dark\": \"Rosé Pine Moon\",\n  },\n}\n";
    let updated = gram_settings_with_theme(settings, "Warm Moon");
    assert!(updated.contains("\"dark\": \"Warm Moon\","));
    assert!(updated.contains("\"mode\": \"dark\","));
  }
}
