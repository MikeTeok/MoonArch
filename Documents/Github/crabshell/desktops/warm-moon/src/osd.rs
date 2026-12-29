//! The vertical volume pill near the right edge, sliding in for 1.5 s after
//! the output volume changes.

use crate::theme::*;
use crabshell::prelude::*;
use std::time::Duration;

const HIDE: Duration = Duration::from_millis(1500);
const METER_H: f32 = 170.0;

pub fn setup(cx: &Cx) {
  let sink = cx.audio().default_sink();
  let volume = cx.memo(move || sink.with(|s| s.as_ref().map(|s| (s.volume_percent, s.muted))));
  let hide = cx.after(HIDE, || {}).stopped();
  cx.on_change(
    move || volume.get(),
    move |_, _: &(u32, bool)| {
      hide.restart();
    },
  );
  let shown = cx.memo(move || hide.running());
  let focused = cx.focused_output();
  cx.per_output(move |cx, output| {
    let name = output.name();
    let here = cx.memo(move || focused.with(|f| f.as_deref().is_none_or(|f| f == name)));
    let at = output.clone();
    cx.lazy_window(
      move || shown.get() && here.get(),
      move |cx| window(cx, &at, volume),
    );
    Vec::<PanelWindow>::new()
  });
}

fn window(cx: &Cx, output: &Output, volume: Memo<Option<(u32, bool)>>) -> PanelWindow {
  let rect = cx.signal(Rect::default());
  let is_muted = move || volume.with(|v| v.as_ref().is_some_and(|v| v.1));
  let percent = move || volume.with(|v| v.as_ref().map_or(0, |v| v.0.min(100)));
  let fill = move || percent() as f32 / 100.0;
  let meter = Stack::new()
    .style(
      move || Style::new()
        .width(28.0)
        .height(METER_H)
        .radius(14.0)
        .background(crate::theme::muted().with_alpha(0x66 as f32 / 255.0))
        .clip(true),
    )
    .child(Row::new().style(move || {
      Style::new()
        .left(0.0)
        .right(0.0)
        .bottom(0.0)
        .height((fill() * METER_H).max(0.0))
        .radius(14.0)
        .background(if is_muted() { faint() } else { info() })
        .transition(Transition::new(120))
    }))
    .child(
      Icon::new(move || {
        named(if is_muted() {
          "audio-volume-muted-symbolic"
        } else {
          "audio-volume-high-symbolic"
        })
      })
      .size(18)
      .tint(move || Some(base()))
      .style(
        move || Style::new()
          .left(5.0)
          .bottom(7.0)
          .transition(Transition::new(120)),
      ),
    );

  let pill = Column::new()
    .geometry(rect)
    .align(Align::Center)
    .gap(8)
    .style(
      move || Style::new()
        .background(shell_bg())
        .radius(26.0)
        .border(1.0, bar_border())
        .shadow(SHADOW)
        .padding(12, 12),
    )
    .child(
      Text::new(move || format!("{}", percent())).style(
        move || Style::new()
          .font(mono(12.0))
          .color(text())
          .text_align(TextAlign::Center),
      ),
    )
    .child(meter)
    .child(
      Text::new(move || if is_muted() { "muted".to_string() } else { String::new() })
        .style(move || Style::new().font(sans(10.0)).color(danger())),
    );

  PanelWindow::new(output)
    .anchors(Edge::Top | Edge::Right)
    .margins(Margins::new(430 - crate::panels::PAD_TOP as i32, 0, 0, 0))
    .layer(Layer::Overlay)
    .exclusive_zone(-1)
    .keyboard_focus(KeyboardFocus::None)
    .mask(Region::empty())
    .fit_content(true)
    .namespace("warm-moon-osd")
    .style(move || Style::new().font(sans(14.0)).color(text()))
    .blur(crate::panels::rounded_region(rect, 26.0))
    .child(
      Row::new()
        .style(
          move || Style::new()
            .padding_top(crate::panels::PAD_TOP)
            .padding_bottom(crate::panels::PAD_BOTTOM)
            .padding_left(crate::panels::PAD_SIDE)
            .padding_right(crate::panels::PAD_RIGHT),
        )
        .child(pill),
    )
}
