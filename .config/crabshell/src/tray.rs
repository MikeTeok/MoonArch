//! StatusNotifier tray icons for the Warm Moon bar. Unlike the stock Tray
//! widget, this resolves absolute icon paths (RustDesk), renders larger
//! icons, and falls back to launching the matching desktop app when a tray
//! item ignores Activate (Steam, RustDesk).

use crate::state;
use crate::theme::*;
use crabshell::prelude::*;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn px(base: f32, scale: f32) -> u32 {
  (base * scale).round().max(0.0) as u32
}

fn tray_icon_size(scale: f32) -> u32 {
  (24.0 * scale).round().max(18.0) as u32
}

/// Icon source for an item, handling absolute IconName paths and Ayatana
/// icon directories before falling back to the stock lookup.
fn item_icon(item: &TrayItem, size: u32) -> Option<IconSource> {
  let name = match item.status {
    TrayStatus::NeedsAttention if !item.attention_icon_name.is_empty() => {
      item.attention_icon_name.as_str()
    }
    _ => item.icon_name.as_str(),
  };
  if !name.is_empty() {
    let direct = PathBuf::from(name);
    if direct.is_absolute() && direct.is_file() {
      return Some(IconSource::File(direct));
    }
    if !item.icon_theme_path.is_empty() && !name.contains('/') {
      let dir = Path::new(&item.icon_theme_path);
      if dir.is_absolute() {
        for extension in ["png", "svg"] {
          let file = dir.join(format!("{name}.{extension}"));
          if file.is_file() {
            return Some(IconSource::File(file));
          }
        }
      }
    }
    if Path::new(name).is_absolute() {
      return None;
    }
  }
  item.icon(size)
}

fn normalize(value: &str) -> String {
  value
    .trim()
    .trim_end_matches(".desktop")
    .to_ascii_lowercase()
}

/// The desktop entry that belongs to a tray item, matched by its title/app id.
fn desktop_match(cx: &Cx, item: &TrayItem) -> Option<DesktopEntry> {
  let title = normalize(&item.title);
  let app_id = normalize(&item.app_id);
  if title.is_empty() && app_id.is_empty() {
    return None;
  }
  let entries = cx.desktop_entries();
  let apps = entries.applications();
  apps.with(|all| {
    all
      .iter()
      .find(|entry| {
        if entry.no_display {
          return false;
        }
        let name = normalize(&entry.name);
        let id = normalize(&entry.id);
        let last = id.rsplit('.').next().unwrap_or(id.as_str());
        let wm = normalize(&entry.startup_wm_class);
        let matches = |value: &str| {
          !value.is_empty() && (value == name || value == id || value == last || value == wm)
        };
        matches(&title) || matches(&app_id)
      })
      .cloned()
  })
}

fn window_present(cx: &Cx, item: &TrayItem, entry: &DesktopEntry) -> bool {
  let title = normalize(&item.title);
  let app_id = normalize(&item.app_id);
  let name = normalize(&entry.name);
  let id = normalize(&entry.id);
  let last = id.rsplit('.').next().unwrap_or("").to_owned();
  let wm = normalize(&entry.startup_wm_class);
  let aliases = [
    title.as_str(),
    app_id.as_str(),
    name.as_str(),
    id.as_str(),
    last.as_str(),
    wm.as_str(),
  ];
  cx.toplevels().list().get().iter().any(|window| {
    let app = normalize(&window.app_id);
    let window_title = normalize(&window.title);
    let app_hit = !app.is_empty()
      && aliases
        .iter()
        .any(|alias| !alias.is_empty() && *alias == app);
    let title_hit = !window_title.is_empty()
      && ((!title.is_empty() && window_title == title)
        || (!name.is_empty() && window_title == name)
        || (title.len() >= 4 && window_title.contains(&title)));
    app_hit || title_hit
  })
}

fn tray_menu_style() -> Style {
  panel_style().radius(10.0).padding(4, 0).font(sans(13.0))
}

