//! Installed freedesktop icon themes and the desktop side of the icon
//! setting: GTK settings files and the GNOME interface schema, so apps
//! outside Warm Moon use the same icon theme.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DEFAULT: &str = "Adwaita";

/// One installed icon theme. `id` is the directory name GTK and Warm Moon
/// look the theme up by; `name` is its human-readable `Name` in index.theme.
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

/// Every icon theme installed in the user's or system's XDG data
/// directories, sorted by display name. `hicolor`, `default` and symlinked
/// directories are skipped; they are fallbacks rather than themes to choose.
pub fn installed() -> Vec<Theme> {
  let mut roots: Vec<PathBuf> = Vec::new();
  let home = std::env::var_os("HOME").map(PathBuf::from);
  if let Some(home) = &home {
    roots.push(home.join(".icons"));
  }
  let data_home = std::env::var_os("XDG_DATA_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .or_else(|| home.as_ref().map(|home| home.join(".local/share")));
  if let Some(data_home) = data_home {
    roots.push(data_home.join("icons"));
  }
  let data_dirs = std::env::var_os("XDG_DATA_DIRS")
    .filter(|value| !value.is_empty())
    .unwrap_or_else(|| OsString::from("/usr/local/share:/usr/share"));
  for dir in std::env::split_paths(&data_dirs) {
    if dir.is_absolute() {
      roots.push(dir.join("icons"));
    }
  }

  let mut seen = HashSet::new();
  let mut themes = Vec::new();
  for root in roots {
    let Ok(entries) = fs::read_dir(&root) else {
      continue;
    };
    for entry in entries.flatten() {
      let Ok(kind) = entry.file_type() else {
        continue;
      };
      if !kind.is_dir() || kind.is_symlink() {
        continue;
      }
      let path = entry.path();
      let index = path.join("index.theme");
      if !index.is_file() {
        continue;
      }
      let id = entry.file_name().to_string_lossy().trim().to_string();
      if id.is_empty() || id == "default" || id == "hicolor" || !seen.insert(id.clone()) {
        continue;
      }
      let name = theme_name(&index).unwrap_or_else(|| id.clone());
      themes.push(Theme { id, name });
    }
  }
  themes.sort_by_key(|theme| theme.label().to_lowercase());
  themes
}

fn theme_name(path: &Path) -> Option<String> {
  let text = fs::read_to_string(path).ok()?;
  let mut in_icon_theme = false;
  for line in text.lines() {
    let line = line.trim();
    if line.starts_with('[') {
      in_icon_theme = line == "[Icon Theme]";
    } else if in_icon_theme && !line.starts_with('#') && !line.starts_with(';') {
      if let Some((key, value)) = line.split_once('=')
        && key.trim() == "Name"
      {
        let value = value.trim();
        if !value.is_empty() {
          return Some(value.to_owned());
        }
      }
    }
  }
  None
}

/// Applies `theme` to GTK 3 and GTK 4 settings files and to the GNOME
/// interface schema, which portals and desktop apps read. Existing keys in
/// the settings files are preserved.
pub fn apply_to_desktop(theme: &str) {
  let theme = theme.trim();
  if theme.is_empty() || theme.contains('/') || theme.contains('\n') || theme.contains('\r') {
    return;
  }
  let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
    return;
  };
  let config_home = std::env::var_os("XDG_CONFIG_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .unwrap_or_else(|| home.join(".config"));
  for gtk in ["gtk-3.0", "gtk-4.0"] {
    let path = config_home.join(gtk).join("settings.ini");
    if let Err(error) = set_ini_key(&path, "gtk-icon-theme-name", theme) {
      eprintln!("warm-moon: couldn't write {}: {error}", path.display());
    }
  }
  match Command::new("gsettings")
    .args(["set", "org.gnome.desktop.interface", "icon-theme", theme])
    .status()
  {
    Ok(status) if status.success() => {}
    Ok(status) => eprintln!("warm-moon: gsettings exited with {status} for icon theme {theme}"),
    Err(error) => eprintln!("warm-moon: couldn't run gsettings for icon theme {theme}: {error}"),
  }
}

pub(crate) fn set_ini_key(path: &Path, key: &str, value: &str) -> std::io::Result<()> {
  let original = match fs::read_to_string(path) {
    Ok(text) => text,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
    Err(error) => return Err(error),
  };
  let mut lines: Vec<String> = original.lines().map(str::to_owned).collect();
  let entry = format!("{key}={value}");
  let mut section_start = None;
  let mut in_settings = false;
  let mut matches = Vec::new();
  for (index, line) in lines.iter().enumerate() {
    let trimmed = line.trim();
    if trimmed.starts_with('[') && trimmed.ends_with(']') {
      in_settings = trimmed == "[Settings]";
      if in_settings && section_start.is_none() {
        section_start = Some(index);
      }
    } else if in_settings && !trimmed.starts_with('#') && !trimmed.starts_with(';') {
      if let Some((name, _)) = trimmed.split_once('=') {
        if name.trim() == key {
          matches.push(index);
        }
      }
    }
  }
  if let Some(&first) = matches.first() {
    lines[first] = entry;
    for &duplicate in matches.iter().skip(1).rev() {
      lines.remove(duplicate);
    }
  } else if let Some(start) = section_start {
    lines.insert(start + 1, entry);
  } else {
    if !lines.is_empty() && !lines.last().is_some_and(|line| line.trim().is_empty()) {
      lines.push(String::new());
    }
    lines.push("[Settings]".to_owned());
    lines.push(entry);
  }
  let mut output = lines.join("\n");
  output.push('\n');
  if output == original {
    return Ok(());
  }
  if let Some(parent) = path.parent() {
    fs::create_dir_all(parent)?;
  }
  let temp = path.with_extension("ini.tmp");
  fs::write(&temp, output)?;
  fs::rename(&temp, path)?;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn updates_gtk_settings_and_preserves_other_keys() {
    let dir = std::env::temp_dir().join(format!("warm-moon-icons-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let path = dir.join("settings.ini");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
      &path,
      "[Settings]\ngtk-theme-name=Adwaita\ngtk-icon-theme-name=Adwaita\ngtk-font-name=Sans 11\n",
    )
    .unwrap();
    set_ini_key(&path, "gtk-icon-theme-name", "MacTahoe").unwrap();
    assert_eq!(
      fs::read_to_string(&path).unwrap(),
      "[Settings]\ngtk-theme-name=Adwaita\ngtk-icon-theme-name=MacTahoe\ngtk-font-name=Sans 11\n"
    );
    let _ = fs::remove_dir_all(&dir);
  }

  #[test]
  fn adds_settings_group_when_missing() {
    let dir = std::env::temp_dir().join(format!("warm-moon-icons-new-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let path = dir.join("settings.ini");
    set_ini_key(&path, "gtk-icon-theme-name", "MacTahoe").unwrap();
    assert_eq!(
      fs::read_to_string(&path).unwrap(),
      "[Settings]\ngtk-icon-theme-name=MacTahoe\n"
    );
    let _ = fs::remove_dir_all(&dir);
  }
}
