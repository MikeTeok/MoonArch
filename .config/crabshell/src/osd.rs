//! The embedded horizontal volume drawer: expands down and out from the
//! date bar with the same motion as the calendar drawer, showing a compact
//! single-row volume control.

use crate::calendar;
use crate::config;
use crate::theme::*;
use crabshell::prelude::*;
use std::time::Duration;

const HIDE: Duration = Duration::from_millis(1500);
/// Single-row content width: icon + horizontal track + percentage label.
const CONTENT_W: f64 = 196.0;
/// Row height plus 10px bottom breathing room.
const CONTENT_H: f64 = 28.0;
/// Horizontal outer padding once the drawer has expanded.
const PAD_X: f64 = 12.0;
/// Small gap below the date bar so the meter sits close to the text.
const VOLUME_GAP: f64 = 2.0;
/// Minimum expanded width (fits the single-row content with 12px padding).
const MIN_WIDTH: f64 = 220.0;
const ROW_H: f32 = 18.0;
const ROW_GAP: u32 = 8;
const ICON_W: u32 = 15;
const LABEL_W: f32 = 38.0;
const TRACK_W: f32 = 127.0;
const TRACK_H: f32 = 8.0;

/// Same emphasized open/close curves as the calendar drawer.
const OPEN: Transition = Transition::new(420).easing(Easing::Bezier(0.05, 0.7, 0.1, 1.0));
const CLOSE: Transition = Transition::new(240).easing(Easing::Bezier(0.3, 0.0, 0.8, 0.15));

#[derive(Clone, Copy)]
pub struct VolumeDrawer {
  pub frame: Memo<calendar::DrawerFrame>,
  pub volume: Memo<Option<u32>>,
  pub muted: Memo<Option<bool>>,
}

/// Builds the transient volume-drawer state for one output. A volume or mute
/// change opens the drawer, restarts the linger timer, and collapses it after
/// 1.5 seconds without further changes.
pub fn controller(
  cx: &Cx,
  monitor: String,
  center_rect: Signal<Rect>,
  clock_rect: Signal<Rect>,
  single_rect: Signal<Rect>,
) -> VolumeDrawer {
  let sink = cx.audio().default_sink();
  let volume = cx.memo(move || sink.with(|s| s.as_ref().map(|s| s.volume_percent)));
  let muted = cx.memo(move || sink.with(|s| s.as_ref().map(|s| s.muted)));
  let open = cx.signal(false);
  let hide = cx.after(HIDE, move || open.set(false)).stopped();
  cx.on_change(
    move || match (volume.get(), muted.get()) {
      (Some(v), Some(m)) => Some((v, m)),
      _ => None,
    },
    move |_, _: &(u32, bool)| {
      open.set(true);
      hide.restart();
    },
  );

  let focused = cx.focused_output();
  let monitor_for_focus = monitor.clone();
  let here = cx.memo(move || {
    focused.with(|f| f.as_deref().is_none_or(|f| f == monitor_for_focus.as_str()))
  });
  let info = cx.output_info(monitor);
  let progress = cx.animate(
    move || if open.get() { 1.0_f32 } else { 0.0 },
    move || if open.get_untracked() { OPEN } else { CLOSE },
  );
  let frame = cx.memo(move || {
    let is_open = open.get();
    let p = f64::from(progress.get().clamp(0.0, 1.0));
    let _ = center_rect.get();
    let _ = clock_rect.get();
    let _ = single_rect.get();
    let _ = crate::theme::shell_bg();
    let _ = crate::theme::bar_border();
    let b = config::bar();
    let out_w = info.with(|o| o.as_ref().map_or(0.0, |o| o.width as f64));
    let closed = if b.split {
      center_rect.get()
    } else {
      clock_rect.get()
    };
    // Same growth as the calendar: start at the date pill's width, then
    // widen to fit the single-row volume content as the drawer opens.
    let geom = calendar::drawer_layout_tuned(
      b,
      out_w,
      closed,
      single_rect.get(),
      CONTENT_W,
      CONTENT_H,
      PAD_X,
      VOLUME_GAP,
      MIN_WIDTH,
      p,
    );
    let active = (is_open || p > 0.001) && here.get();
    let content_alpha = if b.split {
      let a = ((p - 0.84) / 0.14).clamp(0.0, 1.0);
      a * a * (3.0 - 2.0 * a)
    } else {
      (p * 1.4 - 0.2).clamp(0.0, 1.0)
    };
    calendar::DrawerFrame {
      geom,
      active,
      opens: is_open,
      done: p > 0.999,
      progress: p,
      content_alpha,
      shadow_factor: if active { 1.0 } else { 0.0 },
    }
  });
  VolumeDrawer {
    frame,
    volume,
    muted,
  }
}

