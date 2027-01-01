//! Popover panels that open from the bar, dock, launcher and IPC.

use crate::config;
use crate::state::{self, Panel, Shell};
use crate::theme::*;
use crate::{cc, clipboard, launcher, session, settings};
use crabshell::prelude::*;

/// Gap between the bar and the panels hanging below it.
const PANEL_GAP: i32 = 8;
/// Side edge gap for right-anchored panels.
pub const EDGE: i32 = 10;
/// Gap left between the dock and panels above it.
const DOCK_PANEL_GAP: i32 = 10;

/// Where panels anchored under the bar start (bar bottom + panel gap).
pub fn top() -> i32 {
  let b = config::bar();
  b.vertical_gap.round() as i32 + b.height.round() as i32 + PANEL_GAP
}

/// Where bottom panels (the launcher) end: dock height + screen gap + gap.
pub fn bottom() -> i32 {
  let m = config::dock_metrics();
  let d = config::dock();
  m.height.round() as i32 + d.edge_gap.clamp(0.0, 60.0).round() as i32 + DOCK_PANEL_GAP
}

/// Extra transparent room around every floating surface so its drop shadow
/// can be drawn outside the rounded shape without being clipped into square
/// corner patches by the rectangular layer surface.
pub const PAD_TOP: u32 = 28;
pub const PAD_BOTTOM: u32 = 30;
pub const PAD_SIDE: u32 = 30;
/// Right-anchored panels keep their right edge 10 px from the screen edge;
/// the shadow can use that 10 px and is clipped by the screen beyond it.
pub const PAD_RIGHT: u32 = 10;

const FLUID: Easing = Easing::Bezier(0.05, 0.7, 0.1, 1.0);

/// How panels leave. The exit eases in and out over a full-length beat:
/// it lands at zero velocity exactly as it reaches the edge, so the
/// panel's last visible sliver decelerates away instead of being cut
/// off mid-flight when the window is freed at the end of the exit. (The
/// previous short ease-in exit was still travelling fastest at the
/// deadline, which read as a choppy snap.)
const EXIT: Transition = Transition::new(250).easing(Easing::InOutCubic);

pub const DROP: Reveal = Reveal::slide(Edge::Top)
  .enter(Transition::new(240).easing(FLUID))
  .exit(EXIT);

/// Control center slides in from the top edge of the screen with the
/// emphasized opening curve. Its long slide closes on a full-length
/// ease-in-out curve that settles gently: the tall card starts slowly,
/// travels evenly across frames, and is fully off screen before `cx.popover`
/// frees the window, so no stale last frame is left for the compositor to
/// fade out. Settings uses the same top-edge motion; the launcher mirrors it
/// from the bottom edge of the screen.
const CONTROL_ENTER: Transition = Transition::new(420).easing(FLUID);
const CONTROL_EXIT: Transition = Transition::new(420).easing(Easing::InOutQuart);
pub const CONTROL: Reveal = Reveal::slide(Edge::Top)
  .enter(CONTROL_ENTER)
  .exit(CONTROL_EXIT);
pub const CONTROL_RISE: Reveal = Reveal::slide(Edge::Bottom)
  .enter(CONTROL_ENTER)
  .exit(CONTROL_EXIT);

type Build = Box<dyn Fn(&Cx, &Output, Signal<bool>) -> Vec<PanelWindow>>;

pub fn host(cx: &Cx) {
  let sh = state::shell(cx);
  // The calendar and music panel are not popovers: they expand out of their
  // bar pills inside the bar's own window, driven by the bar's controllers.
  // Control Center and Clipboard are popovers in split layout, while in
  // single-bar layout the bar embeds them as drawers.
  let panels: [(Panel, Build, Reveal); 5] = [
    (
      Panel::Launcher,
      Box::new(|cx, output, open| vec![launcher::panel(cx, output, open)]),
      CONTROL_RISE,
    ),
    (
      Panel::Control,
      Box::new(|cx, output, open| {
        if config::bar().split {
          cc::panel(cx, output, open)
        } else {
          Vec::new()
        }
      }),
      CONTROL,
    ),
    (
      Panel::Settings,
      Box::new(|cx, output, open| vec![settings::panel(cx, output, open)]),
      CONTROL,
    ),
    (
      Panel::Session,
      Box::new(|cx, output, open| vec![session::panel(cx, output, open)]),
      DROP,
    ),
    (
      Panel::Clipboard,
      Box::new(|cx, output, open| {
        if config::bar().split {
          vec![clipboard::panel(cx, output, open)]
        } else {
          Vec::new()
        }
      }),
      DROP,
    ),
  ];
  for (which, build, reveal) in panels {
    let open = sh.panel(which);
    let popover = cx.popover(open, reveal, move |cx, output| build(cx, output, open));
    if let Panel::Launcher = which {
      popover.close_on_click_outside();
    }
  }
}

