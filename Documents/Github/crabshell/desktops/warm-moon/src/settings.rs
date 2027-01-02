//! Warm Moon Settings: a sidebar shell with Dock (Applications, Appearance,
//! Animation), Bar (Layout), Shell (Theme, Icons, Wallpaper) pages, and a
//! footer with Restart Dock and Close. Every change applies live and is
//! saved in `~/.local/state/warm-moon/state.json`.

use crate::config::{
  self, BarPrefs, BarPreset, DockPreset, NotificationCorner, PaletteKey, ThemePreset,
};
use crate::panels;
use crate::state::{self, Panel, DEFAULT_WALL};
use crate::theme::*;
use crabshell::prelude::*;
use std::path::PathBuf;

const CARD_W: f32 = 876.0;
const SIDEBAR_W: f32 = 188.0;
const CONTENT_W: f32 = 620.0;
const ROW_W: f32 = CONTENT_W - 14.0;
const BODY_H: f32 = 600.0;
const SCROLL_H: f32 = 542.0;
const THUMB_W: u32 = 126;
const THUMB_H: u32 = 72;

const NAV: [(&str, &[(&str, &str)]); 3] = [
  (
    "Dock",
    &[
      ("Applications", "view-app-grid-symbolic"),
      ("Appearance", "preferences-desktop-appearance-symbolic"),
      ("Animation", "preferences-system-time-symbolic"),
    ],
  ),
  ("Bar", &[("Layout", "view-fullscreen-symbolic")]),
  (
    "Shell",
    &[
      ("Theme", "applications-graphics-symbolic"),
      ("Icons", "view-grid-symbolic"),
      ("Cursor", "input-mouse-symbolic"),
      ("Wallpaper", "preferences-desktop-wallpaper-symbolic"),
      ("Notifications", "preferences-system-notifications-symbolic"),
    ],
  ),
];

const PAGE_TITLES: [(&str, &str); 9] = [
  ("Applications", "Choose which applications are pinned to the dock"),
  ("Appearance", "Dock size, spacing and corners"),
  ("Animation", "Interaction, motion and auto-hide timings"),
  ("Layout", "Bar style, size, spacing and reserved screen space"),
  ("Theme", "Palette presets, background opacity and individual colours"),
  ("Icons", "Choose the icon theme used by Warm Moon and desktop apps"),
  ("Cursor", "Choose the pointer cursor theme and size"),
  ("Wallpaper", "Choose a wallpaper for every monitor, lock and login screen"),
  ("Notifications", "Popup corner, bounce animation and preview"),
];

fn page_index(section: usize, item: usize) -> usize {
  match section {
    0 => item,
    1 => 3,
    _ => 4 + item,
  }
}

pub fn panel(cx: &Cx, output: &Output, open: Signal<bool>) -> PanelWindow {
  let rect = cx.signal(Rect::default());
  let sh = state::shell(cx);
  let tab = sh.settings_tab;

  let sidebar = build_sidebar(cx, tab);

  let content = Column::new()
    .style(move || Style::new().width(CONTENT_W).height(BODY_H))
    .gap(10)
    .child(
      Column::new()
        .gap(2)
        .style(move || Style::new().width(CONTENT_W).height(48.0))
        .child(
          Text::new(move || PAGE_TITLES[tab.get().min(8)].0.to_owned())
            .style(move || Style::new().font(medium(19.0)).color(text())),
        )
        .child(
          Text::new(move || PAGE_TITLES[tab.get().min(8)].1.to_owned())
            .elide(Elide::End)
            .style(move || Style::new().font(sans(12.0)).color(muted())),
        ),
    )
    .child(
      Stack::new()
        .style(move || Style::new().width(CONTENT_W).height(SCROLL_H))
        .children_keyed(
          move || vec![tab.get().min(8)],
          |t: &usize| *t,
          move |cx, t: Memo<usize>| {
            let index = t.get();
            ScrollView::new(build_page(cx, index))
              .style(move || Style::new().width(CONTENT_W).height(SCROLL_H))
          },
        ),
    );

  let card = Row::new()
    .geometry(rect)
    .align(Align::Start)
    .gap(16)
    .style(move || {
      panel_style()
        .shadow(SHADOW)
        .width(CARD_W)
        .padding(16, 16)
    })
    .child(sidebar)
    .child(Row::new().style(move || Style::new().width(1.0).height(BODY_H).background(border().with_alpha(0.25))))
    .child(content);

  panels::top_center_blur(cx, open, output, card, rect, 18.0)
}

// ------------------------------------------------------------------- sidebar

fn build_sidebar(cx: &Cx, tab: Signal<usize>) -> Column {
  let sh = state::shell(cx);
  let mut col = Column::new()
    .gap(2)
    .style(move || Style::new().width(SIDEBAR_W).height(BODY_H));
  col = col.child(
    Row::new()
      .align(Align::Center)
      .gap(9)
      .style(move || Style::new().padding(4, 8).height(44.0))
      .child(icon("preferences-system-symbolic", 20, move || Some(accent())))
      .child(
        Column::new()
          .gap(0)
          .child(Text::new("Settings").style(move || Style::new().font(medium(16.0)).color(text())))
          .child(Text::new("Warm Moon").style(move || Style::new().font(sans(11.0)).color(muted()))),
      ),
  );
  col = col.child(hairline());
  for (section, (title, pages)) in NAV.iter().enumerate() {
    col = col.child(
      Text::new(title.to_uppercase())
        .style(move || {
          Style::new()
            .font(medium(10.5))
            .color(muted())
            .padding_top(10)
            .padding_bottom(4)
            .padding_left(8)
        }),
    );
    for (item, (label, glyph)) in pages.iter().enumerate() {
      let idx = page_index(section, item);
      let active = move || tab.get() == idx;
      let label = *label;
      col = col.child(
        Button::new(
          Row::new()
            .align(Align::Center)
            .gap(9)
            .child(
              Icon::new(*glyph)
                .size(15)
                .tint(move || Some(if active() { accent() } else { muted() })),
            )
            .child(Text::new(label).style(move || {
              Style::new()
                .font(if active() { medium(13.0) } else { sans(13.0) })
                .color(if active() { text() } else { muted() })
            })),
        )
        .accessible_name(label)
        .style(move || {
          let on = active();
          Style::new()
            .width(SIDEBAR_W)
            .height(34.0)
            .padding(0, 10)
            .radius(9.0)
            .background(if on {
              accent().with_alpha(0.16)
            } else {
              CLEAR
            })
            .transition(FADE)
        })
        .hover_style(move || Style::new().background(hover().with_alpha(0.6)))
        .on_click(move |_| tab.set(idx)),
      );
    }
  }
  col = col.child(Spacer::new());
  col = col.child(hairline());
  col = col.child(
    Column::new()
      .gap(8)
      .style(move || Style::new().padding_top(12).padding_bottom(2).width(SIDEBAR_W))
      .child(
        Button::new(
          Row::new()
            .align(Align::Center)
            .justify(Justify::Center)
            .gap(7)
            .child(icon("view-refresh-symbolic", 14, move || Some(text())))
            .child(Text::new("Restart Dock").style(move || Style::new().font(medium(12.5)).color(text()))),
        )
        .accessible_name("Restart Dock")
        .style(move || Style::new().width(SIDEBAR_W).height(36.0).radius(10.0).background(surface()).border(1.0, border().with_alpha(0.35)).transition(FADE))
        .hover_style(move || Style::new().background(hover()))
        .on_click(|cx| state::restart_dock(cx)),
      )
      .child(
        Button::new(
          Row::new()
            .align(Align::Center)
            .justify(Justify::Center)
            .gap(7)
            .child(icon("window-close-symbolic", 14, move || Some(on_accent())))
            .child(Text::new("Close").style(move || Style::new().font(medium(12.5)).color(on_accent()))),
        )
        .accessible_name("Close Settings")
        .style(move || Style::new().width(SIDEBAR_W).height(36.0).radius(10.0).background(accent()).transition(FADE))
        .hover_style(move || Style::new().background(accent_deep()))
        .on_click(move |cx| {
          let _ = sh;
          state::shell(cx).only(Panel::Settings, false);
        }),
      ),
  );
  col
}

