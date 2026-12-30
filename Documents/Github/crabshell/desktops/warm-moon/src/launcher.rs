//! The Windows 11 style Start menu: a centred acrylic card above the dock,
//! with a search bar, a grid of pinned apps, recommended apps and a footer
//! with the user and power/settings buttons.

use crate::state::{self, Panel};
use crate::theme::*;
use crate::panels;
use crabshell::prelude::*;

const WIDTH: f32 = 640.0;
const APP_ICON: u32 = 40;

fn desktop_icon(cx: &Cx, id: &str) -> IconSource {
  app_icon(cx, id, APP_ICON)
}

/// A pinned app tile in the grid: icon over a centred elided name.
fn app_tile(cx: &Cx, id: String, name: String) -> Button {
  let icon_cx = cx.clone();
  let launch_id = id.clone();
  let query_id = id.clone();
  Button::new(
    Column::new()
      .align(Align::Center)
      .gap(6)
      .child(
        Icon::new(move || desktop_icon(&icon_cx, &query_id))
          .fallback("application-x-executable-symbolic")
          .size(APP_ICON),
      )
      .child(
        Text::new(name)
          .elide(Elide::End)
          .style(move || Style::new().font(sans(12.5)).color(text()).max_width(86.0)),
      ),
  )
  .accessible_name(id.clone())
  .style(
    move || Style::new()
      .width(100.0)
      .height(86.0)
      .padding(8, 4)
      .radius(8.0),
  )
  .hover_style(move || Style::new().background(highlight_med()))
  .pressed_style(move || Style::new().scale(0.96))
  .on_click(move |cx| {
    cx.desktop_entries().launch(&launch_id);
    state::shell(cx).only(Panel::Launcher, false);
  })
}

