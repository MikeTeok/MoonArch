//! The bottom dock: pinned apps as large icons with a Plank style zoom that
//! lifts and enlarges icons near the pointer. Dock size, gap, screen gap,
//! corner radius and animation timings follow Dock settings; its background
//! uses the shared Shell background (Theme > Background opacity).
//! Right-click opens the dock menu.

use crate::config;
use crate::menus;
use crate::panels;
use crate::shapes::{self, AttachedEdge};
use crate::state::{self, Panel};
use crate::theme::*;
use crabshell::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

/// Desktop-entry aliases that identify an application's compositor windows.
#[derive(Clone)]
struct AppMatch {
  /// Lowercased ids, StartupWMClass values and Exec program names.
  aliases: Vec<String>,
  /// Lowercased names, for windows that expose no app id (such as vkcube).
  titles: Vec<String>,
}

/// Lowercase a window or desktop-entry identifier.
fn normalized(value: &str) -> String {
  value
    .trim()
    .trim_end_matches(".desktop")
    .to_ascii_lowercase()
}

/// Drop a trailing version number, so `kbd-layout-viewer5` matches the
/// `kbd-layout-viewer` window class its toolkit sets.
fn without_version(value: &str) -> &str {
  let trimmed = value.trim_end_matches(|c: char| c.is_ascii_digit());
  trimmed.trim_end_matches(|c: char| matches!(c, '-' | '_' | '.'))
}

/// Compare identifiers, allowing a trailing version number on either side.
fn same_id(a: &str, b: &str) -> bool {
  if a == b {
    return true;
  }
  let a = without_version(a);
  let b = without_version(b);
  !a.is_empty() && a == b
}

/// Collapse case, spaces and punctuation, for matching a title against a name.
fn compact(value: &str) -> String {
  value
    .chars()
    .filter(|c| c.is_alphanumeric())
    .flat_map(char::to_lowercase)
    .collect()
}

impl AppMatch {
  fn new(entry: &DesktopEntry) -> Self {
    let mut aliases: Vec<String> = Vec::new();
    let mut titles: Vec<String> = Vec::new();
    let mut add_alias = |value: &str| {
      let value = normalized(value);
      if !value.is_empty() && !aliases.contains(&value) {
        aliases.push(value);
      }
    };
    add_alias(&entry.id);
    if let Some(last) = entry.id.rsplit('.').next() {
      add_alias(last);
    }
    add_alias(&entry.startup_wm_class);
    if let Some(program) = entry.command.first() {
      let basename = std::path::Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(program);
      add_alias(basename);
    }
    let name = normalized(&entry.name);
    if !name.is_empty() {
      titles.push(name);
    }
    for alias in &aliases {
      let alias = alias.clone();
      if !titles.contains(&alias) {
        titles.push(alias.clone());
      }
      let stem = without_version(&alias);
      if !stem.is_empty() {
        let stem = stem.to_owned();
        if !titles.contains(&stem) {
          titles.push(stem);
        }
      }
    }
    AppMatch { aliases, titles }
  }

  fn matches(&self, app_id: &str) -> bool {
    let app_id = normalized(app_id);
    if app_id.is_empty() {
      return false;
    }
    if self.aliases.iter().any(|alias| same_id(alias, &app_id)) {
      return true;
    }
    // Some windows carry a reverse-DNS app id while the desktop entry is
    // named only by the application, such as org.mozilla.firefox / firefox.
    let last = app_id.rsplit('.').next().unwrap_or(&app_id);
    self.aliases.iter().any(|alias| same_id(alias, last))
  }

  /// Match a window by its app id when it has one, or by its title when the
  /// client never set an app id (vkcube is one).
  fn matches_window(&self, window: &Toplevel) -> bool {
    let app_id = window.app_id.trim();
    if !app_id.is_empty() {
      return self.matches(app_id);
    }
    let title = normalized(&window.title);
    let compact_title = compact(&title);
    if compact_title.is_empty() {
      return false;
    }
    self.titles.iter().any(|name| {
      let name_title = normalized(name);
      name_title == title || compact(&name_title) == compact_title
    })
  }
}

/// Plank's zoom geometry for one icon: returns its scale, horizontal shift
/// away from the pointer and the lift weight, all driven by cursor distance.
fn zoom_at(
  cursor_x: Option<f32>,
  center_x: f32,
  icon: f32,
  zoom_amount: f32,
  progress: f32,
) -> (f32, f32, f32) {
  let progress = progress.clamp(0.0, 1.0);
  let Some(cursor_x) = cursor_x else {
    return (1.0, 0.0, 0.0);
  };
  if progress <= 0.0 {
    return (1.0, 0.0, 0.0);
  }
  let zoom_pct = 1.0 + zoom_amount.clamp(0.0, 80.0) / 100.0;
  let zoom_in = 1.0 + (zoom_pct - 1.0) * progress;
  let zoom_span = (icon * zoom_pct).max(1.0);
  let delta = cursor_x - center_x;
  let offset = delta.abs().min(zoom_span);
  let offset_percent = (offset / zoom_span).min(1.0);
  let shift = if delta > 0.0 { -offset } else { offset }
    * (zoom_in - 1.0)
    * (1.0 - offset_percent / 3.0);
  let weight = 1.0 - offset_percent * offset_percent;
  let scale = 1.0 + weight * (zoom_in - 1.0);
  (scale, shift, weight * progress)
}

