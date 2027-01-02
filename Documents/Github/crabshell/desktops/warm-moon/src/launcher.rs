//! The Windows 11 style Start menu: a centred acrylic card above the dock,
//! with a search bar, a grid of pinned apps, recommended apps and a footer
//! with the user and power/settings buttons.

use crate::state::{self, Panel};
use crate::theme::*;
use crate::{config, menus, panels};
use crabshell::prelude::*;

const WIDTH: f32 = 520.0;
const TILE_WIDTH: f32 = 92.0;
const TILE_HEIGHT: f32 = 86.0;
const APP_ICON: u32 = 40;
const EDIT_W: f32 = WIDTH - 60.0;
const EDIT_H: f32 = 236.0;
const GRID_COLUMNS: usize = 5;
const GRID_GAP: f32 = 4.0;

/// Visible accent ring and tint for keyboard focus/selection in the launcher.
fn selected_style() -> Style {
  Style::new()
    .background(accent().with_alpha(0.22))
    .border(1.5, accent())
}

fn desktop_icon(cx: &Cx, id: &str) -> IconSource {
  app_icon(cx, id, APP_ICON)
}

fn info_field(label: &'static str, value: impl IntoProp<String>) -> Column {
  Column::new()
    .gap(2)
    .child(
      Text::new(label).style(move || Style::new().font(medium(11.5)).color(muted())),
    )
    .child(
      Text::new(value)
        .max_lines(2)
        .elide(Elide::End)
        .style(move || Style::new().font(mono(12.5)).color(text()).max_width(EDIT_W - 32.0)),
    )
}

/// Right-click menu anchored at the pointer, using the shell's blurred
/// context-menu popup.
fn open_app_menu(
  cx: &Cx,
  entry: DesktopEntry,
  anchor: Rect,
  edit_app: Signal<Option<DesktopEntry>>,
) {
  let pinned = config::launcher_pinned().iter().any(|id| id == &entry.id);
  let open_entry = entry.clone();
  let pin_id = entry.id.clone();
  let edit_entry = entry.clone();
  let folder = entry
    .path
    .parent()
    .unwrap_or(&entry.path)
    .to_string_lossy()
    .into_owned();
  menus::open_items_at(
    cx,
    vec![
      menus::Item::Action {
        label: "Open".into(),
        action: Box::new(move |cx| {
          state::launch_entry(cx, &open_entry);
          state::shell(cx).only(Panel::Launcher, false);
        }),
      },
      menus::Item::Action {
        label: if pinned {
          "Unpin".into()
        } else {
          "Pin".into()
        },
        action: Box::new(move |_cx| {
          if pinned {
            config::unpin_launcher(&pin_id);
          } else {
            config::pin_launcher(&pin_id);
          }
        }),
      },
      menus::Item::Action {
        label: "Edit".into(),
        action: Box::new(move |_cx| {
          edit_app.set(Some(edit_entry.clone()));
        }),
      },
      menus::Item::Action {
        label: "Show in folder".into(),
        action: Box::new(move |cx| {
          let cajonera = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .map(|home| home.join(".local/bin/cajonera"))
            .unwrap_or_else(|| {
              std::path::PathBuf::from("/home/miketeok/.local/bin/cajonera")
            });
          cx.exec_detached(vec![cajonera.to_string_lossy().into_owned(), folder.clone()]);
          state::shell(cx).only(Panel::Launcher, false);
        }),
      },
    ],
    Edge::Top | Edge::Left,
    Edge::Bottom | Edge::Right,
    anchor,
  );
}

