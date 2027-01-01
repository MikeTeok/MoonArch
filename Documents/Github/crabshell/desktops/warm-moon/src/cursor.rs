//! Installed cursor themes and applying the cursor theme and size to GTK,
//! gsettings, Hyprland and newly launched processes.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub const DEFAULT_THEME: &str = "BreezeX-RosePineDawn-Linux";
pub const DEFAULT_SIZE: f32 = 30.0;
pub const MIN_SIZE: f32 = 16.0;
pub const MAX_SIZE: f32 = 64.0;

/// Every cursor theme installed in the user's or system's XDG data
/// directories, sorted by directory name. Hidden helper directories and
/// themes without a `cursors/` folder are skipped.
pub fn installed() -> Vec<String> {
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
      let id = entry.file_name().to_string_lossy().trim().to_string();
      if id.is_empty() || id.starts_with('.') || !seen.insert(id.clone()) {
        continue;
      }
      if !entry.path().join("cursors").is_dir() {
        continue;
      }
      themes.push(id);
    }
  }
  themes.sort_by_key(|theme| theme.to_lowercase());
  themes
}

fn run(command: &mut Command, what: &str) {
  match command.status() {
    Ok(status) if status.success() => {}
    Ok(status) => eprintln!("warm-moon: {what} exited with {status}"),
    Err(error) => eprintln!("warm-moon: couldn't run {what}: {error}"),
  }
}

/// Applies `theme` and `size` to GTK 3/4 settings, GNOME/gsettings, Hyprland
/// and its child-process environment. Existing settings-file keys are
/// preserved.
pub fn apply_to_desktop(theme: &str, size: f32) {
  let theme = theme.trim();
  if theme.is_empty()
    || theme.contains('/')
    || theme.contains('\n')
    || theme.contains('\r')
    || theme.contains('"')
    || theme.contains('\\')
  {
    return;
  }
  let size = size.round().clamp(MIN_SIZE, MAX_SIZE) as u32;
  let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
    return;
  };
  let config_home = std::env::var_os("XDG_CONFIG_HOME")
    .filter(|value| !value.is_empty())
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .unwrap_or_else(|| home.join(".config"));
  let size_text = size.to_string();
  for gtk in ["gtk-3.0", "gtk-4.0"] {
    let path = config_home.join(gtk).join("settings.ini");
    if let Err(error) = crate::icons::set_ini_key(&path, "gtk-cursor-theme-name", theme) {
      eprintln!("warm-moon: couldn't write {}: {error}", path.display());
    }
    if let Err(error) = crate::icons::set_ini_key(&path, "gtk-cursor-theme-size", &size_text) {
      eprintln!("warm-moon: couldn't write {}: {error}", path.display());
    }
  }
  run(
    Command::new("gsettings").args([
      "set",
      "org.gnome.desktop.interface",
      "cursor-theme",
      theme,
    ]),
    "gsettings cursor-theme",
  );
  run(
    Command::new("gsettings").args([
      "set",
      "org.gnome.desktop.interface",
      "cursor-size",
      &size_text,
    ]),
    "gsettings cursor-size",
  );
  run(
    Command::new("hyprctl").args(["setcursor", theme, &size_text]),
    "hyprctl setcursor",
  );
  let script = format!(
    "hl.env(\"XCURSOR_THEME\", \"{theme}\")\nhl.env(\"XCURSOR_SIZE\", \"{size}\")\nhl.env(\"HYPRCURSOR_SIZE\", \"{size}\")"
  );
  run(Command::new("hyprctl").args(["eval", &script]), "hyprctl cursor env");
}