// --------------------------------------------------------------- page helpers

fn hairline() -> Row {
  Row::new().style(move || {
    Style::new()
      .width(ROW_W)
      .height(1.0)
      .background(border().with_alpha(0.25))
  })
}

fn group_title(title: &'static str) -> Text {
  Text::new(title).style(move || {
    Style::new()
      .font(medium(10.5))
      .color(muted())
      .padding_top(6)
      .padding_left(2)
      .padding_bottom(2)
  })
}

fn group(rows: Vec<Column>) -> Column {
  let mut col = Column::new().style(move || {
    Style::new()
      .width(ROW_W)
      .background(overlay().with_alpha(0.28))
      .radius(12.0)
      .border(1.0, border().with_alpha(0.25))
      .padding(0, 0)
  });
  for (i, row) in rows.into_iter().enumerate() {
    if i > 0 {
      col = col.child(
        Row::new().style(move || {
          Style::new()
            .width(ROW_W - 2.0)
            .height(1.0)
            .background(border().with_alpha(0.2))
        }),
      );
    }
    col = col.child(row);
  }
  col
}

fn section(title: &'static str, rows: Vec<Column>) -> Column {
  Column::new().gap(4).child(group_title(title)).child(group(rows))
}

fn note(text: &'static str) -> Text {
  Text::new(text).style(move || {
    Style::new()
      .font(sans(11.5))
      .color(muted())
      .max_width(ROW_W)
  })
}

fn setting_row(title: &'static str, subtitle: &'static str, control: impl Widget + 'static) -> Column {
  Column::new()
    .style(move || Style::new().padding(10, 12).width(ROW_W - 2.0))
    .child(
      Row::new()
        .align(Align::Center)
        .gap(14)
        .child(
          Column::new()
            .gap(2)
            .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
            .child(Text::new(title).style(move || Style::new().font(medium(13.5)).color(text())))
            .child(
              Text::new(subtitle)
                .max_lines(2)
                .style(move || Style::new().font(sans(11.5)).color(muted())),
            ),
        )
        .child(control),
    )
}

#[allow(clippy::too_many_arguments)]
fn slider_row(
  cx: &Cx,
  title: &'static str,
  subtitle: &'static str,
  min: f32,
  max: f32,
  step: f32,
  fmt: impl Fn(f32) -> String + Copy + 'static,
  get: impl Fn() -> f32 + Copy + 'static,
  set: impl Fn(f32) + Copy + 'static,
  enabled: impl Fn() -> bool + Copy + 'static,
) -> Column {
  let v = cx.signal(get());
  let last = cx.signal(get());
  // External changes (presets, column sync) adopt the new value.
  cx.effect(move || {
    let target = get();
    if (target - last.get_untracked()).abs() > 0.001 {
      last.set(target);
      v.set(target);
    }
  });
  // Slider changes are written once to the settings.
  cx.effect(move || {
    let value = v.get();
    if (value - last.get_untracked()).abs() > 0.001 {
      last.set(value);
      set(value);
    }
  });
  let control = Column::new()
    .gap(4)
    .style(move || Style::new().width(250.0))
    .child(
      Row::new().justify(Justify::End).child(
        Text::new(move || fmt(v.get())).style(move || {
          Style::new()
            .font(medium(11.5))
            .color(muted())
            .text_align(TextAlign::End)
        }),
      ),
    )
    .child(
      Slider::new(v)
        .range(min, max)
        .step(step)
        .enabled(move || enabled())
        .style(move || {
          Style::new()
            .width(250.0)
            .height(8.0)
            .radius(4.0)
            .background(track())
        })
        .fill_style(move || Style::new().radius(4.0).background(accent()))
        .handle_style(move || {
          Style::new()
            .width(16.0)
            .height(16.0)
            .radius(8.0)
            .background(text())
        }),
    );
  setting_row(title, subtitle, control)
}

fn switch_row(
  title: &'static str,
  subtitle: &'static str,
  get: impl Fn() -> bool + Copy + 'static,
  set: impl Fn(bool) + Copy + 'static,
) -> Column {
  let switch = Button::new(
    Stack::new()
      .style(move || {
        Style::new()
          .width(42.0)
          .height(24.0)
          .radius(12.0)
          .background(if get() { accent() } else { track() })
          .transition(OPEN)
      })
      .child(Row::new().style(move || {
        Style::new()
          .left(if get() { 21.0 } else { 3.0 })
          .top(3.0)
          .width(18.0)
          .height(18.0)
          .radius(9.0)
          .background(text())
          .transition(OPEN)
      })),
  )
  .accessible_name(title)
  .style(move || Style::new().padding(0, 0).width(42.0).height(24.0))
  .hover_style(move || Style::new().opacity(0.9))
  .on_click(move |_| set(!get()));
  setting_row(title, subtitle, switch)
}

fn accent_button(label: &'static str, glyph: &'static str, click: impl Fn(&Cx) + 'static) -> Button {
  Button::new(
    Row::new()
      .align(Align::Center)
      .justify(Justify::Center)
      .gap(6)
      .child(icon(glyph, 14, move || Some(on_accent())))
      .child(Text::new(label).style(move || Style::new().font(medium(12.5)).color(on_accent()))),
  )
  .accessible_name(label)
  .style(move || Style::new().padding(7, 14).radius(10.0).background(accent()).transition(FADE))
  .hover_style(move || Style::new().background(accent_deep()))
  .pressed_style(move || Style::new().scale(0.97))
  .on_click(click)
}