/// A rounded blur region that follows a widget's measured rectangle, for
/// `PanelWindow::blur` (ext-background-effect-v1, which respects rounded
/// corners so no square blurred patch leaks out behind them).
pub fn rounded_region(rect: Signal<Rect>, radius: f32) -> impl Fn() -> Option<Region> + 'static {
  move || {
    let r = rect.get();
    (r.width > 0.0 && r.height > 0.0).then(|| {
      Region::rect(
        r.x.round() as i32,
        r.y.round() as i32,
        r.width.ceil() as u32,
        r.height.ceil() as u32,
      )
      .radius(radius)
    })
  }
}

/// Combines several rounded rectangles into one blur/mask region.
pub fn union_region(rects: &[Rect], radius: f32) -> Option<Region> {
  let mut out: Option<Region> = None;
  for r in rects {
    if r.width <= 0.0 || r.height <= 0.0 {
      continue;
    }
    let reg = Region::rect(
      r.x.round() as i32,
      r.y.round() as i32,
      r.width.ceil() as u32,
      r.height.ceil() as u32,
    )
    .radius(radius);
    out = Some(match out {
      Some(prev) => prev.union(reg),
      None => reg,
    });
  }
  out
}

/// Which way a panel slides while it reveals.
#[derive(Clone, Copy)]
pub enum Slide {
  Top,
  Bottom,
}

/// Mirrors `PanelWindow::popover`'s own `shown` animation so decorations
/// that move with the panel (the blur/mask region, content fade) land
/// exactly on the translated card.
pub fn reveal_shown(
  cx: &Cx,
  open: Signal<bool>,
  rect: Signal<Rect>,
  reveal: Reveal,
) -> ReadSignal<f32> {
  cx.animate(
    move || if open.get() && rect.with(|r| r.width > 0.0) { 1.0 } else { 0.0 },
    move || if open.get_untracked() { reveal.enter } else { reveal.exit },
  )
}

/// A rounded blur/pointer region that follows the panel's own reveal
/// animation, so the frosted backdrop travels with the card instead of
/// staying behind at its resting place while the panel slides in or out.
pub fn sliding_region(
  cx: &Cx,
  open: Signal<bool>,
  rect: Signal<Rect>,
  slide: Slide,
  reveal: Reveal,
  radius: f32,
  bottom_pad: f32,
) -> impl Fn() -> Option<Region> + 'static {
  let shown = reveal_shown(cx, open, rect, reveal);
  move || {
    let r = rect.get();
    if r.width <= 0.0 || r.height <= 0.0 {
      // Before the first layout the window has no measured card yet. An
      // empty region keeps its whole surface from briefly taking pointer
      // input away from the bar beneath it (which would drop hover until
      // the pointer moved again).
      return Some(Region::empty());
    }
    let hidden = 1.0 - shown.get();
    // The popover translates the whole padded body by its height. The card
    // starts r.y below the window top, with PAD_BOTTOM below it.
    let body_h = r.height + r.y + bottom_pad;
    let dy = match slide {
      Slide::Top => -hidden * body_h,
      Slide::Bottom => hidden * body_h,
    };
    let mut y = r.y + dy;
    let mut h = r.height;
    if matches!(slide, Slide::Top) {
      // While a top drawer is sliding in or out its card passes over the
      // bar row. Keep its pointer region below the bar so the bar keeps
      // its hover state and stays clickable, matching Warm Moon.
      let cut = top() as f32;
      let bottom = y + h;
      if bottom <= cut {
        return Some(Region::empty());
      }
      if y < cut {
        h = bottom - cut;
        y = cut;
      }
    }
    Some(
      Region::rect(
        r.x.round() as i32,
        y.round() as i32,
        r.width.ceil() as u32,
        h.ceil() as u32,
      )
      .radius(radius),
    )
  }
}

/// Base settings for every panel window.
pub fn base(output: &Output) -> PanelWindow {
  PanelWindow::new(output)
    .layer(Layer::Top)
    .exclusive_zone(-1)
    .fit_content(true)
    .namespace("warm-moon-panel")
    .style(move || Style::new().font(sans(14.0)).color(text()))
}

