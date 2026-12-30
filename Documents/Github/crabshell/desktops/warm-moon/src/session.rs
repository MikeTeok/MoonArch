//! The power menu: lock, log out, suspend, hibernate, restart, shut down.

use crate::state::{self, Panel};
use crate::theme::*;
use crabshell::prelude::*;

const ITEMS: [(&str, &str, &str); 6] = [
  ("Lock", "system-lock-screen-symbolic", "lock"),
  ("Log out", "system-log-out-symbolic", "logout"),
  ("Suspend", "weather-clear-night-symbolic", "suspend"),
  ("Hibernate", "weather-snow-symbolic", "hibernate"),
  ("Restart", "system-reboot-symbolic", "restart"),
  ("Shut down", "system-shutdown-symbolic", "shutdown"),
];

pub fn panel(cx: &Cx, output: &Output, open: Signal<bool>) -> PanelWindow {
  let _ = cx;
  let rect = cx.signal(Rect::default());
  let mut card = Column::new()
    .geometry(rect)
    .style(move || panel_style().shadow(SHADOW).width(210.0).padding(8, 8))
    .gap(2);
  for (label, glyph, action) in ITEMS {
    let is_danger = action == "shutdown" || action == "logout";
    card = card.child(
      Button::new(
        Row::new()
          .align(Align::Center)
          .gap(10)
          .style(move || Style::new().width(194.0))
          .child(icon(glyph, 17, move || Some(if is_danger { danger() } else { text() })))
          .child(
            Text::new(label)
              .style(move || Style::new().font(sans(13.5)).color(if is_danger { danger() } else { text() })),
          ),
      )
      .style(move || Style::new().height(38.0).padding(0, 10).radius(10.0).transition(FADE))
      .hover_style(move || Style::new().background(highlight_med()))
      .on_click(move |cx| match action {
        "lock" => {
          state::shell(cx).close_all();
          state::shell(cx).locked.set(true);
        }
        "logout" => state::logout(cx),
        "suspend" => state::suspend(cx),
        "hibernate" => state::hibernate(cx),
        "restart" => state::reboot(cx),
        "shutdown" => state::shutdown(cx),
        _ => {}
      }),
    );
  }
  let _ = Panel::Session;

  crate::panels::top_right_blur(cx, open, output, card, rect, 18.0, crate::panels::DROP)
}