fn soft_button(label: impl IntoProp<String>, glyph: &'static str, click: impl Fn(&Cx) + 'static) -> Button {
  Button::new(
    Row::new()
      .align(Align::Center)
      .justify(Justify::Center)
      .gap(6)
      .child(icon(glyph, 14, move || Some(text())))
      .child(Text::new(label).style(move || Style::new().font(sans(12.5)).color(text()))),
  )
  .style(move || Style::new().padding(7, 14).radius(10.0).background(highlight_med()).transition(FADE))
  .hover_style(move || Style::new().background(hover()))
  .pressed_style(move || Style::new().scale(0.97))
  .on_click(click)
}

/// A drop-down list shown inline below its trigger, so it stays inside the
/// settings panel and never closes it.
fn option_list() -> Column {
  Column::new().gap(2).style(move || {
    Style::new()
      .width(ROW_W)
      .background(overlay().with_alpha(0.28))
      .radius(12.0)
      .border(1.0, border().with_alpha(0.25))
      .padding(6, 6)
  })
}

fn option_button(
  label: impl Into<String>,
  selected: impl Fn() -> bool + Clone + 'static,
  action: impl Fn(&Cx) + 'static,
) -> Button {
  let label: String = label.into();
  let accessible = label.clone();
  let text_selected = selected.clone();
  let row_selected = selected.clone();
  let row = Row::new()
    .align(Align::Center)
    .gap(8)
    .style(move || Style::new().width(ROW_W - 16.0))
    .child(
      Text::new(label).style(move || {
        Style::new()
          .font(if text_selected() { medium(13.0) } else { sans(13.0) })
          .color(text())
          .grow(1.0)
          .basis(0.0)
      }),
    )
    .child(
      Row::new()
        .visible(row_selected)
        .child(icon("object-select-symbolic", 14, move || Some(accent()))),
    );
  Button::new(row)
    .accessible_name(accessible)
    .style(move || {
      Style::new()
        .height(34.0)
        .padding(0, 10)
        .radius(8.0)
        .background(if selected() {
          accent().with_alpha(0.14)
        } else {
          CLEAR
        })
        .transition(FADE)
    })
    .hover_style(move || Style::new().background(hover()))
    .on_click(move |cx| action(cx))
}

fn advanced_toggle(open: Signal<bool>, subtitle: &'static str) -> Button {
  Button::new(
    Row::new()
      .align(Align::Center)
      .gap(10)
      .style(move || Style::new().width(ROW_W - 24.0))
      .child(
        Column::new()
          .gap(2)
          .style(move || Style::new().grow(1.0).basis(0.0))
          .child(Text::new("Advanced").style(move || Style::new().font(medium(13.5)).color(text())))
          .child(Text::new(subtitle).style(move || Style::new().font(sans(11.5)).color(muted()))),
      )
      .child(
        Icon::new(move || named(if open.get() {
          "pan-down-symbolic"
        } else {
          "pan-end-symbolic"
        }))
        .size(14)
        .tint(move || Some(muted())),
      ),
  )
  .accessible_name("Advanced")
  .style(move || Style::new().padding(10, 12).radius(10.0).width(ROW_W).transition(FADE))
  .hover_style(move || Style::new().background(hover().with_alpha(0.5)))
  .on_click(move |_| open.update(|v| *v = !*v))
}

fn build_page(cx: &Cx, index: usize) -> Column {
  match index {
    0 => apps_page(cx),
    1 => appearance_page(cx),
    2 => animation_page(cx),
    3 => bar_page(cx),
    4 => theme_page(cx),
    5 => icons_page(cx),
    6 => cursor_page(cx),
    7 => wallpaper_page(cx),
    _ => notifications_page(cx),
  }
}

// ----------------------------------------------------------- Applications page

