//! Warm Moon, recreated as a Crabshell desktop: Rosé Pine Moon floating top
//! bar and dock, Windows 11 style launcher, wallpaper settings, calendar,
//! music panel, control center, volume pill and lock screen.

mod aurora;
mod bar;
mod calendar;
mod cc;
mod clipboard;
mod config;
mod cursor;
mod dock;
mod gtk;
mod icons;
mod launcher;
mod lock;
mod menus;
mod music;
mod notify;
mod osd;
mod panels;

mod session;
mod settings;
mod shapes;
mod state;
mod theme;
mod tray;

use crabshell::prelude::*;
use std::path::PathBuf;

/// Sets a nested JSON string at `path`, returning whether its value changed.
fn set_json_string(
  root: &mut crabshell::serde_json::Map<String, crabshell::serde_json::Value>,
  path: &[&str],
  value: &str,
) -> bool {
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
    crabshell::serde_json::Value::String(value.to_owned()),
  );
  true
}

/// Keep OpenCode's accent-role tokens on Warm Moon's live Accent colour.
fn sync_opencode_theme(palette: &config::Palette) {
  let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
    return;
  };
  let path = home.join(".config/opencode/themes/rosepine-transparent.json");
  let Ok(text) = std::fs::read_to_string(&path) else {
    return;
  };
  let Ok(mut json) = crabshell::serde_json::from_str::<crabshell::serde_json::Value>(&text) else {
    return;
  };
  let accent = config::hex_string(palette.accent);
  let Some(root) = json.as_object_mut() else {
    return;
  };
  let mut changed = false;
  if let Some(defs) = root.get_mut("defs").and_then(|v| v.as_object_mut()) {
    // Legacy V1 theme.
    if defs.get("wmAccent").and_then(|v| v.as_str()) != Some(accent.as_str()) {
      defs.insert(
        "wmAccent".into(),
        crabshell::serde_json::Value::String(accent.clone()),
      );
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
  } else if root.contains_key("base") {
    // V2 theme: update every accent-derived token, including the selection
    // highlight, while leaving fixed on-accent foreground colours alone.
    for path in [
      &["base", "background", "selection"][..],
      &["base", "text", "action", "primary", "$selected"][..],
      &["base", "text", "action", "secondary", "$focused"][..],
      &["base", "text", "formfield", "$hovered"][..],
      &["base", "text", "formfield", "$focused"][..],
      &["base", "text", "formfield", "$pressed"][..],
      &["base", "text", "formfield", "$selected"][..],
      &["base", "syntax", "number"][..],
      &["base", "markdown", "heading"][..],
      &["dark", "hue", "purple", "400"][..],
    ] {
      changed |= set_json_string(root, path, &accent);
    }
  }
  if changed && let Ok(pretty) = crabshell::serde_json::to_string_pretty(&json) {
    let out = format!("{pretty}\n");
    if out != text {
      let _ = std::fs::write(&path, out);
    }
  }
}

fn main() {
  crabshell::run(|cx| {
    // Draw the shell on the GPU (Vello/wgpu). The CPU rasteriser saturates
    // one core during large translucent panel animations and drops frames.
    cx.set_renderer(RenderBackend::Gpu);
    cx.add_font(include_bytes!("assets/fonts/NotoSans-Regular.ttf"));
    cx.add_font(include_bytes!("assets/fonts/NotoSans-Italic.ttf"));
    cx.add_font(include_bytes!("assets/fonts/NotoSans-Medium.ttf"));
    cx.add_font(include_bytes!("assets/fonts/NotoSans-Bold.ttf"));
    cx.add_font(include_bytes!("assets/fonts/NotoSans-BoldItalic.ttf"));
    cx.add_font(include_bytes!("assets/fonts/IosevkaNerdFont-Regular.ttf"));
    cx.add_font(include_bytes!("assets/fonts/CascadiaCode-VF.ttf"));
    let panels = cx.popover_group(state::PANELS);
    let wall = cx.saved_state("warm-moon wallpaper", state::DEFAULT_WALL.to_owned());
    let locked = cx.runtime_state("locked", false);
    let query = cx.signal(String::new());
    config::install(cx);
    // Mirror the live Accent colour onto Hyprland's focused-window border.
    // `cx.process` re-runs hyprctl whenever the palette changes and reaps the
    // previous call; it also applies the saved accent at startup.
    let _hypr_border = cx.process(move || {
      let accent = config::palette().accent;
      let script = format!(
        r#"hl.config({{ general = {{ col = {{ active_border = "rgba({:02x}{:02x}{:02x}ff)" }} }} }})"#,
        accent.r, accent.g, accent.b
      );
      vec!["hyprctl".to_owned(), "eval".to_owned(), script]
    });
    let icon_theme = config::icon_theme();
    cx.set_icon_theme(icon_theme.clone());
    icons::apply_to_desktop(&icon_theme);
    cursor::apply_to_desktop(&config::cursor_theme(), config::cursor_size());
    gtk::apply_to_desktop(&config::palette(), config::opacity(), true);
    sync_opencode_theme(&config::palette());
    aurora::sync_theme(&config::palette(), config::opacity());
    cx.on_change(
      move || Some(config::icon_theme()),
      move |cx, theme| {
        cx.set_icon_theme(theme.clone());
        icons::apply_to_desktop(theme);
      },
    );
    cx.on_change(
      move || Some((config::cursor_theme(), config::cursor_size())),
      move |_cx, settings| {
        let (theme, size) = settings;
        cursor::apply_to_desktop(theme, *size);
      },
    );
    cx.on_change(
      move || Some((config::palette(), config::opacity())),
      move |_cx, appearance| {
        let (palette, opacity) = appearance;
        gtk::apply_to_desktop(palette, *opacity, false);
        sync_opencode_theme(palette);
        aurora::sync_theme(palette, *opacity);
      },
    );
    let sh = state::Shell {
      panels,
      wall,
      query,
      locked,
      dock_restart: cx.signal(0_u32),
      settings_tab: cx.signal(0_usize),
      control_tab: cx.signal(state::ControlTab::Wifi),
    };
    cx.provide(sh);

    // Share the chosen wallpaper with the crabshell greeter.
    cx.share_wallpaper(move || PathBuf::from(wall.get()));

    state::ipc(cx);
    lock::setup(cx);
    // Start recording clipboard history at shell startup, capped at 10
    // entries, so the history panel has entries copied before it is opened.
    clipboard::setup(cx);
    notify::setup(cx);

    cx.per_output(move |cx, output| {
      vec![
        Wallpaper::new(move || PathBuf::from(wall.get()))
          .transition(ImageTransition::crossfade(Transition::new(350)))
          .window(cx, output),
        bar::bar(cx, output),
        dock::dock(cx, output),
        notify::toasts(cx, output),
      ]
    });

    panels::host(cx);
  });
}
