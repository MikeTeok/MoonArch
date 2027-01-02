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
mod sync;
mod theme;
mod tray;

use crabshell::prelude::*;
use std::path::PathBuf;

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
    sync::sync_all(&config::palette(), config::opacity());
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
        sync::sync_all(palette, *opacity);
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
