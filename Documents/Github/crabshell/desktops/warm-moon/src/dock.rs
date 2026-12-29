//! The bottom dock: pinned apps as large icons with a Plank style zoom that
//! lifts and enlarges icons near the pointer. Dock size, gap, screen gap,
//! corner radius and animation timings follow Dock settings; its background
//! uses the shared Shell background (Theme > Background opacity).
//! Right-click opens the dock menu.

use crate::config;
use crate::menus;
use crate::panels;
use crate::state::{self, Panel};
use crate::theme::*;
use crabshell::prelude::*;
use std::time::Duration;

pub fn dock(cx: &Cx, output: &Output) -> PanelWindow {
  let rect = cx.signal(Rect::default());
  let sh = state::shell(cx);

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

  // Intelligent hide (Plank / warm-moon): hide when a window of the active
  // application overlaps the shown dock rectangle. The focused window's
  // app id is matched against every toplevel of that app on the same
  // workspace, using the compositor's toplevel rectangles.
  let info = cx.output_info(output.name());
  let toplevels = cx.toplevels().list();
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
    let list = toplevels.get();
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
  cx.effect(move || {
    let want_hide = overlaps.get() && !inside.get();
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
    Some(
      Region::rect(
        r.x.round() as i32,
        (r.y + dy).round() as i32,
        r.width.ceil() as u32,
        r.height.ceil() as u32,
      )
      .radius(radius()),
    )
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
      let card = Region::rect(x, y, w, h).radius(radius());
      let gap_top = (r.y + r.height).round() as i32;
      let gap_h = (wh - gap_top).max(0) as u32;
      Some(card.union(Region::rect(x, gap_top, w, gap_h)))
    } else {
      // While hidden only a thin bottom-edge strip under the dock reveals it.
      let strip_y = (r.y + r.height - 1.0).round() as i32;
      let strip_h = (wh - strip_y).max(1) as u32;
      Some(Region::rect(x, strip_y, w, strip_h))
    }
  };

  let entries = cx.desktop_entries();
  let apps_sig = entries.applications();
  let apps = cx.memo(move || {
    let pinned = config::pinned();
    apps_sig.with(|all| {
      let visible: Vec<DesktopEntry> = all
        .iter()
        .filter(|e| !e.no_display)
        .cloned()
        .collect();
      pinned
        .iter()
        .filter_map(|id| visible.iter().find(|e| &e.id == id).cloned())
        .collect::<Vec<_>>()
    })
  });
  let active_app = cx.memo(move || {
    toplevels
      .get()
      .into_iter()
      .find(|t| t.activated)
      .map(|t| t.app_id.to_lowercase())
  });
  let hover: Signal<Option<i64>> = cx.signal(None);

  let key = cx.memo(move || {
    format!(
      "{:?}|{:?}|{:?}|{}",
      config::dock(),
      config::palette(),
      config::pinned(),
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
          hover,
          apps,
          active_app,
          fade,
          inside,
          shown,
        )
      },
    );

  // Hover sensor: spans the dock's width and the whole window height down
  // to the screen edge; the card slides down inside it while hiding.
  let sensor = Button::new(area)
    .accessible_name("Dock")
    .cursor(CursorShape::Default)
    .hovered(inside)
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
      Row::new()
        .justify(Justify::Center)
        .align(Align::End)
        .child(sensor),
    )
}