fn apps_page(cx: &Cx) -> Column {
  let entries = cx.desktop_entries();
  let apps_sig = entries.applications();
  let all = cx.memo(move || {
    apps_sig.with(|all| {
      all.iter()
        .filter(|e| !e.no_display)
        .cloned()
        .collect::<Vec<_>>()
    })
  });
  let picker_open = cx.signal(false);
  let query = cx.signal(String::new());
  let results = cx.memo(move || {
    let q = query.get().trim().to_lowercase();
    let pinned = config::pinned();
    all.get()
      .into_iter()
      .filter(|e| {
        !pinned.contains(&e.id)
          && (q.is_empty()
            || e.name.to_lowercase().contains(&q)
            || e.id.to_lowercase().contains(&q))
      })
      .collect::<Vec<_>>()
  });

  let pinned_list = Column::new().gap(4).children_keyed(
    move || config::pinned(),
    |id: &String| id.clone(),
    move |cx, id: Memo<String>| {
      let app_id = id.with(|i| i.clone());
      let entry_cx = cx.clone();
      let icon_id = app_id.clone();
      let name = all
        .with_untracked(|list| list.iter().find(|e| e.id == app_id).map(|e| e.name.clone()))
        .unwrap_or_else(|| app_id.clone());
      let remove_id = app_id.clone();
      Row::new()
        .align(Align::Center)
        .gap(10)
        .style(move || {
          Style::new()
            .width(ROW_W - 2.0)
            .height(52.0)
            .padding(0, 12)
            .radius(0.0)
        })
        .child(
          Icon::new(move || app_icon(&entry_cx, &icon_id, 28))
          .fallback("application-x-executable-symbolic")
          .size(28),
        )
        .child(
          Column::new()
            .gap(1)
            .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
            .child(
              Text::new(name)
                .elide(Elide::End)
                .style(move || Style::new().font(medium(13.5)).color(text())),
            )
            .child(
              Text::new(app_id.clone())
                .elide(Elide::Middle)
                .style(move || Style::new().font(sans(11.0)).color(muted())),
            ),
        )
        .child(
          Button::new(icon("user-trash-symbolic", 15, move || Some(muted())))
            .accessible_name("Remove")
            .style(move || Style::new().padding(7, 7).radius(8.0).transition(FADE))
            .hover_style(move || Style::new().background(danger().with_alpha(0.16)))
            .on_click(move |_| config::unpin(&remove_id)),
        )
    },
  );

  let mut page = Column::new().gap(10).style(move || Style::new().width(ROW_W));

  let pinned_group = Column::new()
    .style(move || {
      Style::new()
        .width(ROW_W)
        .background(overlay().with_alpha(0.28))
        .radius(12.0)
        .border(1.0, border().with_alpha(0.25))
    })
    .child(pinned_list)
    .child(
      Text::new("No pinned applications yet. Use Add Application below.")
        .visible(move || config::pinned().is_empty())
        .style(move || Style::new().font(sans(12.5)).color(muted()).padding(14, 12)),
    );
  page = page.child(group_title("PINNED APPLICATIONS")).child(pinned_group);

  page = page.child(
    Row::new()
      .align(Align::Center)
      .gap(10)
      .child(
        Button::new(
          Row::new()
            .align(Align::Center)
            .gap(6)
            .child(icon("list-add-symbolic", 15, move || Some(on_accent())))
            .child(Text::new(move || {
              if picker_open.get() {
                "Close picker".to_owned()
              } else {
                "Add Application…".to_owned()
              }
            }).style(move || Style::new().font(medium(12.5)).color(on_accent()))),
        )
        .accessible_name("Add Application")
        .style(move || Style::new().padding(7, 14).radius(10.0).background(accent()).transition(FADE))
        .hover_style(move || Style::new().background(accent_deep()))
        .on_click(move |_| {
          picker_open.update(|v| *v = !*v);
          if !picker_open.get_untracked() {
            query.set(String::new());
          }
        }),
      )
      .child(
        Text::new("Choose an installed desktop application to pin to the dock")
          .style(move || Style::new().font(sans(11.5)).color(muted())),
      ),
  );

  let picker = Column::new()
    .visible(move || picker_open.get())
    .gap(8)
    .style(move || {
      Style::new()
        .width(ROW_W)
        .background(overlay().with_alpha(0.28))
        .radius(12.0)
        .border(1.0, border().with_alpha(0.25))
        .padding(10, 10)
    })
    .child(
      Row::new()
        .align(Align::Center)
        .gap(8)
        .style(move || {
          Style::new()
            .width(ROW_W - 22.0)
            .height(36.0)
            .padding(0, 12)
            .radius(18.0)
            .background(surface())
            .border(1.0, border().with_alpha(0.3))
        })
        .child(icon("system-search-symbolic", 15, move || Some(muted())))
        .child(
          TextInput::new(query)
            .placeholder("Search applications")
            .focus(true)
            .style(move || Style::new().grow(1.0).font(sans(13.0)).color(text())),
        ),
    )
    .child(
      Text::new("No matching applications left to add.")
        .visible(move || results.with(Vec::is_empty))
        .style(move || Style::new().font(sans(12.5)).color(muted()).padding(8, 4)),
    )
    .child(
      ScrollView::new(
        Column::new().gap(2).children_keyed(
          move || results.get(),
          |e: &DesktopEntry| e.id.clone(),
          move |cx, entry| {
            let id = entry.with_untracked(|e| e.id.clone());
            let name = entry.with_untracked(|e| e.name.clone());
            let comment = entry.with_untracked(|e| e.comment.clone());
            let entry_cx = cx.clone();
            let icon_id = id.clone();
            let add_id = id.clone();
            Button::new(
              Row::new()
                .align(Align::Center)
                .gap(10)
                .style(move || Style::new().width(ROW_W - 42.0).padding(6, 8))
                .child(
                  Icon::new(move || app_icon(&entry_cx, &icon_id, 24))
                  .fallback("application-x-executable-symbolic")
                  .size(24),
                )
                .child(
                  Column::new()
                    .gap(1)
                    .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
                    .child(
                      Text::new(name)
                        .elide(Elide::End)
                        .style(move || Style::new().font(medium(13.0)).color(text())),
                    )
                    .child(
                      Text::new(if comment.is_empty() { id.clone() } else { comment })
                        .elide(Elide::End)
                        .style(move || Style::new().font(sans(11.0)).color(muted())),
                    ),
                )
                .child(icon("list-add-symbolic", 15, move || Some(accent()))),
            )
            .accessible_name("Add")
            .style(move || Style::new().radius(8.0).transition(FADE))
            .hover_style(move || Style::new().background(hover()))
            .on_click(move |_| {
              config::pin(&add_id);
              picker_open.set(false);
              query.set(String::new());
            })
          },
        ),
      )
      .style(move || Style::new().width(ROW_W - 22.0).height(230.0)),
    );
  page = page.child(picker);
  page = page.child(note(
    "Pinned applications appear in this order on the dock. Changes apply live.",
  ));
  page
}

// ------------------------------------------------------------ Appearance page

fn appearance_page(cx: &Cx) -> Column {
  let menu = cx.signal(false);
  let current_label = move || DockPreset::matching(config::dock()).label();
  let preset_button = Button::new(
    Row::new()
      .align(Align::Center)
      .gap(8)
      .child(
        Text::new(move || current_label().to_owned())
          .style(move || Style::new().font(medium(12.5)).color(text())),
      )
      .child(icon("pan-down-symbolic", 14, move || Some(muted()))),
  )
  .accessible_name("Dock preset")
  .style(move || {
    Style::new()
      .padding(7, 12)
      .radius(9.0)
      .background(surface())
      .border(1.0, border().with_alpha(0.35))
      .transition(FADE)
  })
  .hover_style(move || Style::new().background(hover()))
  .on_click(move |_| menu.update(|v| *v = !*v));

  let mut options = option_list().visible(move || menu.get());
  for preset in DockPreset::ALL {
    let m = menu;
    options = options.child(option_button(
      preset.label(),
      move || DockPreset::matching(config::dock()) == preset,
      move |_| {
        config::set_dock(preset.apply(config::dock()));
        m.set(false);
      },
    ));
  }
  let preset_row = setting_row(
    "Dock preset",
    "Floating pill or an edge-attached dock with concave flares",
    preset_button,
  );

  let mut rows = Vec::new();
  rows.push(preset_row);
  rows.push(slider_row(
    cx,
    "Dock size",
    "Icon size; the dock grows and shrinks with it",
    24.0,
    96.0,
    1.0,
    |v| format!("{:.0} px", v),
    || config::dock().icon_size,
    |v| {
      let mut d = config::dock();
      d.icon_size = v;
      config::set_dock(d);
    },
    || true,
  ));
  rows.push(slider_row(
    cx,
    "Gap",
    "Space between icons",
    0.0,
    40.0,
    1.0,
    |v| format!("{:.0} px", v),
    || config::dock().gap,
    |v| {
      let mut d = config::dock();
      d.gap = v;
      config::set_dock(d);
    },
    || true,
  ));
  rows.push(slider_row(
    cx,
    "Screen gap",
    "Distance between the dock and its screen edge",
    0.0,
    60.0,
    1.0,
    |v| format!("{:.0} px", v),
    || config::dock().edge_gap,
    |v| {
      let mut d = config::dock();
      d.edge_gap = v;
      config::set_dock(d);
    },
    || true,
  ));
  rows.push(slider_row(
    cx,
    "Corner radius",
    "Rounded corners of the dock",
    0.0,
    40.0,
    1.0,
    |v| format!("{:.0} px", v),
    || config::dock().radius,
    |v| {
      let mut d = config::dock();
      d.radius = v;
      config::set_dock(d);
    },
    || true,
  ));
  Column::new()
    .gap(10)
    .style(move || Style::new().width(ROW_W))
    .child(section("DOCK", rows))
    .child(options)
    .child(note(
      "Dock size, gap, screen gap and corner radius are applied live. The concave dock uses the same corner radius for its bottom flare. Background opacity and colours live on the Theme page.",
    ))
}