/// A panel hanging under the bar at the top right.
pub fn top_right(output: &Output, content: impl Widget + 'static) -> PanelWindow {
  base(output)
    .anchors(Edge::Top | Edge::Right)
    .margins(move || Margins::new(top(), EDGE, 0, 0))
    .child(content)
}

/// A panel hanging under the bar centred on the monitor.
pub fn top_center(output: &Output, content: impl Widget + 'static) -> PanelWindow {
  base(output)
    .anchors(Edge::Top)
    .margins(move || Margins::new(top(), 0, 0, 0))
    .child(content)
}

/// Centred panel under the bar, with padded room for its shadow, a rounded
/// blur region and a pointer mask limited to the rounded card.
pub fn top_center_blur(
  cx: &Cx,
  open: Signal<bool>,
  output: &Output,
  content: impl Widget + 'static,
  rect: Signal<Rect>,
  radius: f32,
) -> PanelWindow {
  base(output)
    .anchors(Edge::Top | Edge::Left | Edge::Right)
    .margins(Margins::new(0, 0, 0, 0))
    .blur(sliding_region(cx, open, rect, Slide::Top, CONTROL, radius, PAD_BOTTOM as f32))
    .mask(sliding_region(cx, open, rect, Slide::Top, CONTROL, radius, PAD_BOTTOM as f32))
    .child(
      Row::new()
        .justify(Justify::Center)
        .align(Align::Start)
        .style(move || {
          Style::new()
            .padding_top(top().max(0) as u32)
            .padding_bottom(PAD_BOTTOM)
            .padding_left(PAD_SIDE)
            .padding_right(PAD_SIDE)
        })
        .child(content),
    )
}

/// Top-right panel under the bar, with padded room for its shadow, a rounded
/// blur region and a pointer mask limited to the rounded card.
pub fn top_right_blur(
  cx: &Cx,
  open: Signal<bool>,
  output: &Output,
  content: impl Widget + 'static,
  rect: Signal<Rect>,
  radius: f32,
  reveal: Reveal,
) -> PanelWindow {
  base(output)
    .anchors(Edge::Top | Edge::Right)
    .margins(move || Margins::new(0, 0, 0, 0))
    .blur(sliding_region(cx, open, rect, Slide::Top, reveal, radius, PAD_BOTTOM as f32))
    .mask(sliding_region(cx, open, rect, Slide::Top, reveal, radius, PAD_BOTTOM as f32))
    .child(
      Row::new()
        .justify(Justify::End)
        .align(Align::Start)
        .style(move || {
          // Start the window at the screen's top edge so the panel slides
          // in and out from there rather than from a gap below it; the top
          // padding keeps the resting card below the bar.
          Style::new()
            .padding_top(top().max(0) as u32)
            .padding_bottom(PAD_BOTTOM)
            .padding_left(PAD_SIDE)
            .padding_right(PAD_RIGHT)
        })
        .child(content),
    )
}

/// Transparent click catcher below the bar for the single-bar embedded
/// Control Center and Clipboard drawers. The bar layer stays above it, so
/// clicks on the bar and the drawer reach the bar window while clicks below
/// dismiss the open drawer.
pub fn single_drawer_catcher(
  cx: &Cx,
  output: &Output,
  control: Signal<bool>,
  clipboard: Signal<bool>,
) -> PanelWindow {
  let info = cx.output_info(output.name());
  let no_grab = cx.signal(false);
  let mask = move || {
    let top_strip = top().max(0) as u32;
    let (w, h) = info.with(|i| {
      i.as_ref()
        .map_or((1920, 1080), |i| (i.width, i.height))
    });
    Some(Region::rect(
      0,
      top_strip as i32,
      w,
      h.saturating_sub(top_strip).max(1),
    ))
  };
  PanelWindow::new(output)
    .anchors(Edge::Top | Edge::Bottom | Edge::Left | Edge::Right)
    .exclusive_zone(-1)
    .layer(Layer::Top)
    .namespace("warm-moon-drawer-catcher")
    .keyboard_focus(KeyboardFocus::None)
    .focus_grab(no_grab)
    .mask(mask)
    .child(
      Button::new(Stack::new())
        .style(Style::new().left(0.0).right(0.0).top(0.0).bottom(0.0))
        .cursor(CursorShape::Default)
        .accessible_name("Close panel")
        .on_any_press(move |_, _| {
          control.set(false);
          clipboard.set(false);
        }),
    )
}

pub fn close_all(cx: &Cx) {
  state::shell(cx).close_all();
}

pub fn panel_is_open(sh: Shell, which: Panel) -> bool {
  sh.panel(which).get_untracked()
}
