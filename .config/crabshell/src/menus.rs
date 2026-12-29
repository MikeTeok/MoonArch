//! Small popup context menus for the bar and dock.

use crate::theme::*;
use crabshell::prelude::*;

pub type Action = Box<dyn Fn(&Cx)>;

/// Opens a compact context menu anchored to the widget that received the
/// click. Selecting an entry closes the popup and runs its action.
pub fn open(
  cx: &Cx,
  entries: Vec<(&'static str, Action)>,
  edges: Anchors,
  gravity: Anchors,
) {
  cx.open_popup(move |_cx| {
    let mut col = Column::new()
      .gap(2)
      .style(move || {
        Style::new()
          .background(surface())
          .radius(12.0)
          .border(1.0, border().with_alpha(0.45))
          .padding(6, 6)
          .color(text())
          .font(sans(13.0))
      });
    for (label, action) in entries {
      col = col.child(
        Button::new(
          Text::new(label)
            .style(move || Style::new().font(sans(13.0)).color(text()).width(176.0)),
        )
        .style(move || Style::new().height(34.0).padding(0, 10).radius(8.0).transition(FADE))
        .hover_style(move || Style::new().background(hover()))
        .pressed_style(move || Style::new().scale(0.98))
        .on_click(move |cx| {
          cx.close_popup();
          action(cx);
        }),
      );
    }
    PopupWindow::new()
      .renderer(RenderBackend::Gpu)
      .edges(edges)
      .gravity(gravity)
      .child(col)
  });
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

/// Right-click menu on the dock.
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