pub fn panel(cx: &Cx, output: &Output, open: Signal<bool>) -> PanelWindow {
  let rect = cx.signal(Rect::default());
  let sh = state::shell(cx);
  let entries = cx.desktop_entries();
  let apps_sig = entries.applications();
  let query = sh.query;
  let picked = cx.signal(0_usize);

  // All visible apps for the pinned grid.
  let all_apps = cx.memo(move || {
    apps_sig.with(|all| {
      all.iter()
        .filter(|e| !e.no_display)
        .cloned()
        .collect::<Vec<_>>()
    })
  });
  // Search results for the current query.
  let results = cx.memo({
    let entries = entries.clone();
    move || entries.search(&query.get())
  });
  cx.effect(move || {
    results.with(|_| ());
    picked.set(0);
  });
  cx.effect(move || {
    if !open.get() {
      untrack(|| query.set(String::new()));
    }
  });

  let searching = move || !query.with(String::is_empty);

  // Launches the selected search result and closes the launcher.
  fn accept(cx: &Cx, results: Memo<Vec<DesktopEntry>>, picked: Signal<usize>, open: Signal<bool>) {
    if let Some(entry) = results.with_untracked(|r| r.get(picked.get_untracked()).cloned()) {
      cx.desktop_entries().launch(&entry.id);
    }
    open.set(false);
  }
  let accept_open = open;
  let entries_for_accept = entries.clone();
  let _ = entries_for_accept;

  let list = ListView::new(
    move || results.get(),
    |e: &DesktopEntry| e.id.clone(),
    move |cx, entry| {
      let entry_cx = cx.clone();
      let icon_id = entry.with_untracked(|e| e.id.clone());
      Button::new(
        Row::new()
          .align(Align::Center)
          .gap(12)
          .style(move || Style::new().width(WIDTH - 48.0))
          .child(
            Icon::new(move || desktop_icon(&entry_cx, &icon_id))
              .fallback("application-x-executable-symbolic")
              .size(28),
          )
          .child(
            Column::new()
              .gap(1)
              .style(move || Style::new().grow(1.0).shrink(1.0))
              .child(
                Text::new(move || entry.with(|e| e.name.clone()))
                  .elide(Elide::End)
                  .style(move || Style::new().font(sans(14.0)).color(text())),
              )
              .child(
                Text::new(move || entry.with(|e| e.comment.clone()))
                  .elide(Elide::End)
                  .style(move || Style::new().font(sans(11.5)).color(muted())),
              ),
          ),
      )
      .style(move || Style::new().height(48.0).padding(0, 10).radius(8.0))
      .hover_style(move || Style::new().background(highlight_med()))
      .on_click(move |cx| {
        let e = entry.get_untracked();
        cx.desktop_entries().launch(&e.id);
        sh.only(Panel::Launcher, false);
      })
    },
  )
  .row_height(48)
  .height(move || results.with(|r| r.len().clamp(1, 6) * 48) as u32)
  .current(move || Some(picked.get()))
  .highlight(move || Some(Style::new().background(highlight_med()).radius(8.0)))
  .visible(searching);

  // The pinned grid.
  let grid = Grid::new().columns(5).gap(4);
  let grid = grid.children_keyed(
    move || all_apps.get(),
    |e: &DesktopEntry| e.id.clone(),
    move |cx, entry| {
      let id = entry.with_untracked(|e| e.id.clone());
      let name = entry.with_untracked(|e| e.name.clone());
      app_tile(cx, id, name)
    },
  );
  let pinned = Column::new()
    .gap(10)
    .style(move || Style::new().width(WIDTH - 36.0))
    .visible(move || !searching())
    .child(
      Text::new("Pinned")
        .style(move || Style::new().font(medium(14.0)).color(text()).padding(0, 0)),
    )
    .child(ScrollView::new(grid).style(move || Style::new().width(WIDTH - 36.0).height(390.0)));

  // Search field, like the rounded Windows 11 search box.
  let search = Row::new()
    .align(Align::Center)
    .gap(10)
    .padding(0, 14)
    .style(
      move || Style::new()
        .width(WIDTH - 36.0)
        .height(38.0)
        .radius(19.0)
        .background(surface())
        .border(1.0, highlight_med()),
    )
    .child(icon("system-search-symbolic", 16, move || Some(muted())))
    .child(
      TextInput::new(query)
        .placeholder("Search for apps, settings, and documents")
        .focus(true)
        .on_accept(move |cx, _| accept(cx, results, picked, accept_open))
        .style(move || Style::new().grow(1.0).font(sans(13.5)).color(text())),
    );

  // Footer: user avatar/name, and power/settings buttons on the right.
  let username = state::user();
  let initial = username
    .chars()
    .next()
    .map(|c| c.to_uppercase().to_string())
    .unwrap_or_else(|| "?".into());
  let footer = Row::new()
    .align(Align::Center)
    .gap(8)
    .style(move || Style::new().width(WIDTH - 36.0).height(48.0).padding(0, 6))
    .child(
      Row::new()
        .align(Align::Center)
        .gap(10)
        .child(
          Stack::new()
            .style(
              move || Style::new()
                .width(30.0)
                .height(30.0)
                .radius(15.0)
                .background(accent())
                .align_self(Align::Center)
                .justify_self(Align::Center),
            )
            .child(
              Text::new(initial)
                .style(move || Style::new().font(medium(14.0)).color(on_accent()).align_self(Align::Center).justify_self(Align::Center)),
            ),
        )
        .child(Text::new(username).style(move || Style::new().font(sans(13.0)).color(text()))),
    )
    .child(Spacer::new())
    .child(
      Button::new(icon("emblem-system-symbolic", 17, move || Some(text())))
        .accessible_name("Settings")
        .style(move || Style::new().padding(8, 8).radius(8.0))
        .hover_style(move || Style::new().background(highlight_med()))
        .on_click(move |cx| {
          state::shell(cx).only(Panel::Settings, true);
        }),
    )
    .child(
      Button::new(icon("system-shutdown-symbolic", 17, move || Some(text())))
        .accessible_name("Power")
        .style(move || Style::new().padding(8, 8).radius(8.0))
        .hover_style(move || Style::new().background(highlight_med()))
        .on_click(move |cx| {
          state::shell(cx).only(Panel::Session, true);
        }),
    );

  let card = Column::new()
    .geometry(rect)
    .style(move || panel_style().shadow(SHADOW).width(WIDTH).padding(18, 18))
    .gap(12)
    .child(search)
    .child(pinned)
    .child(list)
    .child(footer);

  panels::base(output)
    .anchors(Edge::Bottom | Edge::Left | Edge::Right)
    .margins(Margins::new(0, 0, 0, 0))
    .blur(panels::sliding_region(
      cx,
      open,
      rect,
      panels::Slide::Bottom,
      panels::CONTROL_RISE,
      18.0,
      panels::bottom() as f32,
    ))
    .mask(panels::sliding_region(
      cx,
      open,
      rect,
      panels::Slide::Bottom,
      panels::CONTROL_RISE,
      18.0,
      panels::bottom() as f32,
    ))
    .child(
      Row::new()
        .justify(Justify::Center)
        .align(Align::End)
        .style(
          move || Style::new()
            .padding_top(panels::PAD_TOP)
            .padding_bottom(panels::bottom() as u32)
            .padding_left(panels::PAD_SIDE)
            .padding_right(panels::PAD_SIDE),
        )
        .child(card),
    )
    .on_key(move |cx, event| {
      let count = results.with(Vec::len);
      if searching() {
        match event.key {
          Key::Down if count > 0 => picked.update(|n| *n = (*n + 1) % count),
          Key::Up if count > 0 => picked.update(|n| *n = (*n + count - 1) % count),
          Key::Enter => {
            accept(cx, results, picked, accept_open);
            return true;
          }
          _ => {}
        }
      }
      false
    })
}