#[allow(clippy::too_many_arguments)]
fn build_card(
  _cx: &Cx,
  rect: Signal<Rect>,
  hover: Signal<Option<i64>>,
  apps: Memo<Vec<DesktopEntry>>,
  active_app: Memo<Option<String>>,
  fade: ReadSignal<f32>,
  _inside: Signal<bool>,
  _shown: Signal<bool>,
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
  let click_scale = 0.9;
  let lift_amount = -12.0 * scale.clamp(0.7, 1.8);
  let bounce_height = 16.0 * scale.clamp(0.7, 1.8);
  let dot_h = (icon_f * 0.09).round().max(3.0);
  let dot_w = (icon_f * 0.22).round().max(8.0);
  let dot_gap = (icon_f * 0.04).round().max(1.0);
  let btn_v = ((m.btn_pad as f32) * 0.5).floor().max(1.0) as u32;
  // Icon padding scales down with the Gap setting (default 8) so Gap = 0
  // really puts icons edge to edge; at the default it is unchanged.
  let gap_scale = (m.gap as f32 / 8.0).clamp(0.0, 1.0);
  let btn_h = ((icon_f * 0.18) * gap_scale).round() as u32;
  let btn_radius = (icon_f * 0.32).round().max(6.0);
  let row_gap = m.gap;
  let group_gap = (m.gap / 2).clamp(0, 16);
  let sep_h = (icon_f * 0.77).round().max(12.0);
  let side_icon = (icon_f * 0.55).round().max(14.0) as u32;
  let side_pad = ((icon_f * 0.22) * gap_scale).round() as u32;
  let side_radius = (m.radius * 0.7).max(6.0);
  let _ = click_scale;

  let icons = Row::new()
    .align(Align::Center)
    .gap(row_gap)
    .children_keyed(
      move || apps.get(),
      |e: &DesktopEntry| e.id.clone(),
      move |cx, entry| {
        let id = entry.with_untracked(|e| e.id.clone());
        let name = entry.with_untracked(|e| e.name.clone());
        let entry_cx = cx.clone();
        let icon_id = id.clone();
        let index_for_pos = id.clone();
        let index = cx.memo(move || {
          apps.with(|all| all.iter().position(|e| e.id == index_for_pos).unwrap_or(0)) as i64
        });
        // This icon's own hover flag; the shared `hover` tracks the one
        // under the pointer, and every icon scales from its distance to it.
        let here = cx.signal(false);
        cx.effect(move || {
          if here.get() {
            hover.set(Some(index.get()));
          } else if hover.get_untracked() == Some(index.get_untracked()) {
            hover.set(None);
          }
        });
        let grow = cx.animate(
          move || {
            let i = index.get() as f32;
            let amount = config::dock().zoom_amount.clamp(0.0, 80.0) / 100.0;
            match hover.get() {
              Some(h) => {
                let dist = (h as f32 - i).abs();
                if dist >= 2.5 {
                  1.0
                } else {
                  let lift = (1.0 - dist / 2.5).max(0.0);
                  1.0 + amount * lift * lift
                }
              }
              None => 1.0,
            }
          },
          zoom_t,
        );
        let lift = cx.animate(
          move || {
            let i = index.get() as f32;
            // The rise is part of the zoom: at 0% zoom level icons stay put.
            let amount = config::dock().zoom_amount.clamp(0.0, 80.0);
            let lift_scale = (amount / 38.0).clamp(0.0, 1.5);
            match hover.get() {
              Some(h) => {
                let dist = (h as f32 - i).abs();
                if dist >= 2.5 {
                  0.0
                } else {
                  let d = (1.0 - dist / 2.5).max(0.0);
                  lift_amount * d * d * lift_scale
                }
              }
              None => 0.0,
            }
          },
          zoom_t,
        );
        // Launch bounce.
        let launched = cx.signal(false);
        let bounce = cx.animate(
          move || if launched.get() { 1.0 } else { 0.0 },
          bounce_t,
        );
        let bounce_timer = cx
          .after(Duration::from_millis((bounce_ms / 2).max(1) as u64), move || {
            launched.set(false);
          })
          .stopped();
        // Focused-application glow.
        let id_lower = id.to_lowercase();
        let id_stem = id_lower.trim_end_matches(".desktop").to_owned();
        let focused = move || {
          active_app.get().is_some_and(|a| {
            let a = a.trim_end_matches(".desktop");
            a == id_lower || a == id_stem
          })
        };
        let launch_id = id.clone();
        Button::new(
          Column::new()
            .align(Align::Center)
            .gap(dot_gap.round() as u32)
            .child(
              Icon::new(move || app_icon(&entry_cx, &icon_id, icon_size))
              .fallback("application-x-executable-symbolic")
              .size(icon_size),
            )
            .child(Row::new().style(move || {
              Style::new()
                .width(dot_w)
                .height(dot_h)
                .radius(dot_h / 2.0)
                .background(active())
                .opacity(if focused() { 1.0 } else { 0.0 })
                .shadow(Shadow::new(0.0, 0.0, 8.0, active().with_alpha(0.55)))
                .transition(glow_t)
            })),
        )
        .accessible_name(name)
        .hovered(here)
        .style(move || {
          Style::new()
            .padding(btn_v, btn_h)
            .radius(btn_radius)
            .scale(grow.get())
            .translate(0.0, lift.get() - bounce.get() * bounce_height)
            .origin(0.5, 1.0)
            .transition_for(Property::Transform, zoom_t)
        })
        .pressed_style(move || {
          Style::new()
            .scale(0.9)
            .background(overlay().with_alpha(0.65))
            .transition(click_t)
        })
        .on_right_click(|cx| menus::dock_menu(cx))
        .on_click(move |cx| {
          cx.desktop_entries().launch(&launch_id);
          if bounce_ms > 0 {
            launched.set(true);
            bounce_timer.restart();
          }
        })
      },
    )
    .displaced(move_t)
    .exit(Duration::from_millis(move_ms as u64));

  let card = Row::new()
    .geometry(rect)
    .align(Align::Center)
    .gap(group_gap)
    .style(move || {
      Style::new()
        .background(shell_bg())
        .radius(m.radius)
        .border(1.0, bar_border())
        .shadow(SHADOW)
        .padding(m.card_pad_v, m.card_pad_h)
        .height(m.height)
        .opacity((1.0 - fade.get()).clamp(0.0, 1.0))
    })
    .child(
      Button::new(icon("view-app-grid-symbolic", side_icon, move || Some(accent())))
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
    .child(icons)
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
