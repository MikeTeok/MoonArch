//! Small popup context menus for the bar and dock.

use crate::theme::*;
use crabshell::prelude::*;

pub type Action = Box<dyn Fn(&Cx)>;

/// One row of a context menu, mirroring Warm Moon's GTK menu items.
pub enum Item {
  Action { label: String, action: Action },
  Check { label: String, checked: bool, action: Action },
  Disabled(String),
  Separator,
}

fn menu_row(
  label: String,
  action: Option<Action>,
  has_checks: bool,
  disabled: bool,
  checked: bool,
) -> Button {
  let label_w = if has_checks { 168.0 } else { 188.0 };
  let mut row = Row::new()
    .align(Align::Center)
    .gap(6)
    .style(move || Style::new().width(188.0));
  if has_checks {
    row = row.child(
      Row::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .style(move || Style::new().width(14.0))
        .child(
          Icon::new("object-select-symbolic")
            .size(14)
            .visible(checked)
            .tint(move || Some(accent())),
        ),
    );
  }
  row = row.child(
    Text::new(label)
      .elide(Elide::End)
      .style(move || {
        Style::new()
          .font(sans(12.5))
          .color(if disabled { muted() } else { text() })
          .width(label_w)
      }),
  );
  let mut button = Button::new(row)
    .style(move || {
      Style::new()
        .height(32.0)
        .padding(0, 10)
        .radius(6.0)
        .transition(FADE)
    })
    .hover_style(move || Style::new().background(hover()))
    .pressed_style(move || Style::new().scale(0.98));
  if let Some(action) = action {
    button = button.on_click(move |cx| {
      cx.close_popup();
      action(cx);
    });
  } else {
    button = button.enabled(false);
  }
  button
}

/// Opens a compact Warm Moon context menu anchored to the widget that received
/// the click. Selecting an entry closes the popup and runs its action.
pub fn open_items(cx: &Cx, items: Vec<Item>, edges: Anchors, gravity: Anchors) {
  open_items_anchored(cx, items, edges, gravity, None);
}

/// Opens the same menu at a specific window-local rectangle, such as the
/// pointer position from a right-click.
pub fn open_items_at(
  cx: &Cx,
  items: Vec<Item>,
  edges: Anchors,
  gravity: Anchors,
  anchor: Rect,
) {
  open_items_anchored(cx, items, edges, gravity, Some(anchor));
}

fn open_items_anchored(
  cx: &Cx,
  items: Vec<Item>,
  edges: Anchors,
  gravity: Anchors,
  anchor: Option<Rect>,
) {
  let has_checks = items.iter().any(|item| matches!(item, Item::Check { .. }));
  cx.open_popup(move |_cx| {
    let mut col = Column::new().gap(2).style(move || {
      Style::new()
        .background(shell_bg())
        .radius(10.0)
        .border(1.0, border().with_alpha(0.55))
        .padding(5, 5)
        .color(text())
        .font(sans(12.5))
    });
    for item in items {
      match item {
        Item::Separator => {
          col = col.child(Row::new().padding(3, 6).child(
            Row::new().style(move || {
              Style::new()
                .width(196.0)
                .height(1.0)
                .background(border().with_alpha(0.45))
            }),
          ));
        }
        Item::Disabled(label) => {
          col = col.child(menu_row(label, None, has_checks, true, false));
        }
        Item::Action { label, action } => {
          col = col.child(menu_row(label, Some(action), has_checks, false, false));
        }
        Item::Check {
          label,
          checked,
          action,
        } => {
          col = col.child(menu_row(label, Some(action), true, false, checked));
        }
      }
    }
    let popup = PopupWindow::new()
      .renderer(RenderBackend::Gpu)
      .edges(edges)
      .gravity(gravity)
      .child(col);
    match anchor {
      Some(anchor) => popup.anchor(anchor),
      None => popup,
    }
  });
}

/// Opens static-label menu entries (the bar and dock background menus).
pub fn open(
  cx: &Cx,
  entries: Vec<(&'static str, Action)>,
  edges: Anchors,
  gravity: Anchors,
) {
  open_items(
    cx,
    entries
      .into_iter()
      .map(|(label, action)| Item::Action {
        label: label.to_owned(),
        action,
      })
      .collect(),
    edges,
    gravity,
  );
}

/// Right-click menu on the bar.
pub fn bar_menu(cx: &Cx) {
  open(
    cx,
    vec![
      (
        "Bar Settings",
        Box::new(|cx| crate::state::open_settings(cx, 3)),
      ),
      (
        "Dock Settings",
        Box::new(|cx| crate::state::open_settings(cx, 1)),
      ),
    ],
    Edge::Bottom | Edge::Left,
    Edge::Bottom | Edge::Right,
  );
}

/// Right-click menu on the dock background.
pub fn dock_menu(cx: &Cx) {
  open(
    cx,
    vec![
      (
        "Dock Settings",
        Box::new(|cx| crate::state::open_settings(cx, 1)),
      ),
      (
        "Add Application",
        Box::new(|cx| crate::state::open_settings(cx, 0)),
      ),
      ("Restart Dock", Box::new(crate::state::restart_dock)),
    ],
    Edge::Top | Edge::Left,
    Edge::Top | Edge::Right,
  );
}