/// Pinned apps that are currently mounted in the dock, in dock order.
fn loaded_pinned(slots: &[(String, Signal<Rect>)], pinned: &[String]) -> Vec<String> {
  pinned
    .iter()
    .filter(|id| slots.iter().any(|(slot_id, _)| slot_id == *id))
    .cloned()
    .collect()
}

/// Horizontal centres of the mounted slots for `loaded`.
fn slot_centers(slots: &[(String, Signal<Rect>)], loaded: &[String]) -> Vec<f32> {
  let mut centers: Vec<f32> = loaded
    .iter()
    .filter_map(|id| {
      slots
        .iter()
        .find(|(slot_id, _)| slot_id == id)
        .and_then(|(_, geom)| {
          let g = geom.get_untracked();
          (g.width > 0.0).then_some(g.x + g.width * 0.5)
        })
    })
    .collect();
  centers.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
  centers
}

pub fn dock(cx: &Cx, output: &Output) -> PanelWindow {
  let rect = cx.signal(Rect::default());
  let sh = state::shell(cx);
  let launcher_open = sh.panel(Panel::Launcher);
  let settings_open = sh.panel(Panel::Settings);

  // Dynamic geometry from the Dock settings. These closures are reactive, so
  // the window and its blur/mask follow live slider changes.
  let win_h = move || {
    let m = config::dock_metrics();
    let edge = config::dock().edge_gap.clamp(0.0, 60.0);
    (m.height + panels::PAD_TOP as f32 + edge).round().max(1.0) as u32
  };
  let edge_gap = move || config::dock().edge_gap.clamp(0.0, 60.0);
  let hide_dist = move || {
    let m = config::dock_metrics();
    m.height + edge_gap() + 16.0
  };
  let radius = move || config::dock_metrics().radius;
  let hide_ms = move || config::dock().hide_time.round().max(0.0) as u32;
  // Hidden reveal strip: at least 6 px from the bottom edge, even when the
  // dock's own edge gap is 0 (the concave edge-attached dock).
  let reveal_height = move || (edge_gap() + 1.0).max(6.0);
  let reveal_top = move || win_h() as f32 - reveal_height();

  // Intelligent hide (Plank / warm-moon): hide when a window of the active
  // application overlaps the shown dock rectangle. The focused window's
  // app id is matched against every toplevel of that app on the same
  // workspace, using the compositor's toplevel rectangles.
  let info = cx.output_info(output.name());
  let toplevels = cx.toplevels();
  let toplevel_list = toplevels.list();
  let workspaces = cx.hyprland().workspaces();
  let overlaps = cx.memo(move || {
    let r = rect.get();
    if r.width <= 0.0 || r.height <= 0.0 {
      return false;
    }
    let active_ws = workspaces
      .get()
      .into_iter()
      .find(|w| w.focused)
      .map(|w| w.name);
    let h = win_h() as f32;
    let out_h = info.with(|i| i.as_ref().map_or(1080, |i| i.height)) as f32;
    let win_top = out_h - h;
    let (dx0, dy0) = (r.x, win_top + r.y);
    let (dx1, dy1) = (dx0 + r.width, dy0 + r.height);
    let list = toplevel_list.get();
    let Some(active) = list.iter().find(|t| t.activated) else {
      return false;
    };
    let app = active.app_id.clone();
    let ws = active_ws.or_else(|| active.workspace.clone());
    list.iter().any(|t| {
      if t.app_id != app || t.minimized || t.hidden {
        return false;
      }
      if let (Some(a), Some(b)) = (&ws, &t.workspace)
        && a != b
      {
        return false;
      }
      t.rect.is_some_and(|wr| {
        let wx0 = wr.x;
        let wy0 = wr.y;
        let wx1 = wx0 + wr.width;
        let wy1 = wy0 + wr.height;
        wx0 < dx1 && wx1 > dx0 && wy0 < dy1 && wy1 > dy0
      })
    })
  });

  // `inside`: the pointer is over the dock card or the gap below it (the
  // outer hover sensor covers the dock's width down to the screen edge).
  // `shown`: the dock is out. Hide only when the active app overlaps and
  // the pointer is not inside; reveal as soon as the pointer touches the
  // bottom strip under the dock.
  let inside = cx.signal(false);
  let shown = cx.signal(true);
  // Pointer position in the sensor's own coordinates, shared with the cards
  // so zoom follows the cursor continuously across the whole dock height.
  let pointer: Signal<Option<Point>> = cx.signal(None);
  let sensor_rect = cx.signal(Rect::default());
  // True only while a pinned dock item is being dragged to a new slot.
  let drag_gesture: Signal<bool> = cx.signal(false);
  cx.effect(move || {
    // Keep the dock out while the launcher is on screen, even when the
    // focused app overlaps it or the launcher holds the pointer grab.
    let want_hide = overlaps.get()
      && !inside.get()
      && !launcher_open.get()
      && !settings_open.get()
      && !drag_gesture.get();
    if want_hide && shown.get_untracked() {
      shown.set(false);
    } else if !want_hide && !shown.get_untracked() {
      shown.set(true);
    }
  });
  let offset = cx.animate(
    move || if shown.get() { 0.0 } else { 1.0 },
    move || Transition::new(hide_ms()).easing(Easing::Bezier(0.4, 0.0, 0.2, 1.0)),
  );
  let fade = cx.animate(
    move || if shown.get() { 0.0 } else { 1.0 },
    move || Transition::new(config::dock().fade_time.round().max(0.0) as u32),
  );
  let blur = move || {
    let r = rect.get();
    if r.width <= 0.0 || r.height <= 0.0 {
      return None;
    }
    let dy = offset.get() * hide_dist();
    let moved = Rect::new(r.x, r.y + dy, r.width, r.height);
    if config::dock().concave {
      shapes::attached_region(moved, radius(), AttachedEdge::Bottom)
    } else {
      Some(
        Region::rect(
          r.x.round() as i32,
          (r.y + dy).round() as i32,
          r.width.ceil() as u32,
          r.height.ceil() as u32,
        )
        .radius(radius()),
      )
    }
  };
  let mask = move || {
    let r = rect.get();
    if r.width <= 0.0 || r.height <= 0.0 {
      return Some(Region::empty());
    }
    let x = r.x.round() as i32;
    let y = r.y.round() as i32;
    let w = r.width.ceil() as u32;
    let h = r.height.ceil() as u32;
    let wh = win_h() as i32;
    if shown.get() {
      let card = if config::dock().concave {
        shapes::attached_region(r, radius(), AttachedEdge::Bottom)
          .unwrap_or_else(Region::empty)
      } else {
        Region::rect(x, y, w, h).radius(radius())
      };
      let gap_top = (r.y + r.height).round() as i32;
      let gap_h = (wh - gap_top).max(0) as u32;
      Some(card.union(Region::rect(x, gap_top, w, gap_h)))
    } else {
      // While hidden a bottom-edge strip reveals the dock; keep it at least
      // 6 px tall so a dock with edge_gap = 0 (concave) is easy to summon.
      let strip_y = reveal_top().round() as i32;
      let strip_h = reveal_height().ceil() as u32;
      Some(Region::rect(x, strip_y, w, strip_h))
    }
  };
  let surface = Canvas::new(move |pen| {
    if !config::dock().concave {
      return;
    }
    let r = rect.get();
    if r.width <= 0.0 || r.height <= 0.0 {
      return;
    }
    let dy = offset.get() * hide_dist();
    let moved = Rect::new(r.x, r.y + dy, r.width, r.height);
    let opacity = (1.0 - fade.get()).clamp(0.0, 1.0);
    shapes::paint_attached(
      pen,
      moved,
      radius(),
      AttachedEdge::Bottom,
      true,
      shell_bg(),
      bar_border(),
      opacity,
    );
  })
  .style(Style::new());

  // Hyprland with `input:follow_mouse = 0` keeps pointer focus on a layer
  // surface when the pointer moves onto an unfocused window, so the dock
  // never receives `wl_pointer.leave` while the cursor is over an inactive
  // window. Poll the compositor cursor only while the pointer is inside the
  // dock, and clear hover once it leaves the dock's input mask.
  let cursor_watch = cx.process(move || {
    if inside.get() {
      vec![
        "sh",
        "-c",
        "while true; do hyprctl cursorpos 2>/dev/null; sleep 0.04; done",
      ]
    } else {
      vec!["sleep", "86400"]
    }
  });
  let _cursor_watch = cursor_watch.on_line(move |line| {
    let mut parts = line.split(',');
    let Some(x) = parts
      .next()
      .and_then(|value| value.trim().parse::<f32>().ok())
    else {
      return;
    };
    let Some(y) = parts
      .next()
      .and_then(|value| value.trim().parse::<f32>().ok())
    else {
      return;
    };
    let r = rect.get();
    if r.width <= 0.0 || r.height <= 0.0 {
      return;
    }
    let Some((ox, oy, oh)) = info.with(|i| {
      i.as_ref()
        .map(|i| (i.x as f32, i.y as f32, i.height as f32))
    }) else {
      return;
    };
    let wh = win_h() as f32;
    let local_x = x - ox;
    let local_y = y - (oy + oh - wh);
    let within_x = local_x >= r.x && local_x <= r.x + r.width;
    let within_y = if shown.get_untracked() {
      local_y >= r.y && local_y <= wh + 1.0
    } else {
      local_y >= reveal_top() - 1.0 && local_y <= wh + 1.0
    };
    if inside.get_untracked()
      && !drag_gesture.get_untracked()
      && !(within_x && within_y)
    {
      inside.set(false);
    }
  });

  let entries = cx.desktop_entries();
  let apps_sig = entries.applications();
  let apps = cx.memo(move || {
    let pinned = config::pinned();
    let running = toplevels.list().get();
    apps_sig.with(|all| {
      let mut out: Vec<DesktopEntry> = pinned
        .iter()
        .filter_map(|id| {
          all.iter()
            .find(|e| !e.no_display && &e.id == id)
            .cloned()
        })
        .collect();
      // Running applications without a pinned dock item appear after the
      // pinned ones as transient items, in first-seen window order.
      for window in &running {
        if window.app_id.trim().is_empty() && window.title.trim().is_empty() {
          continue;
        }
        if out
          .iter()
          .any(|entry| AppMatch::new(entry).matches_window(window))
        {
          continue;
        }
        let mut fallback: Option<DesktopEntry> = None;
        let mut found: Option<DesktopEntry> = None;
        for entry in all {
          if !AppMatch::new(entry).matches_window(window) {
            continue;
          }
          if !entry.no_display {
            found = Some(entry.clone());
            break;
          }
          if fallback.is_none() {
            fallback = Some(entry.clone());
          }
        }
        if let Some(entry) = found.or(fallback) {
          if !out.iter().any(|existing| existing.id == entry.id) {
            out.push(entry);
          }
        }
      }
      out
    })
  });
  let key = cx.memo(move || {
    format!(
      "{:?}|{:?}|{}",
      config::dock(),
      config::palette(),
      sh.dock_restart.get()
    )
  });

  let area = Column::new()
    .justify(Justify::End)
    .align(Align::Center)
    .style(move || {
      Style::new()
        .height(win_h() as f32)
        .padding_bottom(edge_gap().round().max(0.0) as u32)
        .translate(0.0, offset.get() * hide_dist())
    })
    .children_keyed(
      move || vec![key.get()],
      |k: &String| k.clone(),
      move |cx, _| {
        build_card(
          cx,
          rect,
          sensor_rect,
          pointer,
          drag_gesture,
          apps,
          fade,
          inside,
          shown,
          toplevels,
        )
      },
    );

  // Hover sensor: spans the dock's width and the whole window height down
  // to the screen edge; the card slides down inside it while hiding.
  let sensor = Button::new(area)
    .accessible_name("Dock")
    .cursor(CursorShape::Default)
    .hovered(inside)
    .pointer_position(pointer)
    .geometry(sensor_rect)
    .style(move || Style::new().height(win_h() as f32).padding(0, 0))
    .on_right_click(|cx| menus::dock_menu(cx));

  PanelWindow::new(output)
    .anchors(Edge::Bottom | Edge::Left | Edge::Right)
    .margins(Margins::new(0, 0, 0, 0))
    .height(win_h)
    .layer(Layer::Top)
    .exclusive_zone(-1)
    .namespace("warm-moon-dock")
    .style(move || Style::new())
    .blur(blur)
    .mask(mask)
    .child(
      Stack::new()
        .child(surface)
        .child(
          Row::new()
            .justify(Justify::Center)
            .align(Align::End)
            .child(sensor),
        ),
    )
}

