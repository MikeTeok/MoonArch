//! The vertical volume pill near the right edge: it springs in from beyond the
//! right edge with Warm Moon's bounce, lingers, then glides back out.

use crate::theme::*;
use crabshell::prelude::*;
use std::time::Duration;

const HIDE: Duration = Duration::from_millis(1500);
/// Volume popup pill geometry; the pill shares the shell background and the
/// fill is an opaque accent-colored glow from the bottom.
const PILL_W: f32 = 30.0;
const PILL_H: f32 = 135.0;
const PILL_RADIUS: f32 = PILL_W / 2.0;
const VOLUME_MAX: f32 = 101.0;
/// Warm Moon's entry spring (stiffness 380, damping coefficient 20). The
/// ratio is 20 / (2 * sqrt(380)) ≈ 0.513, slightly underdamped so it passes
/// the resting point and bounces back.
const SLIDE_IN: Spring = Spring::new(380.0, 0.513).epsilon(0.05);
const SLIDE_IN_TRANSITION: Transition = Transition::spring(SLIDE_IN);
/// Warm Moon's plain, constant-speed slide out after the grace period.
const SLIDE_OUT_MS: u64 = 260;
const SLIDE_OUT_TRANSITION: Transition = Transition::new(SLIDE_OUT_MS as u32).easing(Easing::Linear);
/// The window stays alive a little past the slide-out so the final off-screen
/// frame is drawn before it is freed.
const SLIDE_OUT_LINGER: Duration = Duration::from_millis(SLIDE_OUT_MS + 30);
/// Distance from the resting place to fully off-screen on the right; the
/// window clips at the screen edge, so the pill and its shadow enter and leave
/// from there. The wider shadow room needs ~80 px to clear the edge.
const SLIDE_DISTANCE: f32 = 80.0;

pub fn setup(cx: &Cx) {
  let sink = cx.audio().default_sink();
  let volume = cx.memo(move || sink.with(|s| s.as_ref().map(|s| s.volume_percent)));
  let muted = cx.memo(move || sink.with(|s| s.as_ref().map(|s| s.muted)));
  let present = cx.signal(false);
  let leaving = cx.signal(false);
  let exit = cx.after(SLIDE_OUT_LINGER, move || {
    present.set(false);
    leaving.set(false);
  }).stopped();
  let hide = cx.after(HIDE, move || {
    leaving.set(true);
    exit.restart();
  }).stopped();
  cx.on_change(
    move || volume.get(),
    move |_, _: &u32| {
      present.set(true);
      leaving.set(false);
      exit.stop();
      hide.restart();
    },
  );
  let focused = cx.focused_output();
  cx.per_output(move |cx, output| {
    let name = output.name();
    let here = cx.memo(move || focused.with(|f| f.as_deref().is_none_or(|f| f == name)));
    let at = output.clone();
    cx.lazy_window(
      move || present.get() && here.get(),
      move |cx| window(cx, &at, volume, muted, leaving),
    );
    Vec::<PanelWindow>::new()
  });
}

fn window(
  cx: &Cx,
  output: &Output,
  volume: Memo<Option<u32>>,
  muted: Memo<Option<bool>>,
  leaving: Signal<bool>,
) -> PanelWindow {
  let rect = cx.signal(Rect::default());
  let offset = cx.animate_from(
    SLIDE_DISTANCE,
    move || if leaving.get() { SLIDE_DISTANCE } else { 0.0 },
    move || {
      if leaving.get() {
        SLIDE_OUT_TRANSITION
      } else {
        SLIDE_IN_TRANSITION
      }
    },
  );
  let percent = move || volume.with(|v| v.as_ref().copied().unwrap_or(0).min(100));
  let is_muted = move || muted.with(|m| m.unwrap_or(false)) || percent() == 0;
  let fill_h = move || (percent() as f32 / VOLUME_MAX * PILL_H).clamp(0.0, PILL_H);

  let pill = Stack::new()
    .mapped_geometry(rect)
    .style(move || Style::new()
      .width(PILL_W)
      .height(PILL_H)
      .radius(PILL_RADIUS)
      .background(shell_bg())
      .border(1.0, border().with_alpha(0.5))
      .shadow(SHADOW)
      .clip(true)
      .translate(offset.get(), 0.0))
    .child(
      Row::new().style(move || {
        let h = fill_h();
        let radius = PILL_RADIUS.min(PILL_W / 2.0).min(h / 2.0);
        Style::new()
          .left(0.0)
          .right(0.0)
          .bottom(0.0)
          .height(h)
          .radius(radius)
          .background(accent())
      }),
    )
    .child(
      Icon::new(move || {
        named(if is_muted() {
          "audio-volume-muted-symbolic"
        } else {
          "audio-volume-high-symbolic"
        })
      })
      .size(18)
      .tint(move || Some(text()))
      .style(move || Style::new().left(6.0).bottom(7.0)),
    );

  let info = cx.output_info(output.name());
  PanelWindow::new(output)
    .anchors(Edge::Top | Edge::Right)
    .margins(move || {
      let h = info.with(|i| i.as_ref().map_or(1080, |i| i.height)) as f32;
      let top = (h * 0.43).round() as i32 - crate::panels::PAD_TOP as i32;
      Margins::new(top.max(0), 0, 0, 0)
    })
    .layer(Layer::Overlay)
    .exclusive_zone(-1)
    .keyboard_focus(KeyboardFocus::None)
    .mask(Region::empty())
    .fit_content(true)
    .namespace("warm-moon-osd")
    .style(move || Style::new().font(sans(14.0)).color(text()))
    .blur(crate::panels::rounded_region(rect, PILL_RADIUS))
    .child(
      Row::new()
        .style(
          move || Style::new()
            .padding_top(crate::panels::PAD_TOP)
            .padding_bottom(crate::panels::PAD_BOTTOM)
            .padding_left(crate::panels::PAD_SIDE)
            // The eww 98% x position leaves 11 px from the pill to the edge.
            .padding_right(11),
        )
        .child(pill),
    )
}