fn open_tray_menu(cx: &Cx, host: &TrayHost, id: &str) {
  host.open_menu(id);
  let menu_host = host.clone();
  let id_owned = id.to_owned();
  cx.open_popup(move |cx| {
    let menu_signal = menu_host.menu();
    let closer = cx.clone();
    let id_check = id_owned.clone();
    cx.effect(move || {
      let open = menu_signal.get();
      if !open
        .as_ref()
        .is_some_and(|menu| menu.item == id_check)
      {
        closer.close_popup();
      }
    });

    let entries_host = menu_host.clone();
    let entries_id = id_owned.clone();
    let entries = move || {
      entries_host.menu().with(|menu| {
        menu
          .as_ref()
          .filter(|menu| menu.item == entries_id)
          .map(|menu| menu.entries.clone())
          .unwrap_or_default()
      })
    };
    let style_host = menu_host.clone();
    let style_id = id_owned.clone();
    let style = move || {
      if style_host
        .menu()
        .with(|menu| menu.as_ref().is_some_and(|menu| menu.item == style_id))
      {
        tray_menu_style()
      } else {
        Style::new()
      }
    };
    let activate_host = menu_host.clone();
    let activate_id = id_owned.clone();
    let submenu_host = menu_host.clone();
    let close_host = menu_host;
    let menu = Menu::new(entries)
      .style(style)
      .on_activate(move |_, entry| activate_host.menu_event(&activate_id, entry))
      .on_open_submenu(move |_, entry| submenu_host.open_submenu(entry));
    PopupWindow::new()
      .on_close(move || close_host.close_menu())
      .child(menu)
  });
}

fn tray_button(_cx: &Cx, host: &TrayHost, item: Memo<TrayItem>, scale: f32) -> Button {
  let icon_px = tray_icon_size(scale);
  let id = item.with_untracked(|item| item.id.clone());
  let source = move || {
    let current = item.with(|item| item.clone());
    item_icon(&current, icon_px).unwrap_or_else(|| IconSource::Name("image-missing".into()))
  };
  let click = {
    let host = host.clone();
    let id = id.clone();
    move |cx: &Cx| {
      let current = item.with_untracked(|item| item.clone());
      if current.item_is_menu && !current.menu.is_empty() {
        open_tray_menu(cx, &host, &id);
        return;
      }
      host.activate(&id);
      // Steam and RustDesk advertise status items but do not handle
      // Activate. If no matching window appears, launch their desktop app.
      if let Some(entry) = desktop_match(cx, &current) {
        let cx_check = cx.clone();
        let entry_check = entry.clone();
        let item_check = current;
        let _ = cx.after(Duration::from_millis(180), move || {
          if !window_present(&cx_check, &item_check, &entry_check) {
            state::launch_entry(&cx_check, &entry_check);
          }
        });
      }
    }
  };
  let right_click = {
    let host = host.clone();
    let id = id.clone();
    move |cx: &Cx| {
      let has_menu = item.with_untracked(|item| !item.menu.is_empty());
      if has_menu {
        open_tray_menu(cx, &host, &id);
      }
    }
  };
  let middle = {
    let host = host.clone();
    let id = id.clone();
    move |_: &Cx| host.secondary_activate(&id)
  };
  let scroll = {
    let host = host.clone();
    let id = id.clone();
    move |_: &Cx, steps: i32| host.scroll(&id, steps)
  };
  Button::new(Icon::new(source).size(icon_px))
    .accessible_name(move || {
      item.with(|item| {
        if item.title.is_empty() {
          item.app_id.clone()
        } else {
          item.title.clone()
        }
      })
    })
    .cursor(CursorShape::Pointer)
    .style(move || {
      Style::new()
        .padding(px(3.0, scale), px(4.0, scale))
        .radius(8.0)
        .transition(FADE)
    })
    .hover_style(move || Style::new().background(hover()))
    .pressed_style(move || Style::new().scale(0.94))
    .on_click(click)
    .on_right_click(right_click)
    .on_middle_click(middle)
    .on_scroll(scroll)
}

pub fn tray(cx: &Cx, scale: f32) -> Row {
  let host = cx.tray();
  let items = host.items();
  let visible_items = host.items();
  Row::new()
    .align(Align::Center)
    .visible(move || !visible_items.get().is_empty())
    .children_keyed(
      move || items.get(),
      |item| item.id.clone(),
      move |cx, item| tray_button(cx, &host, item, scale),
    )
}