// ------------------------------------------------------------- Animation page

fn animation_page(cx: &Cx) -> Column {
  let mut interaction = Vec::new();
  interaction.push(slider_row(
    cx,
    "Zoom",
    "Icon spread when the pointer enters",
    0.0,
    600.0,
    10.0,
    |v| format!("{:.0} ms", v),
    || config::dock().zoom_time,
    |v| {
      let mut d = config::dock();
      d.zoom_time = v;
      config::set_dock(d);
    },
    || true,
  ));
  interaction.push(slider_row(
    cx,
    "Zoom level",
    "How much the hovered icon grows",
    0.0,
    80.0,
    1.0,
    |v| format!("{:.0}%", v),
    || config::dock().zoom_amount,
    |v| {
      let mut d = config::dock();
      d.zoom_amount = v;
      config::set_dock(d);
    },
    || true,
  ));
  interaction.push(slider_row(
    cx,
    "Click",
    "Darken flash when an icon is clicked",
    0.0,
    1000.0,
    10.0,
    |v| format!("{:.0} ms", v),
    || config::dock().click_time,
    |v| {
      let mut d = config::dock();
      d.click_time = v;
      config::set_dock(d);
    },
    || true,
  ));

  let mut motion = Vec::new();
  motion.push(slider_row(
    cx,
    "Launch bounce",
    "Bounce when an application starts",
    0.0,
    2000.0,
    25.0,
    |v| format!("{:.0} ms", v),
    || config::dock().bounce_time,
    |v| {
      let mut d = config::dock();
      d.bounce_time = v;
      config::set_dock(d);
    },
    || true,
  ));
  motion.push(slider_row(
    cx,
    "Item move",
    "Slide when items are added or removed",
    0.0,
    1200.0,
    10.0,
    |v| format!("{:.0} ms", v),
    || config::dock().move_time,
    |v| {
      let mut d = config::dock();
      d.move_time = v;
      config::set_dock(d);
    },
    || true,
  ));
  motion.push(slider_row(
    cx,
    "Focus glow",
    "Fade of the active-application glow",
    0.0,
    2000.0,
    25.0,
    |v| format!("{:.0} ms", v),
    || config::dock().glow_time,
    |v| {
      let mut d = config::dock();
      d.glow_time = v;
      config::set_dock(d);
    },
    || true,
  ));

  let mut hide = Vec::new();
  hide.push(slider_row(
    cx,
    "Hide",
    "Time to slide the dock away",
    0.0,
    1000.0,
    10.0,
    |v| format!("{:.0} ms", v),
    || config::dock().hide_time,
    |v| {
      let mut d = config::dock();
      d.hide_time = v;
      config::set_dock(d);
    },
    || true,
  ));
  hide.push(slider_row(
    cx,
    "Fade",
    "Time to fade the dock out",
    0.0,
    1000.0,
    10.0,
    |v| format!("{:.0} ms", v),
    || config::dock().fade_time,
    |v| {
      let mut d = config::dock();
      d.fade_time = v;
      config::set_dock(d);
    },
    || true,
  ));

  Column::new()
    .gap(10)
    .style(move || Style::new().width(ROW_W))
    .child(section("INTERACTION", interaction))
    .child(section("MOTION", motion))
    .child(section("AUTO-HIDE", hide))
    .child(note("Animation durations are applied live."))
}

// ------------------------------------------------------------------ Bar page

fn bar_page(cx: &Cx) -> Column {
  let menu = cx.signal(false);
  let current_label = move || {
    BarPreset::matching(config::bar())
      .map(BarPreset::label)
      .unwrap_or("Custom")
  };
  let preset_button = Button::new(
    Row::new()
      .align(Align::Center)
      .gap(8)
      .child(Text::new(move || current_label().to_owned()).style(move || Style::new().font(medium(12.5)).color(text())))
      .child(icon("pan-down-symbolic", 14, move || Some(muted()))),
  )
  .accessible_name("Layout preset")
  .style(move || {
    Style::new()
      .padding(7, 12)
      .radius(9.0)
      .background(surface())
      .border(1.0, border().with_alpha(0.35))
      .transition(FADE)
  })
  .hover_style(move || Style::new().background(hover()))
  .on_click(move |_| menu.update(|v| *v = !*v));

  let mut options = option_list().visible(move || menu.get());
  for preset in BarPreset::ALL {
    let m = menu;
    options = options.child(option_button(
      preset.label(),
      move || BarPreset::matching(config::bar()) == Some(preset),
      move |_| {
        config::set_bar(preset.layout());
        m.set(false);
      },
    ));
  }
  let m = menu;
  options = options.child(option_button(
    "Custom",
    move || BarPreset::matching(config::bar()).is_none(),
    move |_| m.set(false),
  ));

  let preset_row = setting_row(
    "Layout preset",
    "Choose a ready-made bar layout",
    preset_button,
  );

  let advanced = cx.signal(false);
  let toggle = advanced_toggle(advanced, "Adjust split, size, spacing, corners and screen space");

  let get_bar = || config::bar();
  let set = |f: fn(&mut BarPrefs)| {
    let mut b = config::bar();
    f(&mut b);
    config::set_bar(b);
  };

  let mut details_rows = Vec::new();
  details_rows.push(switch_row(
    "Separated bars",
    "Separate workspace, music, clock and status bars with gaps; off is one full-width bar",
    move || get_bar().split,
    move |v| {
      let mut b = get_bar();
      b.split = v;
      config::set_bar(b);
    },
  ));
  details_rows.push(switch_row(
    "Concave edge corners",
    "Attach bars to the top edge with concave flares using the same corner radius",
    move || get_bar().concave,
    move |v| {
      let mut b = get_bar();
      b.concave = v;
      config::set_bar(b);
    },
  ));
  details_rows.push(slider_row(
    cx,
    "Height",
    "Dots, icons and the clock scale with the bar",
    22.0,
    80.0,
    1.0,
    |v| format!("{:.0} px", v),
    move || get_bar().height,
    move |v| {
      let mut b = get_bar();
      b.height = v;
      config::set_bar(b);
    },
    || true,
  ));
  details_rows.push(slider_row(
    cx,
    "Corner radius",
    "Rounded corners of the bar and its shadow",
    0.0,
    60.0,
    1.0,
    |v| format!("{:.0} px", v),
    move || get_bar().radius,
    move |v| {
      let mut b = get_bar();
      b.radius = v;
      config::set_bar(b);
    },
    || true,
  ));
  details_rows.push(switch_row(
    "Shadow",
    "Draw the bar's drop shadow below and to the right",
    move || get_bar().shadow,
    move |v| {
      let mut b = get_bar();
      b.shadow = v;
      config::set_bar(b);
    },
  ));
  details_rows.push(slider_row(
    cx,
    "Vertical gap",
    "Space between the bar and the top screen edge",
    0.0,
    60.0,
    1.0,
    |v| format!("{:.0} px", v),
    move || get_bar().vertical_gap,
    move |v| {
      let mut b = get_bar();
      b.vertical_gap = v;
      config::set_bar(b);
    },
    || true,
  ));
  details_rows.push(slider_row(
    cx,
    "Horizontal gap",
    "Space between the bar and the left and right screen edges",
    0.0,
    60.0,
    1.0,
    |v| format!("{:.0} px", v),
    move || get_bar().horizontal_gap,
    move |v| {
      let mut b = get_bar();
      b.horizontal_gap = v;
      config::set_bar(b);
    },
    || true,
  ));
  details_rows.push(switch_row(
    "Reserve screen space",
    "Keep maximised windows below the bar",
    move || get_bar().reserve,
    move |v| {
      let mut b = get_bar();
      b.reserve = v;
      config::set_bar(b);
    },
  ));
  details_rows.push(slider_row(
    cx,
    "Reserve gap",
    "Extra space below the bar that maximised windows leave",
    0.0,
    100.0,
    1.0,
    |v| format!("{:.0} px", v),
    move || get_bar().reserve_gap,
    move |v| {
      let mut b = get_bar();
      b.reserve_gap = v;
      config::set_bar(b);
    },
    move || get_bar().reserve,
  ));
  let _ = set;

  let details = section("BAR DETAILS", details_rows).visible(move || advanced.get());

  Column::new()
    .gap(10)
    .style(move || Style::new().width(ROW_W))
    .child(section("BAR", vec![preset_row]))
    .child(options)
    .child(toggle)
    .child(details)
    .child(note(
      "Presets apply live across the bar. Expand Advanced to tune the individual layout, spacing and reserve options.",
    ))
}