/// Strips the application name off a window title, as Plank's
/// `shorten_window_name` does ("YouTube — Mozilla Firefox" → "YouTube").
fn shorten_window_name(window: &str, app_name: &str) -> String {
  let separators = [" - ", " — ", " – ", ": "];
  let mut tokens: Vec<&str> = app_name
    .split([' ', '-', '–'])
    .filter(|token| token.chars().count() >= 3)
    .collect();
  tokens.push(app_name);

  for token in tokens {
    let token = token.trim();
    if token.chars().count() < 3 {
      continue;
    }
    for separator in separators {
      let prefix = format!("{token}{separator}");
      if let Some(head) = window.get(..prefix.len()) {
        if head.eq_ignore_ascii_case(&prefix) {
          return window[prefix.len()..].to_string();
        }
      }
      let suffix = format!("{separator}{token}");
      if window.len() > suffix.len() {
        if let Some(tail) = window.get(window.len() - suffix.len()..) {
          if tail.eq_ignore_ascii_case(&suffix) {
            return window[..window.len() - suffix.len()].to_string();
          }
        }
      }
    }
  }

  window.to_string()
}

/// Warm Moon's dock item menu, following Plank's
/// `ApplicationDockItem.get_menu_items`:
/// 1. "Keep in Dock" (unchecking it unpins the item)
/// 2. "Close" / "Close All" when the app has windows
/// 3. the launcher's FDO desktop actions (New Window, New Private Window, …)
/// 4. one entry per window when there is more than one
/// 5. "Dock Settings…" separated at the end
fn dock_item_menu(
  cx: &Cx,
  entry: &DesktopEntry,
  ident: &AppMatch,
  toplevels: Toplevels,
) {
  let mut items: Vec<menus::Item> = Vec::new();
  let pinned = config::pinned().iter().any(|id| id == &entry.id);
  let app_id = entry.id.clone();
  items.push(menus::Item::Check {
    label: "Keep in Dock".into(),
    checked: pinned,
    action: Box::new(move |_cx| {
      if pinned {
        config::unpin(&app_id);
      } else {
        config::pin(&app_id);
      }
    }),
  });

  let windows: Vec<Toplevel> = toplevels
    .list()
    .get()
    .into_iter()
    .filter(|window| ident.matches_window(window))
    .collect();
  if !windows.is_empty() {
    let label = if windows.len() > 1 {
      "Close All"
    } else {
      "Close"
    };
    let ids: Vec<u64> = windows.iter().map(|window| window.id).collect();
    items.push(menus::Item::Action {
      label: label.to_owned(),
      action: Box::new(move |cx| {
        let toplevels = cx.toplevels();
        for id in &ids {
          toplevels.close(*id);
        }
      }),
    });
  }

  if !entry.actions.is_empty() {
    if !items.is_empty() {
      items.push(menus::Item::Separator);
    }
    for desktop_action in &entry.actions {
      let app = entry.id.clone();
      let action_id = desktop_action.id.clone();
      let label = if desktop_action.name.trim().is_empty() {
        desktop_action.id.clone()
      } else {
        desktop_action.name.clone()
      };
      items.push(menus::Item::Action {
        label,
        action: Box::new(move |cx| {
          cx.desktop_entries().launch_action(&app, &action_id);
        }),
      });
    }
  }

  if windows.len() > 1 {
    let listed: Vec<&Toplevel> = windows
      .iter()
      .filter(|window| window.parent.is_none())
      .collect();
    if !listed.is_empty() {
      if !items.is_empty() {
        items.push(menus::Item::Separator);
      }
      for window in listed {
        let title = {
          let title = if window.title.trim().is_empty() {
            "Window"
          } else {
            window.title.as_str()
          };
          shorten_window_name(title, &entry.name)
        };
        if window.activated {
          items.push(menus::Item::Disabled(title));
        } else {
          let id = window.id;
          items.push(menus::Item::Action {
            label: title,
            action: Box::new(move |cx| cx.toplevels().activate(id)),
          });
        }
      }
    }
  }

  if !items.is_empty() {
    items.push(menus::Item::Separator);
  }
  items.push(menus::Item::Action {
    label: "Dock Settings…".into(),
    action: Box::new(|cx| state::open_settings(cx, 1)),
  });
  menus::open_items(cx, items, Edge::Top | Edge::Left, Edge::Top | Edge::Right);
}

