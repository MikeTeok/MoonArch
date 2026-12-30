//! Warm Moon, recreated as a Crabshell desktop: Rosé Pine Moon floating top
//! bar and dock, Windows 11 style launcher, wallpaper settings, calendar,
//! music panel, control center, volume pill and lock screen.

mod bar;
mod calendar;
mod cc;
mod config;
mod dock;
mod gtk;
mod icons;
mod launcher;
mod lock;
mod menus;
mod music;
mod osd;
mod panels;
mod session;
mod settings;
mod state;
mod theme;

use crabshell::prelude::*;
use std::path::PathBuf;

fn main() {
  crabshell::run(|cx| {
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
    let icon_theme = config::icon_theme();
    cx.set_icon_theme(icon_theme.clone());
    icons::apply_to_desktop(&icon_theme);
    gtk::apply_to_desktop(&config::palette(), config::opacity(), true);
    cx.on_change(
      move || Some(config::icon_theme()),
      move |cx, theme| {
        cx.set_icon_theme(theme.clone());
        icons::apply_to_desktop(theme);
      },
    );
    cx.on_change(
      move || Some((config::palette(), config::opacity())),
      move |_cx, appearance| {
        let (palette, opacity) = appearance;
        gtk::apply_to_desktop(palette, *opacity, false);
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
    osd::setup(cx);

    cx.per_output(move |cx, output| {
      vec![
        Wallpaper::new(move || PathBuf::from(wall.get()))
          .transition(ImageTransition::crossfade(Transition::new(350)))
          .window(cx, output),
        bar::bar(cx, output),
        dock::dock(cx, output),
      ]
    });

    panels::host(cx);
  });
}