pub fn content(cx: &Cx, view: VolumeDrawer) -> Stack {
  let _ = cx;
  let frame = view.frame;
  let percent = move || view.volume.with(|v| v.as_ref().copied().unwrap_or(0).min(100));
  let muted_now = move || view.muted.with(|m| m.unwrap_or(false));
  let is_silent = move || muted_now() || percent() == 0;
  let label = move || {
    if muted_now() {
      String::from("Muted")
    } else {
      format!("{}%", percent())
    }
  };

  let fill = Row::new()
    .visible(move || percent() > 0)
    .style(move || {
      let w = TRACK_W * (percent() as f32 / 100.0);
      let radius = (w / 2.0).min(TRACK_H / 2.0);
      Style::new()
        .left(0.0)
        .top(0.0)
        .width(w)
        .height(TRACK_H)
        .radius(radius)
        .background(if muted_now() { muted() } else { accent() })
        .transition(FADE)
    });

  let track = Stack::new()
    .style(move || {
      Style::new()
        .width(TRACK_W)
        .height(TRACK_H)
        .radius(TRACK_H / 2.0)
        .background(highlight_med())
    })
    .child(fill);

  let row = Row::new()
    .align(Align::Center)
    .gap(ROW_GAP)
    .style(move || Style::new().width(CONTENT_W as f32).height(ROW_H))
    .child(
      Icon::new(move || named(speaker(is_silent(), percent())))
        .size(ICON_W)
        .tint(move || Some(if is_silent() { muted() } else { text() })),
    )
    .child(track)
    .child(
      Text::new(label).style(move || {
        Style::new()
          .font(medium(12.0))
          .width(LABEL_W)
          .text_align(TextAlign::End)
          .color(if is_silent() { muted() } else { text() })
      }),
    );

  Stack::new()
    .accessible_name(move || {
      if muted_now() {
        String::from("Volume muted")
      } else {
        format!("Volume {} percent", percent())
      }
    })
    .visible(move || {
      let f = frame.get();
      f.active && f.content_alpha > 0.001 && f.geom.panel.y + f.geom.panel.height > f.geom.content_y
    })
    .style(move || {
      let f = frame.with(|f| *f);
      let content_bottom = f.geom.panel.y + f.geom.panel.height;
      let clip_h = (content_bottom - f.geom.content_y).max(0.0);
      Style::new()
        .left(f.geom.panel.x as f32)
        .top(f.geom.content_y as f32)
        .width(f.geom.panel.width as f32)
        .height(clip_h as f32)
        .clip(true)
    })
    .child(
      row.style(move || {
        let f = frame.with(|f| *f);
        let dy = if f.geom.split {
          0.0
        } else {
          (f.progress - 1.0) * (VOLUME_GAP + CONTENT_H)
        };
        Style::new()
          .left((f.geom.content_x - f.geom.panel.x) as f32)
          .top(dy as f32)
          .width(CONTENT_W as f32)
          .height(CONTENT_H as f32)
          .opacity(f.content_alpha as f32)
      }),
    )
}