// ---------------------------------------------------------------- Theme page

fn theme_page(cx: &Cx) -> Column {
  let menu = cx.signal(false);
  let current_label = move || {
    ThemePreset::matching(config::palette())
      .map(ThemePreset::label)
      .unwrap_or("Custom")
  };
  let preset_button = Button::new(
    Row::new()
      .align(Align::Center)
      .gap(8)
      .child(Text::new(move || current_label().to_owned()).style(move || Style::new().font(medium(12.5)).color(text())))
      .child(icon("pan-down-symbolic", 14, move || Some(muted()))),
  )
  .accessible_name("Theme preset")
  .style(move || {
    Style::new()
      .padding(7, 12)
      .radius(9.0)
      .background(surface())
      .border(1.0, border().with_alpha(0.35))
      .transition(FADE)
  })
  .hover_style(move || Style::new().background(hover()))
  .on_click(move |_| menu.update(|v| *v = !*v));
  let mut options = option_list().visible(move || menu.get());
  for preset in ThemePreset::ALL {
    let m = menu;
    options = options.child(option_button(
      preset.label(),
      move || ThemePreset::matching(config::palette()) == Some(preset),
      move |_| {
        config::set_palette(preset.palette());
        m.set(false);
      },
    ));
  }
  let m = menu;
  options = options.child(option_button(
    "Custom",
    move || ThemePreset::matching(config::palette()).is_none(),
    move |_| m.set(false),
  ));
  let preset_row = setting_row(
    "Theme preset",
    "Choose a ready-made colour palette",
    preset_button,
  );

  let opacity_row = slider_row(
    cx,
    "Background opacity",
    "Shared by the bar, dock and every shell panel",
    0.0,
    100.0,
    1.0,
    |v| format!("{:.0}%", v),
    || config::opacity(),
    |v| config::set_opacity(v),
    || true,
  );

  let advanced = cx.signal(false);
  let toggle = advanced_toggle(advanced, "Edit individual colour details");

  let surfaces: Vec<Column> = [PaletteKey::Base, PaletteKey::Panel, PaletteKey::Border]
    .into_iter()
    .map(|k| color_row(cx, k))
    .collect();
  let texts: Vec<Column> = [PaletteKey::Text, PaletteKey::Muted]
    .into_iter()
    .map(|k| color_row(cx, k))
    .collect();
  let accents: Vec<Column> = [
    PaletteKey::Accent,
    PaletteKey::Secondary,
    PaletteKey::Highlight,
    PaletteKey::Danger,
    PaletteKey::Info,
    PaletteKey::Active,
  ]
  .into_iter()
  .map(|k| color_row(cx, k))
  .collect();

  let reset_row = setting_row(
    "Reset colours",
    "Restore the Rosé Pine Moon palette",
    accent_button("Reset to Rosé Pine Moon", "edit-undo-symbolic", |_| {
      config::set_palette(ThemePreset::RosePineMoon.palette());
    }),
  );

  let details = Column::new()
    .gap(10)
    .visible(move || advanced.get())
    .child(section("SURFACES", surfaces))
    .child(section("TEXT", texts))
    .child(section("ACCENTS", accents))
    .child(group(vec![reset_row]));

  Column::new()
    .gap(10)
    .style(move || Style::new().width(ROW_W))
    .child(section("THEME", vec![preset_row]))
    .child(options)
    .child(section("BACKGROUND", vec![opacity_row]))
    .child(toggle)
    .child(details)
    .child(note(
      "Choose a preset or expand Advanced to tune individual colours. Background opacity applies live to the bar, dock, panels and control center.",
    ))
}

