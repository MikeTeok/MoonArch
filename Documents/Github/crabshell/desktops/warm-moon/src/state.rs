//! Shared state, IPC and the session actions.

use crabshell::prelude::*;

/// Default wallpaper, overridden by whatever the Wallpaper setting saves.
pub const DEFAULT_WALL: &str = "/home/miketeok/Pictures/pink-clouds.jpg";

/// Launches a desktop application. Crabshell's XDG launcher sends
/// `Terminal=true` entries through `xdg-terminal-exec`, which is not in this
/// session's PATH, so run those commands in Rio directly instead.
pub fn launch_entry(cx: &Cx, entry: &DesktopEntry) {
  if entry.terminal && !entry.command.is_empty() {
    let mut command = vec!["rio".to_owned()];
    if let Some(dir) = &entry.working_dir {
      command.push("--working-dir".to_owned());
      command.push(dir.to_string_lossy().into_owned());
    }
    command.push("-e".to_owned());
    command.extend(entry.command.iter().cloned());
    cx.exec_detached(command);
  } else {
    cx.desktop_entries().launch(&entry.id);
  }
}

/// Panels that open from the bar, dock, launcher or IPC, one at a time.
#[derive(Clone, Copy)]
pub enum Panel {
  Launcher,
  Control,
  Calendar,
  Music,
  Settings,
  Session,
  Clipboard,
}

/// The page the control center opens on, matching Warm Moon's bar glyphs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ControlTab {
  Wifi,
  Sound,
  Bluetooth,
}

impl ControlTab {
  pub fn index(self) -> f32 {
    match self {
      ControlTab::Wifi => 0.0,
      ControlTab::Sound => 1.0,
      ControlTab::Bluetooth => 2.0,
    }
  }
}

/// Each panel's IPC name, in `Panel` order: `crabshell ipc launcher toggle`.
pub const PANELS: [&str; 7] = [
  "launcher",
  "control",
  "calendar",
  "music",
  "settings",
  "session",
  "clipboard",
];

#[derive(Clone, Copy)]
pub struct Shell {
  pub panels: [Signal<bool>; 7],
  /// The chosen wallpaper path, saved across restarts.
  pub wall: Signal<String>,
  /// Launcher search text, shared by every output.
  pub query: Signal<String>,
  /// Whether the session is locked.
  pub locked: Signal<bool>,
  /// Bumped to rebuild the dock ("Restart Dock").
  pub dock_restart: Signal<u32>,
  /// Selected page in the Settings panel.
  pub settings_tab: Signal<usize>,
  /// Selected page in the Control Center.
  pub control_tab: Signal<ControlTab>,
}

impl Shell {
  pub fn panel(&self, which: Panel) -> Signal<bool> {
    self.panels[which as usize]
  }

  pub fn close_all(&self) {
    for open in self.panels {
      open.set(false);
    }
  }

  pub fn only(&self, which: Panel, open: bool) {
    self.close_all();
    self.panel(which).set(open);
  }
}

pub fn shell(cx: &Cx) -> Shell {
  *cx
    .service::<Shell>()
    .expect("the root closure provides Shell")
}

pub fn toggle(cx: &Cx, which: Panel) {
  let sh = shell(cx);
  let open = !sh.panel(which).get_untracked();
  sh.only(which, open);
}

pub fn open(cx: &Cx, which: Panel) {
  shell(cx).only(which, true);
}

/// Opens the Control Center on `tab`, or switches to that tab when it is
/// already open; clicking the glyph for the already-selected tab closes it,
/// matching Warm Moon's toggle.
pub fn toggle_control(cx: &Cx, tab: ControlTab) {
  let sh = shell(cx);
  let control = sh.panel(Panel::Control);
  if control.get_untracked() && sh.control_tab.get_untracked() == tab {
    control.set(false);
  } else {
    sh.close_all();
    sh.control_tab.set(tab);
    control.set(true);
  }
}

/// Opens the Settings panel on `tab` (0 Apps, 1 Appearance, 2 Animation,
/// 3 Bar, 4 Theme, 5 Icons, 6 Cursor, 7 Wallpaper, 8 Notifications).
pub fn open_settings(cx: &Cx, tab: usize) {
  let sh = shell(cx);
  sh.settings_tab.set(tab);
  sh.only(Panel::Settings, true);
}

/// Rebuilds the dock in place, as Restart Dock does.
pub fn restart_dock(cx: &Cx) {
  shell(cx).dock_restart.update(|n| *n = n.wrapping_add(1));
}

pub fn user() -> String {
  std::env::var("USER").unwrap_or_else(|_| "user".into())
}

/// The default picture folder and every image in it, newest first.
pub fn pictures() -> Vec<std::path::PathBuf> {
  let dir = std::env::var_os("XDG_PICTURES_DIR")
    .map(std::path::PathBuf::from)
    .unwrap_or_else(|| {
      let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
      home.join("Pictures")
    });
  let mut files: Vec<_> = std::fs::read_dir(&dir)
    .map(|rd| {
      rd.filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
          p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg"))
        })
        .collect::<Vec<_>>()
    })
    .unwrap_or_default();
  files.sort();
  files
}

/// Registers the IPC commands the compositor keybinds call.
pub fn ipc(cx: &Cx) {
  let sh = shell(cx);
  // Compatible with the maintainer's `shell` IPC names.
  cx.ipc("shell", "launcher", move |args| {
    match args.first().map(String::as_str).unwrap_or("apps") {
      "apps" | "clip" | "" => {
        let open = !sh.panel(Panel::Launcher).get_untracked();
        sh.only(Panel::Launcher, open);
        if !open {
          sh.query.set(String::new());
        }
        Ok(String::new())
      }
      other => Err(format!("no launcher mode {other:?}")),
    }
  });
  cx.ipc("shell", "toggle", move |args| {
    let which = match args.first().map(String::as_str).unwrap_or("") {
      "cc" | "control" => Panel::Control,
      "dash" | "calendar" => Panel::Calendar,
      "picker" | "wallpaper" => {
        sh.settings_tab.set(7);
        Panel::Settings
      }
      "settings" => Panel::Settings,
      "music" | "media" => Panel::Music,
      "session" | "notifs" => Panel::Session,
      "clipboard" | "clip" => Panel::Clipboard,
      other => return Err(format!("no panel {other:?}")),
    };
    let open = !sh.panel(which).get_untracked();
    sh.only(which, open);
    Ok(String::new())
  });
  cx.ipc("shell", "close", move |_| {
    sh.close_all();
    Ok(String::new())
  });
  cx.ipc("drawers", "close", move |_| {
    sh.close_all();
    Ok(String::new())
  });
  cx.ipc("lock", "lock", move |_| {
    sh.close_all();
    sh.locked.set(true);
    Ok(String::new())
  });
  // Settings has its own top-level alias.
  cx.ipc("wallpaper", "open", move |_| {
    sh.settings_tab.set(7);
    sh.only(Panel::Settings, true);
    Ok(String::new())
  });


}

pub fn logout(cx: &Cx) {
  shell(cx).close_all();
  cx.hyprland().exit();
}

pub fn suspend(cx: &Cx) {
  shell(cx).close_all();
  cx.logind().suspend();
}

pub fn hibernate(cx: &Cx) {
  shell(cx).close_all();
  cx.logind().hibernate();
}

pub fn reboot(cx: &Cx) {
  shell(cx).close_all();
  cx.logind().reboot();
}

pub fn shutdown(cx: &Cx) {
  shell(cx).close_all();
  cx.logind().power_off();
}