/// An app tile in the grid: icon over a centred elided name.
fn app_tile(
  cx: &Cx,
  entry: DesktopEntry,
  show_all: Signal<bool>,
  edit_app: Signal<Option<DesktopEntry>>,
  grid_active: Signal<bool>,
  grid_picked: Signal<Option<usize>>,
  search_focus: Signal<bool>,
  grid_apps: Memo<Vec<DesktopEntry>>,
) -> Stack {
  let id = entry.id.clone();
  let name = entry.name.clone();
  let icon_cx = cx.clone();
  let query_id = id.clone();
  let pin_id = id.clone();
  let menu_entry = entry.clone();
  let launch_entry = entry;
  let tile_geom: Signal<Rect> = cx.signal(Rect::default());
  let pointer: Signal<Option<Point>> = cx.signal(None);
  let index_id = id.clone();
  let tile_index = cx.memo(move || {
    grid_apps.with(|apps| apps.iter().position(|e| e.id == index_id))
  });
  let tile_focus = cx.memo(move || {
    tile_index
      .get()
      .is_some_and(|index| grid_active.get() && grid_picked.get() == Some(index))
  });
  let button = Button::new(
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
          .style(move || Style::new().font(sans(12.5)).color(text()).max_width(TILE_WIDTH - 12.0)),
      ),
  )
  .geometry(tile_geom)
  .pointer_position(pointer)
  .accessible_name(id)
  .focus(move || tile_focus.get())
  .style(
    move || Style::new()
      .width(TILE_WIDTH)
      .height(TILE_HEIGHT)
      .padding(8, 4)
      .radius(8.0)
      .transition(FADE),
  )
  .hover_style(move || Style::new().background(highlight_med()))
  .focus_style(move || selected_style())
  .pressed_style(move || Style::new().scale(0.96))
  .on_key(move |_cx, event| {
    if matches!(
      &event.key,
      Key::Left | Key::Right | Key::Up | Key::Down
    ) && let Some(index) = tile_index.get()
    {
      grid_picked.set(Some(index));
      grid_active.set(true);
      search_focus.set(false);
    }
    false
  })
  .on_right_click(move |cx| {
    let g = tile_geom.get_untracked();
    let p = pointer
      .get_untracked()
      .unwrap_or(Point::new(TILE_WIDTH * 0.5, 43.0));
    let anchor = Rect {
      x: g.x + p.x,
      y: g.y + p.y,
      width: 1.0,
      height: 1.0,
    };
    open_app_menu(cx, menu_entry.clone(), anchor, edit_app);
  })
  .on_click(move |cx| {
    state::launch_entry(cx, &launch_entry);
    state::shell(cx).only(Panel::Launcher, false);
  });
  let bookmark = icon("bookmark-add-symbolic", 12, move || Some(accent()))
    .style(move || Style::new().left(TILE_WIDTH - 17.0).top(3.0).z(10))
    .visible(move || {
      show_all.get()
        && config::launcher_pinned()
          .iter()
          .any(|id| id == &pin_id)
    });
  Stack::new().child(button).child(bookmark)
}

