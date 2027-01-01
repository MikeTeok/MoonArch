//! Installed Aurora Steam client themes and the active theme saved in
//! Aurora's `app.ron` preferences.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
  pub id: String,
  pub name: String,
}

impl Theme {
  pub fn label(&self) -> String {
    if self.name.eq_ignore_ascii_case(&self.id) {
      self.id.clone()
    } else {
      format!("{} ({})", self.name, self.id)
    }
  }
}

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

pub fn themes_dir() -> Option<PathBuf> {
  config_home().map(|dir| dir.join("steaminrust/themes"))
}

fn app_ron_path() -> Option<PathBuf> {
  data_home().map(|dir| dir.join("steaminrust/app.ron"))
}

/// Every installed Aurora theme folder containing a `theme.toml`, sorted by
/// display name.
pub fn installed() -> Vec<Theme> {
  let Some(dir) = themes_dir() else {
    return Vec::new();
  };
  let Ok(entries) = fs::read_dir(&dir) else {
    return Vec::new();
  };
  let mut seen = HashSet::new();
  let mut themes = Vec::new();
  for entry in entries.flatten() {
    let Ok(kind) = entry.file_type() else {
      continue;
    };
    if !kind.is_dir() || kind.is_symlink() {
      continue;
    }
    let path = entry.path();
    if !path.join("theme.toml").is_file() {
      continue;
    }
    let folder = entry.file_name().to_string_lossy().trim().to_string();
    if folder.is_empty() || folder.starts_with('.') {
      continue;
    }
    let meta = read_meta(&path.join("theme.toml"));
    let id = meta
      .0
      .filter(|id| valid_id(id))
      .unwrap_or_else(|| folder.clone());
    if !seen.insert(id.clone()) {
      continue;
    }
    let name = meta.1.unwrap_or_else(|| id.clone());
    themes.push(Theme { id, name });
  }
  themes.sort_by_key(|theme| theme.label().to_lowercase());
  themes
}

fn read_meta(path: &Path) -> (Option<String>, Option<String>) {
  let Ok(text) = fs::read_to_string(path) else {
    return (None, None);
  };
  let mut id = None;
  let mut name = None;
  let mut in_meta = false;
  for line in text.lines() {
    let line = line.trim();
    if line.starts_with('[') {
      in_meta = line == "[meta]";
      continue;
    }
    if !in_meta || line.starts_with('#') || line.starts_with(';') {
      continue;
    }
    let Some((key, value)) = line.split_once('=') else {
      continue;
    };
    let Some(value) = parse_toml_string(value) else {
      continue;
    };
    match key.trim() {
      "id" => id = Some(value),
      "name" => name = Some(value),
      _ => {}
    }
  }
  (id, name)
}

fn parse_toml_string(raw: &str) -> Option<String> {
  let raw = raw.trim();
  let quote = raw.chars().next()?;
  if quote != '"' && quote != '\'' {
    return None;
  }
  let end = raw.rfind(quote)?;
  if end == 0 {
    return None;
  }
  let inner = &raw[1..end];
  if quote == '\'' {
    return Some(inner.to_owned());
  }
  let mut out = String::new();
  let mut chars = inner.chars();
  while let Some(ch) = chars.next() {
    if ch == '\\' {
      match chars.next() {
        Some('"') => out.push('"'),
        Some('\\') => out.push('\\'),
        Some('n') => out.push('\n'),
        Some('t') => out.push('\t'),
        Some(other) => {
          out.push('\\');
          out.push(other);
        }
        None => out.push('\\'),
      }
    } else {
      out.push(ch);
    }
  }
  Some(out)
}

/// The theme id saved in Aurora's `app.ron`, or `None` when it uses its
/// untransformed default palette.
pub fn active_theme() -> Option<String> {
  let path = app_ron_path()?;
  let text = fs::read_to_string(path).ok()?;
  parse_active_theme(&text)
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

pub fn set_theme(id: &str) -> Result<(), String> {
  if !valid_id(id) {
    return Err(format!("Invalid Aurora theme id: {id:?}"));
  }
  let path = app_ron_path().ok_or_else(|| String::from("No home directory for Aurora config"))?;
  let text = fs::read_to_string(&path)
    .map_err(|error| format!("Couldn't read {}: {error}", path.display()))?;
  let updated = replace_active_theme(&text, id)?;
  if updated == text {
    return Ok(());
  }
  let temp = path.with_file_name("app.ron.tmp");
  fs::write(&temp, updated).map_err(|error| format!("Couldn't write {}: {error}", temp.display()))?;
  fs::rename(&temp, &path).map_err(|error| format!("Couldn't update {}: {error}", path.display()))?;
  Ok(())
}

fn replace_active_theme(text: &str, id: &str) -> Result<String, String> {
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
    assert_eq!(parse_active_theme("nothing"), None);
  }

  #[test]
  fn replaces_none_and_existing_theme_values() {
    let none = "prefix,active_theme_id:None,suffix";
    let replaced = replace_active_theme(none, "warm-moon").unwrap();
    assert_eq!(
      replaced,
      "prefix,active_theme_id:Some(\\\"warm-moon\\\"),suffix"
    );
    assert_eq!(parse_active_theme(&replaced), Some(String::from("warm-moon")));

    let existing = "a,active_theme_id:Some(\\\"metro\\\"),b";
    let replaced = replace_active_theme(existing, "warm-moon").unwrap();
    assert_eq!(
      replaced,
      "a,active_theme_id:Some(\\\"warm-moon\\\"),b"
    );
    assert_eq!(parse_active_theme(&replaced), Some(String::from("warm-moon")));

    assert!(replace_active_theme("active_theme_id:Weird", "metro").is_err());
    assert!(replace_active_theme("missing", "metro").is_err());
  }

  #[test]
  fn parses_meta_and_toml_strings() {
    assert_eq!(parse_toml_string(" \"Warm Moon\" # comment"), Some(String::from("Warm Moon")));
    assert_eq!(parse_toml_string("'Metro'"), Some(String::from("Metro")));
    assert_eq!(parse_toml_string(" \"Ros\\u{e9}\""), Some(String::from("Ros\\u{e9}")));
  }
}