#[allow(clippy::too_many_arguments)]
fn build_card(
  cx: &Cx,
  rect: Signal<Rect>,
  sensor_rect: Signal<Rect>,
  pointer: Signal<Option<Point>>,
  drag_gesture: Signal<bool>,
  apps: Memo<Vec<DesktopEntry>>,
  fade: ReadSignal<f32>,
  inside: Signal<bool>,
  shown: Signal<bool>,
  toplevels: Toplevels,
) -> Button {
  let d = config::dock();
  let m = config::dock_metrics();
  let icon_size = m.icon;
  let icon_f = icon_size as f32;
  let scale = icon_f / 44.0;
  let zoom_ms = d.zoom_time.round().max(0.0) as u32;
  let click_ms = d.click_time.round().max(0.0) as u32;
  let bounce_ms = d.bounce_time.round().max(0.0) as u32;
  let move_ms = d.move_time.round().max(0.0) as u32;
  let glow_ms = d.glow_time.round().max(0.0) as u32;

  let zoom_t = Transition::new(zoom_ms).easing(Easing::Bezier(0.2, 0.8, 0.2, 1.0));
  let click_t = Transition::new(click_ms);
  let move_t = Transition::new(move_ms).easing(Easing::Bezier(0.2, 0.8, 0.2, 1.0));
  let glow_t = Transition::new(glow_ms);
  let bounce_t = Transition::new((bounce_ms / 2).max(1));
  let lift_amount = -12.0 * scale.clamp(0.7, 1.8);
  let bounce_height = 16.0 * scale.clamp(0.7, 1.8);
  let dot_h = (icon_f * 0.09).round().max(3.0);
  let dot_w = (icon_f * 0.22).round().max(8.0);
  let dot_gap = (icon_f * 0.04).round().max(1.0);
  // The icon is centered in the card on its own; the running indicator sits
  // below it in the card's bottom padding instead of reserving flow space.
  let inner_h = m.height - 2.0 * m.card_pad_v as f32;
  let icon_top = (inner_h - icon_f) * 0.5;
  let dot_top = icon_top + icon_f + dot_gap;
  // Icon padding scales down with the Gap setting (default 8) so Gap = 0
  // really puts icons edge to edge; at the default it is unchanged.
  let gap_scale = (m.gap as f32 / 8.0).clamp(0.0, 1.0);
  let btn_h = ((icon_f * 0.18) * gap_scale).round() as u32;
  let btn_radius = (icon_f * 0.32).round().max(6.0);
  let row_gap = m.gap;
  let group_gap = (m.gap * 2).clamp(4, 16);
  let sep_h = (icon_f * 0.77).round().max(12.0);
  let side_icon = (icon_f * 0.78).round().max(16.0) as u32;
  let side_pad = ((icon_f * 0.22) * gap_scale).round() as u32;
  let side_radius = (m.radius * 0.7).max(6.0);

  // Lightweight drag reorder state. Only the single overlay reads the
  // pointer animation each frame; the items just hide/show via `drag_id`.
  let drag_id: Signal<Option<String>> = cx.signal(None);
  let drag_target_x: Signal<f32> = cx.signal(0.0);
  let press_x: Signal<Option<f32>> = cx.signal(None);
  let slot_geoms: Rc<RefCell<Vec<(String, Signal<Rect>)>>> = Rc::new(RefCell::new(Vec::new()));
  let overlay_x = cx.animation(move || drag_target_x.get(), move_t);
  let settle_timer = cx
    .after(Duration::from_millis(move_ms.max(1) as u64), move || {
      if !drag_gesture.get_untracked() {
        drag_id.set(None);
      }
    })
    .stopped();

  // Global zoom envelope: fades in when the pointer enters the dock hover
  // region and out when it leaves, while the per-icon spread follows the
  // pointer continuously. Keep the last cursor x while the pointer is away
  // so the exit animation zooms back down in place instead of snapping.
  let zoom_progress = cx.animate(
    move || {
      if inside.get() && shown.get() && !drag_gesture.get() {
        1.0_f32
      } else {
        0.0_f32
      }
    },
    zoom_t,
  );
  let cursor_x: Signal<Option<f32>> = cx.signal(None);
  cx.effect(move || {
    if inside.get()
      && shown.get()
      && let Some(p) = pointer.get()
    {
      cursor_x.set(Some(sensor_rect.get().x + p.x));
    }
  });
  let glow_pad = icon_f * 0.25;

  let icons = Row::new()
    .align(Align::Center)
    .gap(row_gap)
    .children_keyed(
      move || apps.get(),
      |e: &DesktopEntry| e.id.clone(),
      move |cx, entry| {
        let entry_value = entry.with_untracked(|e| e.clone());
        let id = entry_value.id.clone();
        let name = entry_value.name.clone();
        let entry_cx = cx.clone();
        let icon_id = id.clone();
        let launch_entry = entry_value.clone();
        let ident = AppMatch::new(&entry_value);
        let menu_entry = entry_value.clone();
        let menu_ident = ident.clone();
        // The icon's base box in window coordinates; transforms do not move
        // it, so zoom can measure pointer distance from a stable center.
        let geom: Signal<Rect> = cx.signal(Rect::default());
        {
          let mut slots = slot_geoms.borrow_mut();
          if let Some((_, slot)) = slots.iter_mut().find(|(key, _)| key == &id) {
            *slot = geom;
          } else {
            slots.push((id.clone(), geom));
          }
        }

        // Focused-application gradient glow, faded over Focus glow time.
        let glow_ident = ident.clone();
        let glow = cx.animate(
          move || {
            if toplevels
              .list()
              .get()
              .iter()
              .any(|t| t.activated && glow_ident.matches_window(t))
            {
              1.0_f32
            } else {
              0.0_f32
            }
          },
          glow_t,
        );
        // Launch bounce.
        let launched = cx.signal(false);
        let bounce = cx.animate(
          move || if launched.get() { 1.0_f32 } else { 0.0_f32 },
          bounce_t,
        );
        let bounce_timer = cx
          .after(Duration::from_millis((bounce_ms / 2).max(1) as u64), move || {
            launched.set(false);
          })
          .stopped();
        let dot_ident = ident.clone();
        let click_ident = ident;
        // Full-dock-height gradient glow behind this item, tinted with the
        // palette's accent colour. It sits outside the scaled button so the
        // gradient keeps spanning the dock background while the icon zooms.
        let glow_layer = Row::new().style(move || {
          let g = geom.get();
          let amount = config::dock().zoom_amount.clamp(0.0, 80.0);
          let (scale_now, shift, _) = zoom_at(
            cursor_x.get(),
            g.x + g.width * 0.5,
            icon_f,
            amount,
            zoom_progress.get(),
          );
          let width = icon_f * scale_now + glow_pad;
          Style::new()
            .left((g.width - width) * 0.5 + shift)
            .top(-(m.card_pad_v as f32))
            .width(width)
            .height(m.height)
            .opacity(glow.get().clamp(0.0, 1.0))
            .gradient(Gradient::linear(
              180.0,
              accent().with_alpha(0.0),
              accent().with_alpha(0.35),
            ))
        });
        let button = Button::new(
          Stack::new()
            .style(move || Style::new().width(icon_f).height(inner_h))
            .child(
              Icon::new(move || app_icon(&entry_cx, &icon_id, icon_size))
                .fallback("application-x-executable-symbolic")
                .size(icon_size)
                .style(move || Style::new().left(0.0).top(icon_top)),
            )
            .child(Row::new().style(move || {
              let windows = toplevels.list().get();
              let running = windows
                .iter()
                .any(|t| dot_ident.matches_window(t));
              let focused = windows
                .iter()
                .any(|t| t.activated && dot_ident.matches_window(t));
              let width = if focused { dot_w } else { dot_h };
              Style::new()
                .left((icon_f - width) * 0.5)
                .top(dot_top)
                .width(width)
                .height(dot_h)
                .radius(dot_h / 2.0)
                .background(WHITE)
                .opacity(if running { 1.0 } else { 0.0 })
                .shadow(Shadow::new(0.0, 0.0, 8.0, WHITE.with_alpha(0.55)))
                .transition(glow_t)
            })),
        )
        .accessible_name(name)
        .style(move || {
          let g = geom.get();
          let amount = config::dock().zoom_amount.clamp(0.0, 80.0);
          let (scale_now, shift, lift_weight) = zoom_at(
            cursor_x.get(),
            g.x + g.width * 0.5,
            icon_f,
            amount,
            zoom_progress.get(),
          );
          let lift_scale = (amount / 38.0).clamp(0.0, 1.5);
          Style::new()
            .padding(0, btn_h)
            .radius(btn_radius)
            .scale(scale_now)
            .translate(
              shift,
              lift_weight * lift_amount * lift_scale - bounce.get() * bounce_height,
            )
            .origin(0.5, 1.0)
        })
        .pressed_style(move || {
          Style::new()
            .scale(0.9)
            .background(overlay().with_alpha(0.65))
            .transition(click_t)
        })
        .on_press(move |_| {
          press_x.set(
            pointer
              .get_untracked()
              .map(|p| sensor_rect.get_untracked().x + p.x),
          );
        })
        .on_drag({
          let drag_this_id = id.clone();
          let slots = Rc::clone(&slot_geoms);
          move |_cx, drag| match drag.phase {
            DragPhase::Start => {
              let pinned_now = config::pinned();
              if !pinned_now.iter().any(|pinned| pinned == &drag_this_id) {
                return;
              }
              let loaded = {
                let slots = slots.borrow();
                loaded_pinned(&slots, &pinned_now)
              };
              if loaded.len() < 2 {
                return;
              }
              let start_x = press_x
                .get_untracked()
                .or_else(|| {
                  pointer
                    .get_untracked()
                    .map(|p| sensor_rect.get_untracked().x + p.x)
                })
                .unwrap_or_else(|| {
                  let g = geom.get_untracked();
                  g.x + g.width * 0.5
                });
              drag_gesture.set(true);
              drag_id.set(Some(drag_this_id.clone()));
              drag_target_x.set(start_x);
              overlay_x.jump();
              settle_timer.stop();
              press_x.set(None);
            }
            DragPhase::Move => {
              if drag_id.get_untracked().as_deref() != Some(drag_this_id.as_str()) {
                return;
              }
              let Some(raw_x) = pointer
                .get_untracked()
                .map(|p| sensor_rect.get_untracked().x + p.x)
              else {
                return;
              };
              let pinned_now = config::pinned();
              let (loaded, centers) = {
                let slots = slots.borrow();
                let loaded = loaded_pinned(&slots, &pinned_now);
                let centers = slot_centers(&slots, &loaded);
                (loaded, centers)
              };
              if loaded.len() < 2 || centers.len() < loaded.len() {
                return;
              }
              let target_x = raw_x.clamp(centers[0], centers[centers.len() - 1]);
              drag_target_x.set(target_x);
              overlay_x.jump();
              let target = centers
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                  (*a - target_x)
                    .abs()
                    .partial_cmp(&(*b - target_x).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(index, _)| index)
                .unwrap_or(0);
              if let Some(from) = loaded.iter().position(|pinned| pinned == &drag_this_id)
                && target != from
                && target < loaded.len()
              {
                let mut order = loaded;
                let moved = order.remove(from);
                order.insert(target, moved);
                config::reorder_pinned(&order);
              }
            }
            DragPhase::End => {
              if drag_id.get_untracked().as_deref() != Some(drag_this_id.as_str()) {
                return;
              }
              drag_gesture.set(false);
              let pinned_now = config::pinned();
              let slot_x = {
                let slots = slots.borrow();
                let loaded = loaded_pinned(&slots, &pinned_now);
                let centers = slot_centers(&slots, &loaded);
                let target = drag_target_x.get_untracked();
                centers
                  .into_iter()
                  .min_by(|a, b| {
                    (*a - target)
                      .abs()
                      .partial_cmp(&(*b - target).abs())
                      .unwrap_or(std::cmp::Ordering::Equal)
                  })
                  .unwrap_or(target)
              };
              drag_target_x.set(slot_x);
              settle_timer.restart();
              press_x.set(None);
            }
          }
        })
        .on_right_click(move |cx| dock_item_menu(cx, &menu_entry, &menu_ident, toplevels))
        .on_click(move |cx| {
          let matching: Vec<Toplevel> = toplevels
            .list()
            .get()
            .into_iter()
            .filter(|t| click_ident.matches_window(t))
            .collect();
          if matching.is_empty() {
            state::launch_entry(cx, &launch_entry);
            if bounce_ms > 0 {
              launched.set(true);
              bounce_timer.restart();
            }
          } else {
            // Focus the app's most recently used window, unminimizing it (and
            // any other minimized window of the same app) first.
            let recent = toplevels.recent().get();
            let target = recent
              .iter()
              .find_map(|rid| matching.iter().find(|t| t.id == *rid).map(|t| t.id))
              .or_else(|| {
                matching
                  .iter()
                  .find(|t| !t.minimized && !t.hidden)
                  .map(|t| t.id)
              })
              .or_else(|| matching.first().map(|t| t.id));
            for t in &matching {
              if t.minimized {
                toplevels.set_minimized(t.id, false);
              }
            }
            if let Some(id) = target {
              toplevels.activate(id);
            }
          }
        });
        let hide_id = id.clone();
        Stack::new()
          .geometry(geom)
          .style(move || {
            let hidden = drag_id.get().as_deref() == Some(hide_id.as_str());
            Style::new().opacity(if hidden { 0.0 } else { 1.0 })
          })
          .child(glow_layer)
          .child(button)
      },
    )
    .displaced(move_t)
    .exit(Duration::from_millis(move_ms as u64));

  // One overlay icon follows the pointer during a drag and settles into its
  // slot on release. Keeping this to a single widget means the other dock
  // items don't re-run reactive style work every drag frame.
  let icons_geom: Signal<Rect> = cx.signal(Rect::default());
  let overlay_cx = cx.clone();
  let overlay = Column::new()
    .align(Align::Center)
    .justify(Justify::Center)
    .padding(0, btn_h)
    .visible(move || drag_id.get().is_some())
    .style(move || {
      let g = icons_geom.get();
      let x = overlay_x.value().get();
      let gesture = drag_gesture.get();
      let amount = config::dock().zoom_amount.clamp(0.0, 80.0);
      let (scale_now, shift, lift_weight) = zoom_at(
        cursor_x.get(),
        x,
        icon_f,
        amount,
        zoom_progress.get(),
      );
      let lift_scale = (amount / 38.0).clamp(0.0, 1.5);
      let item_w = icon_f + 2.0 * btn_h as f32;
      Style::new()
        .left(x - g.x - item_w * 0.5)
        .top(0.0)
        .height(inner_h)
        .scale(if gesture { 1.05 } else { scale_now })
        .translate(
          if gesture { 0.0 } else { shift },
          if gesture {
            0.0
          } else {
            lift_weight * lift_amount * lift_scale
          },
        )
        .origin(0.5, 1.0)
        .z(20)
    })
    .child(
      Icon::new(move || {
        if let Some(id) = drag_id.get() {
          app_icon(&overlay_cx, &id, icon_size)
        } else {
          app_icon(&overlay_cx, "application-x-executable", icon_size)
        }
      })
      .fallback("application-x-executable-symbolic")
      .size(icon_size),
    );
  let icons_stack = Stack::new()
    .geometry(icons_geom)
    .child(icons)
    .child(overlay);

  let card = Row::new()
    .geometry(rect)
    .align(Align::Center)
    .gap(group_gap)
    .style(move || {
      let mut st = Style::new()
        .padding(m.card_pad_v, m.card_pad_h)
        .height(m.height)
        .opacity((1.0 - fade.get()).clamp(0.0, 1.0));
      if config::dock().concave {
        st = st.background(CLEAR).border(1.0, CLEAR);
      } else {
        st = st
          .background(shell_bg())
          .radius(m.radius)
          .border(1.0, bar_border())
          .shadow(SHADOW);
      }
      st
    })
    .child(
      Button::new(
        Icon::new(IconSource::File(
          "/usr/share/pixmaps/archlinux-logo.svg".into(),
        ))
        .size(side_icon)
        .tint(move || Some(WHITE)),
      )
      .accessible_name("Start")
      .style(move || {
        Style::new()
          .padding(side_pad, side_pad)
          .radius(side_radius)
          .transition(FADE)
      })
      .hover_style(move || Style::new().background(highlight_med()))
      .pressed_style(move || Style::new().scale(0.92))
      .on_right_click(|cx| menus::dock_menu(cx))
      .on_click(move |cx| state::toggle(cx, Panel::Launcher)),
    )
    .child(
      Row::new().style(move || {
        Style::new()
          .width(1.0)
          .height(sep_h)
          .background(highlight_med())
      }),
    )
    .child(icons_stack)
    .child(Row::new().style(move || {
      Style::new()
        .width(1.0)
        .height(sep_h)
        .background(highlight_med())
    }))
    .child(
      Button::new(icon("emblem-system-symbolic", side_icon, move || Some(text())))
        .accessible_name("Settings")
        .style(move || {
          Style::new()
            .padding(side_pad, side_pad)
            .radius(side_radius)
            .transition(FADE)
        })
        .hover_style(move || Style::new().background(highlight_med()))
        .pressed_style(move || Style::new().scale(0.92))
        .on_right_click(|cx| menus::dock_menu(cx))
        .on_click(move |cx| state::toggle(cx, Panel::Settings)),
    );

  Button::new(card)
    .accessible_name("Dock — right-click for settings")
    .cursor(CursorShape::Default)
    .style(move || Style::new())
    .on_right_click(|cx| menus::dock_menu(cx))
}