fn hex_string(color: Color) -> String {
  format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

fn color_row(cx: &Cx, key: PaletteKey) -> Column {
  let initial = key.get(config::palette());
  let hex = cx.signal(hex_string(initial));
  let last = cx.signal(initial);
  cx.effect(move || {
    let cur = key.get(config::palette());
    if cur != last.get_untracked() {
      last.set(cur);
      hex.set(hex_string(cur));
    }
  });
  let apply_text = move |_cx: &Cx, text: &str| {
    if let Some(c) = Color::parse(text.trim()) {
      let c = Color::rgb(c.r, c.g, c.b);
      let mut p = config::palette();
      key.set(&mut p, c);
      if key.get(p) != key.get(config::palette()) {
        last.set(c);
        hex.set(hex_string(c));
        config::set_palette(p);
      } else {
        hex.set(hex_string(c));
      }
    }
  };
  let apply_hex = move |cx: &Cx| {
    let text = hex.get_untracked();
    apply_text(cx, &text);
  };
  let control = Row::new()
    .align(Align::Center)
    .gap(8)
    .child(
      Row::new().style(move || {
        Style::new()
          .width(22.0)
          .height(22.0)
          .radius(6.0)
          .background(key.get(config::palette()))
          .border(1.0, border().with_alpha(0.6))
      }),
    )
    .child(
      Row::new()
        .align(Align::Center)
        .style(move || {
          Style::new()
            .width(100.0)
            .height(34.0)
            .padding(0, 9)
            .radius(8.0)
            .background(surface())
            .border(1.0, border().with_alpha(0.35))
        })
        .child(
          TextInput::new(hex)
            .placeholder("#rrggbb")
            .max_length(Some(9))
            .focus(false)
            .on_accept(move |cx, text| apply_text(cx, text))
            .style(move || Style::new().grow(1.0).font(mono(12.0)).color(text())),
        ),
    )
    .child(
      Button::new(icon("object-select-symbolic", 15, move || Some(accent())))
        .accessible_name("Apply colour")
        .style(move || {
          Style::new()
            .padding(8, 8)
            .radius(8.0)
            .background(highlight_med())
            .transition(FADE)
        })
        .hover_style(move || Style::new().background(hover()))
        .on_click(move |cx| apply_hex(cx)),
    );
  setting_row(key.title(), key.subtitle(), control)
}

// ---------------------------------------------------------------- Icons page

fn icons_page(cx: &Cx) -> Column {
  let menu = cx.signal(false);
  let mut themes = crate::icons::installed();
  let current = config::icon_theme();
  if !themes.iter().any(|theme| theme.id == current) {
    themes.push(crate::icons::Theme {
      id: current.clone(),
      name: current,
    });
    themes.sort_by_key(|theme| theme.label().to_lowercase());
  }
  let trigger = Button::new(
    Row::new()
      .align(Align::Center)
      .gap(8)
      .child(
        Text::new(move || config::icon_theme())
          .style(move || Style::new().font(medium(12.5)).color(text())),
      )
      .child(icon("pan-down-symbolic", 14, move || Some(muted()))),
  )
  .accessible_name("Icon theme")
  .style(move || {
    Style::new()
      .padding(7, 12)
      .radius(9.0)
      .background(surface())
      .border(1.0, border().with_alpha(0.35))
      .transition(FADE)
  })
  .hover_style(move || Style::new().background(hover()))
  .on_click(move |_| menu.update(|open| *open = !*open));

  let mut options = option_list().visible(move || menu.get());
  for theme in themes {
    let selected_id = theme.id.clone();
    let action_id = theme.id.clone();
    let m = menu;
    options = options.child(option_button(
      theme.label(),
      move || config::icon_theme() == selected_id,
      move |_| {
        config::set_icon_theme(&action_id);
        m.set(false);
      },
    ));
  }

  let picker_row = setting_row(
    "Icon theme",
    "Used by the bar, dock, launcher, panels and desktop applications",
    trigger,
  );

  Column::new()
    .gap(10)
    .style(move || Style::new().width(ROW_W))
    .child(section("ICONS", vec![picker_row]))
    .child(options)
    .child(note(
      "Themes are read from ~/.local/share/icons, ~/.icons and /usr/share/icons. Selecting one applies live to Warm Moon and saves it to GTK and desktop settings for other apps.",
    ))
    .child(note(
      "Apps that are already open may keep their old icons until they are reopened. No restart or reboot is needed for Warm Moon or newly opened apps.",
    ))
}

// --------------------------------------------------------------- Cursor page

fn cursor_page(cx: &Cx) -> Column {
  let menu = cx.signal(false);
  let mut themes = crate::cursor::installed();
  let current = config::cursor_theme();
  if !themes.iter().any(|theme| theme == &current) {
    themes.push(current.clone());
    themes.sort_by_key(|theme| theme.to_lowercase());
  }
  let trigger = Button::new(
    Row::new()
      .align(Align::Center)
      .gap(8)
      .child(
        Text::new(move || config::cursor_theme())
          .style(move || Style::new().font(medium(12.5)).color(text())),
      )
      .child(icon("pan-down-symbolic", 14, move || Some(muted()))),
  )
  .accessible_name("Cursor theme")
  .style(move || {
    Style::new()
      .padding(7, 12)
      .radius(9.0)
      .background(surface())
      .border(1.0, border().with_alpha(0.35))
      .transition(FADE)
  })
  .hover_style(move || Style::new().background(hover()))
  .on_click(move |_| menu.update(|open| *open = !*open));

  let mut options = option_list().visible(move || menu.get());
  for theme in themes {
    let selected_id = theme.clone();
    let action_id = theme;
    let m = menu;
    options = options.child(option_button(
      selected_id.clone(),
      move || config::cursor_theme() == selected_id,
      move |_| {
        config::set_cursor_theme(&action_id);
        m.set(false);
      },
    ));
  }

  let theme_row = setting_row(
    "Cursor theme",
    "Pointer theme used by Hyprland, GTK and desktop apps",
    trigger,
  );
  let size_row = slider_row(
    cx,
    "Cursor size",
    "Pointer size in logical pixels",
    crate::cursor::MIN_SIZE,
    crate::cursor::MAX_SIZE,
    1.0,
    |v| format!("{:.0} px", v),
    || config::cursor_size(),
    |v| config::set_cursor_size(v),
    || true,
  );

  Column::new()
    .gap(10)
    .style(move || Style::new().width(ROW_W))
    .child(section("CURSOR", vec![theme_row, size_row]))
    .child(options)
    .child(
      note(
        "Themes are read from ~/.local/share/icons, ~/.icons and /usr/share/icons. Selecting one applies live to Hyprland, GTK and desktop settings.",
      )
      .max_lines(2),
    )
    .child(
      note("Newly launched apps use the new cursor immediately; already-open apps may need reopening.")
        .max_lines(2),
    )
}

// ------------------------------------------------------------ Notifications page

fn corner_button(corner: NotificationCorner) -> Button {
  let selected = move || config::notification_corner() == corner;
  let right = corner.is_right();
  let bottom = corner.is_bottom();
  Button::new(
    Row::new()
      .align(Align::Center)
      .gap(8)
      .child(
        Stack::new()
          .style(move || {
            Style::new()
              .width(36.0)
              .height(22.0)
              .radius(6.0)
              .background(if selected() {
                accent().with_alpha(0.18)
              } else {
                overlay().with_alpha(0.5)
              })
              .border(
                1.0,
                if selected() {
                  accent().with_alpha(0.55)
                } else {
                  border().with_alpha(0.35)
                },
              )
              .transition(FADE)
          })
          .child(Stack::new().style(move || {
            let mut dot = Style::new()
              .width(6.0)
              .height(6.0)
              .radius(3.0)
              .background(if selected() { accent() } else { muted() });
            if right {
              dot = dot.right(4.0);
            } else {
              dot = dot.left(4.0);
            }
            if bottom {
              dot = dot.bottom(3.0);
            } else {
              dot = dot.top(3.0);
            }
            dot
          })),
      )
      .child(Text::new(corner.label()).style(move || {
        Style::new()
          .font(if selected() { medium(12.0) } else { sans(12.0) })
          .color(if selected() { text() } else { muted() })
      })),
  )
  .accessible_name(corner.label())
  .style(move || {
    Style::new()
      .width(130.0)
      .height(40.0)
      .padding(0, 8)
      .radius(10.0)
      .background(if selected() {
        accent().with_alpha(0.14)
      } else {
        overlay().with_alpha(0.25)
      })
      .border(
        1.0,
        if selected() {
          accent().with_alpha(0.45)
        } else {
          border().with_alpha(0.25)
        },
      )
      .transition(FADE)
  })
  .hover_style(move || Style::new().background(hover().with_alpha(0.6)))
  .on_click(move |_| config::set_notification_corner(corner))
}

fn notifications_page(cx: &Cx) -> Column {
  let _ = cx;
  let top = Row::new()
    .gap(8)
    .child(corner_button(NotificationCorner::TopLeft))
    .child(corner_button(NotificationCorner::TopRight));
  let bottom = Row::new()
    .gap(8)
    .child(corner_button(NotificationCorner::BottomLeft))
    .child(corner_button(NotificationCorner::BottomRight));
  let picker = Column::new().gap(8).child(top).child(bottom);
  let corner_row = setting_row(
    "Popup corner",
    "Where notification popups appear on every monitor",
    picker,
  );
  let test_row = setting_row(
    "Test notification",
    "Send a sample popup to preview the corner and bounce animation",
    accent_button(
      "Test notification",
      "preferences-system-notifications-symbolic",
      crate::notify::send_test,
    ),
  );
  Column::new()
    .gap(10)
    .style(move || Style::new().width(ROW_W))
    .child(section("POPUP CORNER", vec![corner_row]))
    .child(section("PREVIEW", vec![test_row]))
    .child(note(
      "Cards grow from a small circle in the chosen corner with a bounce and collapse back on close.",
    ))
}

// ------------------------------------------------------------- Wallpaper page

fn file_name(path: &std::path::Path) -> String {
  path.file_name()
    .and_then(|n| n.to_str())
    .unwrap_or("wallpaper")
    .to_string()
}

fn wallpaper_page(cx: &Cx) -> Column {
  let sh = state::shell(cx);
  let wall = sh.wall;
  let pictures = state::pictures();
  let custom = cx.signal(wall.get_untracked());

  let apply = move |_cx: &Cx, raw: &str| {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
      return;
    }
    let path = if let Some(rest) = trimmed.strip_prefix("~/") {
      std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(rest))
        .unwrap_or_else(|| PathBuf::from(trimmed))
    } else {
      PathBuf::from(trimmed)
    };
    wall.set(path.to_string_lossy().to_string());
    custom.set(path.to_string_lossy().to_string());
  };

  let preview = Stack::new()
    .style(move || {
      Style::new()
        .width(250.0)
        .height(144.0)
        .radius(12.0)
        .background(surface())
        .clip(true)
        .border(1.0, highlight_med())
    })
    .child(
      Image::new(move || PathBuf::from(wall.get()))
        .width(250)
        .height(144)
        .fit(Fit::Cover)
        .decode_size((250, 144)),
    );

  let info = Column::new()
    .gap(7)
    .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
    .child(Text::new("Current wallpaper").style(move || Style::new().font(medium(13.5)).color(text())))
    .child(
      Text::new(move || wall.get())
        .elide(Elide::Middle)
        .style(move || Style::new().font(sans(11.5)).color(muted()).max_width(260.0)),
    )
    .child(
      Text::new("Used on every monitor, the lock screen and the login screen. Default: ~/Pictures/pink-clouds.jpg")
        .max_lines(2)
        .style(move || Style::new().font(sans(11.0)).color(muted()).max_width(260.0)),
    )
    .child(
      Row::new()
        .gap(6)
        .align(Align::Center)
        .style(move || {
          Style::new()
            .width(260.0)
            .height(34.0)
            .padding(0, 10)
            .radius(17.0)
            .background(surface())
            .border(1.0, highlight_med())
        })
        .child(icon("text-x-generic-symbolic", 14, move || Some(muted())))
        .child(
          TextInput::new(custom)
            .placeholder("Path to an image, e.g. ~/Pictures/wall.jpg")
            .focus(false)
            .on_accept(move |cx, text| apply(cx, text))
            .style(move || Style::new().grow(1.0).font(sans(12.0)).color(text())),
        ),
    )
    .child(
      Row::new()
        .gap(8)
        .child(accent_button("Apply path", "object-select-symbolic", move |cx| {
          let text = custom.get_untracked();
          apply(cx, &text);
        }))
        .child(soft_button("Reset to default", "edit-undo-symbolic", move |_| {
          wall.set(DEFAULT_WALL.to_owned());
          custom.set(DEFAULT_WALL.to_owned());
        })),
    );

  let top = Row::new().gap(16).align(Align::Start).child(preview).child(info);

  let mut grid = Grid::new().columns(4).gap(8);
  if pictures.is_empty() {
    grid = grid.child(
      Text::new("No images found in ~/Pictures")
        .style(move || Style::new().font(sans(12.5)).color(muted())),
    );
  }
  for path in pictures {
    let path_string = path.to_string_lossy().to_string();
    let chosen = path_string.clone();
    let name = file_name(&path);
    let thumb_path = path.clone();
    grid = grid.child(
      Button::new(
        Column::new()
          .gap(4)
          .align(Align::Center)
          .child(
            Image::new(thumb_path)
              .width(THUMB_W)
              .height(THUMB_H)
              .fit(Fit::Cover)
              .decode_size((THUMB_W, THUMB_H))
              .style(move || Style::new().radius(8.0).clip(true)),
          )
          .child(
            Text::new(name)
              .elide(Elide::Middle)
              .style(move || {
                Style::new()
                  .font(sans(10.5))
                  .color(text())
                  .max_width(THUMB_W as f32)
              }),
          ),
      )
      .accessible_name(path_string.clone())
      .style(move || {
        let active_wall = wall.get() == chosen;
        Style::new()
          .width((THUMB_W + 12) as f32)
          .padding(6, 4)
          .radius(11.0)
          .border(
            if active_wall { 2.0 } else { 1.0 },
            if active_wall {
              accent()
            } else {
              CLEAR
            },
          )
          .background(if active_wall {
            highlight_med()
          } else {
            CLEAR
          })
      })
      .hover_style(move || Style::new().background(surface()))
      .on_click({
        let chosen = path_string.clone();
        move |_| {
          wall.set(chosen.clone());
          custom.set(chosen.clone());
        }
      }),
    );
  }

  Column::new()
    .gap(12)
    .style(move || Style::new().width(ROW_W))
    .child(group(vec![setting_widget_row(top)]))
    .child(group_title("CHOOSE FROM YOUR PICTURES FOLDER"))
    .child(grid)
    .child(note(
      "Wallpaper changes apply to every monitor, the lock screen and the login screen, and are saved for the greeter.",
    ))
}

fn setting_widget_row(child: impl Widget + 'static) -> Column {
  Column::new()
    .style(move || Style::new().padding(14, 12).width(ROW_W - 2.0))
    .child(child)
}