pub fn panel(cx: &Cx, output: &Output, open: Signal<bool>) -> PanelWindow {
  let rect = cx.signal(Rect::default());
  let sh = state::shell(cx);
  let entries = cx.desktop_entries();
  let apps_sig = entries.applications();
  let query = sh.query;
  let picked = cx.signal(0_usize);
  let grid_picked: Signal<Option<usize>> = cx.signal(None);
  let grid_active = cx.signal(false);
  let search_focus = cx.signal(false);
  let show_all = cx.signal(false);
  let edit_app: Signal<Option<DesktopEntry>> = cx.signal(None);

  // Every app the launcher can show.
  let all_apps = cx.memo(move || {
    apps_sig.with(|all| {
      all.iter()
        .filter(|e| !e.no_display)
        .cloned()
        .collect::<Vec<_>>()
    })
  });
  // Launcher favorites, in favorite order (separate from dock pins).
  let pinned_apps = cx.memo(move || {
    let pinned = config::launcher_pinned();
    let all = all_apps.get();
    pinned
      .iter()
      .filter_map(|id| all.iter().find(|e| &e.id == id).cloned())
      .collect::<Vec<_>>()
  });
  let grid_apps = cx.memo(move || {
    if show_all.get() {
      all_apps.get()
    } else {
      pinned_apps.get()
    }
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
    if open.get() {
      search_focus.set(true);
    } else {
      untrack(|| {
        query.set(String::new());
        show_all.set(false);
        edit_app.set(None);
        grid_picked.set(None);
        grid_active.set(false);
        search_focus.set(false);
      });
    }
  });

  let searching = move || !query.with(String::is_empty);

  // Launches the selected search result and closes the launcher.
  fn accept(cx: &Cx, results: Memo<Vec<DesktopEntry>>, picked: Signal<usize>, open: Signal<bool>) {
    if let Some(entry) = results.with_untracked(|r| r.get(picked.get_untracked()).cloned()) {
      state::launch_entry(cx, &entry);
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
      let menu_entry = entry.with_untracked(|e| e.clone());
      let favorite_id = icon_id.clone();
      let index_id = icon_id.clone();
      let row_index = cx.memo(move || {
        results.with(|rows| rows.iter().position(|e| e.id == index_id))
      });
      let row_geom: Signal<Rect> = cx.signal(Rect::default());
      let pointer: Signal<Option<Point>> = cx.signal(None);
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
          )
          .child(
            icon("bookmark-add-symbolic", 12, move || Some(accent()))
              .visible(move || {
                config::launcher_pinned()
                  .iter()
                  .any(|id| id == &favorite_id)
              }),
          ),
      )
      .geometry(row_geom)
      .pointer_position(pointer)
      .style(move || Style::new().height(48.0).padding(0, 10).radius(8.0).transition(FADE))
      .hover_style(move || Style::new().background(highlight_med()))
      .focus_style(move || selected_style())
      .on_key(move |_cx, event| {
        if matches!(&event.key, Key::Down | Key::Up)
          && let Some(index) = row_index.get()
        {
          picked.set(index);
        }
        false
      })
      .on_right_click(move |cx| {
        let g = row_geom.get_untracked();
        let p = pointer
          .get_untracked()
          .unwrap_or(Point::new(WIDTH * 0.5, 24.0));
        let anchor = Rect {
          x: g.x + p.x,
          y: g.y + p.y,
          width: 1.0,
          height: 1.0,
        };
        open_app_menu(cx, menu_entry.clone(), anchor, edit_app);
      })
      .on_click(move |cx| {
        let e = entry.get_untracked();
        state::launch_entry(cx, &e);
        sh.only(Panel::Launcher, false);
      })
    },
  )
  .row_height(48)
  .height(move || results.with(|r| r.len().clamp(1, 6) * 48) as u32)
  .current(move || search_focus.get().then_some(picked.get()))
  .highlight(move || Some(selected_style().radius(8.0)))
  .visible(searching);

  // Pinned apps, or every app after pressing Show all.
  let grid = Grid::new()
    .columns(GRID_COLUMNS as u32)
    .gap(GRID_GAP as u32);
  let grid = grid.children_keyed(
    move || grid_apps.get(),
    |e: &DesktopEntry| e.id.clone(),
    move |cx, entry| {
      let entry_value = entry.with_untracked(|e| e.clone());
      app_tile(
        cx,
        entry_value,
        show_all,
        edit_app,
        grid_active,
        grid_picked,
        search_focus,
        grid_apps,
      )
    },
  );
  let grid_height = move || {
    let rows = grid_apps.with(Vec::len).div_ceil(GRID_COLUMNS).clamp(1, 4) as u32;
    (rows as f32 * TILE_HEIGHT + rows.saturating_sub(1) as f32 * GRID_GAP) as f32
  };
  let grid_view = ScrollView::new(grid)
    .ensure_visible(move || {
      if !grid_active.get() {
        return None;
      }
      let index = grid_picked.get()?;
      let col = (index % GRID_COLUMNS) as f32;
      let row = (index / GRID_COLUMNS) as f32;
      Some(Rect {
        x: col * (TILE_WIDTH + GRID_GAP),
        y: row * (TILE_HEIGHT + GRID_GAP),
        width: TILE_WIDTH,
        height: TILE_HEIGHT,
      })
    })
    .scroll_transition(FADE)
    .style(move || Style::new().width(WIDTH - 36.0).height(grid_height()));
  let header = Row::new()
    .align(Align::Center)
    .justify(Justify::SpaceBetween)
    .style(move || Style::new().width(WIDTH - 36.0))
    .child(
      Text::new(move || {
        if show_all.get() {
          "All apps".to_owned()
        } else {
          "Pinned".to_owned()
        }
      })
      .style(move || Style::new().font(medium(14.0)).color(text()).padding(0, 0)),
    )
    .child(
      Button::new(
        Text::new(move || {
          if show_all.get() {
            "Show pinned".to_owned()
          } else {
            "Show all".to_owned()
          }
        })
        .style(move || Style::new().font(sans(12.0)).color(muted())),
      )
      .style(move || Style::new().padding(4, 8).radius(6.0).transition(FADE))
      .hover_style(move || Style::new().background(highlight_med()))
      .focus_style(move || selected_style())
      .pressed_style(move || Style::new().scale(0.96))
      .on_click(move |_| {
        grid_active.set(false);
        grid_picked.set(None);
        show_all.update(|value| *value = !*value);
      }),
    );
  let pinned = Column::new()
    .gap(10)
    .style(move || Style::new().width(WIDTH - 36.0))
    .visible(move || !searching())
    .child(header)
    .child(grid_view);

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
        .focus(move || search_focus.get())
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
        .style(move || Style::new().padding(8, 8).radius(8.0).transition(FADE))
        .hover_style(move || Style::new().background(highlight_med()))
        .focus_style(move || selected_style())
        .on_click(move |cx| {
          state::shell(cx).only(Panel::Settings, true);
        }),
    )
    .child(
      Button::new(icon("system-shutdown-symbolic", 17, move || Some(text())))
        .accessible_name("Power")
        .style(move || Style::new().padding(8, 8).radius(8.0).transition(FADE))
        .hover_style(move || Style::new().background(highlight_med()))
        .focus_style(move || selected_style())
        .on_click(move |cx| {
          state::shell(cx).only(Panel::Session, true);
        }),
    );

  let edit_backdrop = Button::new(Stack::new())
    .visible(move || edit_app.get().is_some())
    .style(move || {
      let r = rect.get();
      Style::new()
        .left(0.0)
        .top(0.0)
        .width(r.width.max(0.0))
        .height(r.height.max(0.0))
        .background(base().with_alpha(0.45))
        .radius(18.0)
        .z(50)
    })
    .on_click(move |_| edit_app.set(None));
  let edit_icon_cx = cx.clone();
  let edit_name = move || {
    edit_app.with(|entry| entry.as_ref().map(|e| e.name.clone()).unwrap_or_default())
  };
  let edit_icon_value = move || {
    edit_app.with(|entry| {
      entry
        .as_ref()
        .map(|e| {
          if e.icon.trim().is_empty() {
            "(none)".to_owned()
          } else {
            e.icon.clone()
          }
        })
        .unwrap_or_default()
    })
  };
  let edit_command_value = move || {
    edit_app.with(|entry| {
      entry
        .as_ref()
        .map(|e| {
          if e.exec.trim().is_empty() {
            "(none)".to_owned()
          } else {
            e.exec.clone()
          }
        })
        .unwrap_or_default()
    })
  };
  let edit_modal = Column::new()
    .visible(move || edit_app.get().is_some())
    .gap(10)
    .style(move || {
      let r = rect.get();
      Style::new()
        .left(((r.width - EDIT_W) * 0.5).max(0.0))
        .top(((r.height - EDIT_H) * 0.5).max(0.0))
        .width(EDIT_W)
        .height(EDIT_H)
        .padding(16, 16)
        .background(surface())
        .radius(12.0)
        .border(1.0, border().with_alpha(0.6))
        .color(text())
        .font(sans(13.0))
        .z(60)
    })
    .child(
      Row::new()
        .align(Align::Center)
        .gap(10)
        .child(
          Icon::new(move || {
            if let Some(entry) = edit_app.get() {
              app_icon(&edit_icon_cx, &entry.id, 28)
            } else {
              app_icon(&edit_icon_cx, "application-x-executable", 28)
            }
          })
          .fallback("application-x-executable-symbolic")
          .size(28),
        )
        .child(
          Text::new(edit_name)
            .elide(Elide::End)
            .style(move || Style::new().font(medium(14.0)).color(text())),
        ),
    )
    .child(info_field("Icon", edit_icon_value))
    .child(info_field("Command", edit_command_value))
    .child(Spacer::new())
    .child(
      Row::new().justify(Justify::End).child(
        Button::new(Text::new("Close").style(move || Style::new().font(sans(12.5)).color(text())))
          .style(move || Style::new().padding(5, 12).radius(6.0).background(highlight_med()).transition(FADE))
          .hover_style(move || Style::new().background(hover()))
          .focus_style(move || selected_style())
          .pressed_style(move || Style::new().scale(0.97))
          .on_click(move |_| edit_app.set(None)),
      ),
    );

  let card = Column::new()
    .geometry(rect)
    .style(move || panel_style().shadow(SHADOW).width(WIDTH).padding(18, 18))
    .gap(12)
    .child(search)
    .child(pinned)
    .child(list)
    .child(footer);
  let card_stack = Stack::new()
    .child(card)
    .child(edit_backdrop)
    .child(edit_modal);

  let panel = panels::base(output)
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
        .child(card_stack),
    )
    .on_key(move |cx, event| {
      // Typing while a button has the focus drops back into the search field
      // with the typed character, as a launcher should.
      if !event.modifiers.ctrl
        && !event.modifiers.alt
        && !event.modifiers.logo
        && !matches!(&event.key, Key::Character(' '))
        && let Some(text) = event.text.as_deref().filter(|text| !text.is_empty())
      {
        query.update(|q| q.push_str(text));
        search_focus.set(true);
        grid_active.set(false);
        grid_picked.set(None);
        return true;
      }

      if searching() {
        let count = results.with(Vec::len);
        match &event.key {
          Key::Down if count > 0 => {
            picked.update(|n| *n = (*n + 1) % count);
            grid_active.set(false);
            search_focus.set(true);
            return true;
          }
          Key::Up if count > 0 => {
            picked.update(|n| *n = (*n + count - 1) % count);
            grid_active.set(false);
            search_focus.set(true);
            return true;
          }
          Key::Enter if search_focus.get() => {
            accept(cx, results, picked, accept_open);
            return true;
          }
          Key::Tab => {
            grid_active.set(false);
            search_focus.set(false);
          }
          _ => {}
        }
        return false;
      }

      match &event.key {
        Key::Down | Key::Up | Key::Left | Key::Right => {
          let count = grid_apps.with(Vec::len);
          if count == 0 {
            return false;
          }
          let current = grid_picked.get();
          let next = match (&event.key, current) {
            (Key::Down, None) => 0,
            (Key::Right, None) => 0,
            (Key::Up, None) => count - 1,
            (Key::Left, None) => count - 1,
            (Key::Down, Some(i)) => {
              let next = i + GRID_COLUMNS;
              if next < count { next } else { i }
            }
            (Key::Up, Some(i)) => i.saturating_sub(GRID_COLUMNS),
            (Key::Right, Some(i)) => {
              if i % GRID_COLUMNS + 1 < GRID_COLUMNS && i + 1 < count {
                i + 1
              } else {
                i
              }
            }
            (Key::Left, Some(i)) => {
              if i % GRID_COLUMNS > 0 { i - 1 } else { i }
            }
            _ => current.unwrap_or(0),
          };
          grid_picked.set(Some(next));
          grid_active.set(true);
          search_focus.set(false);
          return true;
        }
        Key::Tab => {
          grid_active.set(false);
          grid_picked.set(None);
          search_focus.set(false);
        }
        _ => {}
      }
      false
    });
  // Use the popover's click-catcher instead of Hyprland's focus grab so an
  // xdg_popup context menu can open from the launcher without clearing it.
  panel.focus_grab(cx.signal(false))
}
