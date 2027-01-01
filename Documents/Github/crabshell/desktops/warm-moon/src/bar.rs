//! The floating top bar: workspace dots on the left, music and the clock in
//! the middle, status glyphs on the right. The Bar Layout settings switch
//! between one full-width bar, separated floating pills, and a flush bar,
//! and control its height, radius, shadow, gaps and reserved screen space.

use crate::calendar;
use crate::cc;
use crate::clipboard;
use crate::config;
use crate::menus;
use crate::music;
use crate::osd;
use crate::panels;
use crate::state::{self, Panel};
use crate::theme::*;
use crabshell::prelude::*;

// Nerd Font glyphs used by Warm Moon's bar, with the same codepoints.
const GLYPH_BLUETOOTH: &str = "\u{f00af}";
const GLYPH_CLIPBOARD: &str = "\u{f07f}";
const GLYPH_VOLUME: &str = "\u{f057e}";
const GLYPH_VOLUME_MUTED: &str = "\u{f0e08}";
const GLYPH_ETHERNET: &str = "\u{f1483}";
const GLYPH_WIFI_OFF: &str = "\u{f092e}";
const GLYPH_WIFI_WEAK: &str = "\u{f091f}";
const GLYPH_WIFI_FAIR: &str = "\u{f0922}";
const GLYPH_WIFI_GOOD: &str = "\u{f0925}";
const GLYPH_WIFI_GREAT: &str = "\u{f0928}";
const GLYPH_WIFI_UNKNOWN: &str = "\u{f092f}";
const GLYPH_POWER: &str = "\u{23fb}";

fn isz(base: f32, scale: f32) -> u32 {
  (base * scale).round().max(8.0) as u32
}

fn up(base: f32, scale: f32) -> u32 {
  (base * scale).round().max(0.0) as u32
}

/// The shared drop shadow with its alpha scaled to `alpha` (0..=255).
fn shadow_with(alpha: u8) -> Option<Shadow> {
  (alpha > 0).then(|| Shadow::new(0.0, 5.0, 26.0, Color::rgba(0, 0, 0, alpha)).cut_out())
}

/// Shadow of the date pill fading out as the calendar takes over.
fn fading_shadow(factor: f32) -> Option<Shadow> {
  shadow_with((0x59 as f32 * (1.0 - factor.clamp(0.0, 1.0))).round() as u8)
}

/// Shadow of the calendar card, matching the date pill's shadow as the
/// panel takes over.
fn arriving_shadow(factor: f64) -> Option<Shadow> {
  shadow_with((0x59 as f64 * factor.clamp(0.0, 1.0)).round() as u8)
}

fn attached_pill_radius(rect: Rect, radius: f32) -> f32 {
  radius.min(rect.width.min(rect.height) * 0.5).max(0.0)
}

/// A separated bar attached to the top edge: flat top corners flare outward
/// with concave arcs of `radius` where the bar joins the screen edge, while
/// the bottom corners stay rounded with the same radius.
fn attached_pill_path(rect: Rect, radius: f32) -> Path {
  let x = rect.x;
  let y = rect.y;
  let w = rect.width;
  let h = rect.height;
  let r = attached_pill_radius(rect, radius);
  if r <= 0.0 {
    return Path::rect(rect);
  }
  let pt = |x: f32, y: f32| Point::new(x, y);
  Path::new()
    .move_to(pt(x - r, y))
    .line_to(pt(x + w + r, y))
    .arc(pt(x + w + r, y + r), r, -90.0, -90.0)
    .line_to(pt(x + w, y + h - r))
    .arc(pt(x + w - r, y + h - r), r, 0.0, 90.0)
    .line_to(pt(x + r, y + h))
    .arc(pt(x + r, y + h - r), r, 90.0, 90.0)
    .line_to(pt(x, y + r))
    .arc(pt(x - r, y + r), r, 0.0, -90.0)
    .close()
}

fn push_outline_arc(
  points: &mut Vec<Point>,
  center: Point,
  radius: f32,
  start: f32,
  sweep: f32,
) {
  const STEPS: u32 = 12;
  for step in 0..=STEPS {
    let angle = (start + sweep * step as f32 / STEPS as f32).to_radians();
    let point = Point::new(
      center.x + radius * angle.cos(),
      center.y + radius * angle.sin(),
    );
    if points.last().is_none_or(|last| {
      (last.x - point.x).abs() > 1e-4 || (last.y - point.y).abs() > 1e-4
    }) {
      points.push(point);
    }
  }
}

fn attached_pill_outline(rect: Rect, r: f32) -> Vec<Point> {
  let x = rect.x;
  let y = rect.y;
  let w = rect.width;
  let h = rect.height;
  if r <= 0.0 {
    return vec![
      Point::new(x, y),
      Point::new(x + w, y),
      Point::new(x + w, y + h),
      Point::new(x, y + h),
    ];
  }
  let mut points = vec![Point::new(x - r, y), Point::new(x + w + r, y)];
  push_outline_arc(&mut points, Point::new(x + w + r, y + r), r, -90.0, -90.0);
  points.push(Point::new(x + w, y + h - r));
  push_outline_arc(
    &mut points,
    Point::new(x + w - r, y + h - r),
    r,
    0.0,
    90.0,
  );
  push_outline_arc(
    &mut points,
    Point::new(x + r, y + h - r),
    r,
    90.0,
    90.0,
  );
  push_outline_arc(&mut points, Point::new(x - r, y + r), r, 0.0, -90.0);
  if points.len() > 1 {
    let first = points[0];
    let last = *points.last().unwrap_or(&first);
    if (first.x - last.x).abs() < 0.01 && (first.y - last.y).abs() < 0.01 {
      points.pop();
    }
  }
  points
}

fn offset_outline_path(points: &[Point], distance: f32) -> Path {
  if points.len() < 3 {
    return Path::new();
  }
  let unit = |a: Point, b: Point| {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-6 {
      (0.0, 0.0)
    } else {
      (dx / len, dy / len)
    }
  };
  let count = points.len();
  let mut path = Path::new();
  for (index, &point) in points.iter().enumerate() {
    let previous = points[(index + count - 1) % count];
    let next = points[(index + 1) % count];
    let incoming = unit(previous, point);
    let outgoing = unit(point, next);
    let normal_in = (incoming.1, -incoming.0);
    let normal_out = (outgoing.1, -outgoing.0);
    let denominator = 1.0 + normal_in.0 * normal_out.0 + normal_in.1 * normal_out.1;
    let (offset_x, offset_y) = if denominator > 1e-4 {
      (
        (normal_in.0 + normal_out.0) / denominator,
        (normal_in.1 + normal_out.1) / denominator,
      )
    } else if incoming == (0.0, 0.0) {
      normal_out
    } else {
      normal_in
    };
    let placed = Point::new(
      point.x + offset_x * distance,
      point.y + offset_y * distance,
    );
    path = if index == 0 {
      path.move_to(placed)
    } else {
      path.line_to(placed)
    };
  }
  path.close()
}

fn paint_attached_pill(pen: &mut Pen, rect: Rect, radius: f64, shadow: bool) {
  if rect.width <= 0.0 || rect.height <= 1.0 {
    return;
  }
  let r = attached_pill_radius(rect, radius as f32);
  let body = attached_pill_path(rect, r);
  if shadow {
    let outline = attached_pill_outline(rect, r);
    for (reach, alpha) in [(9.0, 6_u8), (5.5, 9), (3.0, 12), (1.25, 16)] {
      let outer = offset_outline_path(&outline, reach);
      let ring = outer.append(&body).fill_rule(FillRule::EvenOdd);
      pen.fill(&ring, Color::rgba(0x2b, 0x1a, 0x16, alpha));
    }
  }
  pen.fill(&body, shell_bg());
  let border = bar_border();
  if border.a > 0 {
    pen.stroke(&body, &Stroke::new(1.0, border));
  }
}

fn attached_pill_region(rect: Rect, radius: f64) -> Option<Region> {
  let w = rect.width as f64;
  let h = rect.height as f64;
  if w <= 0.0 || h <= 0.0 {
    return None;
  }
  let r = radius.clamp(0.0, w.min(h) * 0.5);
  let x = rect.x as f64;
  let y = rect.y.round() as i32;
  let rows = h.ceil() as i32;
  let mut out: Option<Region> = None;
  for row in 0..rows {
    let py = row as f64 + 0.5;
    let (left, right) = if r > 0.0 && py < r {
      let inset = r - (r * r - (r - py) * (r - py)).max(0.0).sqrt();
      (x - inset, x + w + inset)
    } else if r > 0.0 && py > h - r {
      let dist = h - py;
      let inset = r - (r * r - (r - dist) * (r - dist)).max(0.0).sqrt();
      (x + inset, x + w - inset)
    } else {
      (x, x + w)
    };
    let x0 = left.floor() as i32;
    let x1 = right.ceil() as i32;
    if x1 <= x0 {
      continue;
    }
    let strip = Region::rect(x0, y + row, (x1 - x0) as u32, 1);
    out = Some(match out {
      Some(previous) => previous.union(strip),
      None => strip,
    });
  }
  out
}

/// Which embedded drawer owns the bar silhouette and canvas for this frame.
fn pick_music_drawer(cal: calendar::DrawerFrame, music: calendar::DrawerFrame) -> bool {
  music.active && (music.opens || !cal.active || music.progress >= cal.progress)
}

fn active_drawer(frames: &[calendar::DrawerFrame]) -> calendar::DrawerFrame {
  let mut best: Option<calendar::DrawerFrame> = None;
  for &f in frames {
    if !f.active {
      continue;
    }
    best = Some(match best {
      None => f,
      Some(current) => {
        if (f.opens && !current.opens)
          || (f.opens == current.opens && f.progress > current.progress)
        {
          f
        } else {
          current
        }
      }
    });
  }
  best.unwrap_or(frames[0])
}

pub fn bar(cx: &Cx, output: &Output) -> PanelWindow {
  let single_rect = cx.signal(Rect::default());
  let left_rect = cx.signal(Rect::default());
  let music_rect = cx.signal(Rect::default());
  let center_rect = cx.signal(Rect::default());
  let clipboard_rect = cx.signal(Rect::default());
  let right_rect = cx.signal(Rect::default());
  let clock_rect = cx.signal(Rect::default());

  let players = cx.mpris().players();
  let music_shown = cx.memo(move || {
    players.with(|all| all.iter().any(|p| p.status != PlaybackStatus::Stopped))
  });

  let monitor = output.name();
  let cal_open = state::shell(cx).panel(Panel::Calendar);
  let mus_open = state::shell(cx).panel(Panel::Music);
  let cc_open = state::shell(cx).panel(Panel::Control);
  let clip_open = state::shell(cx).panel(Panel::Clipboard);
  let frame = calendar::controller(
    cx,
    cal_open,
    monitor.clone(),
    center_rect,
    clock_rect,
    single_rect,
  );
  let music_frame = music::controller(
    cx,
    mus_open,
    monitor.clone(),
    music_rect,
    single_rect,
  );
  let cc_frame = cc::controller(cx, cc_open, monitor.clone(), right_rect, single_rect);
  let clip_frame = clipboard::controller(
    cx,
    clip_open,
    monitor.clone(),
    right_rect,
    single_rect,
  );
  let volume = osd::controller(cx, monitor.clone(), center_rect, clock_rect, single_rect);
  // The date bar's drawer surface is shared by the calendar and the transient
  // volume OSD; explicit bar drawers win while they are open.
  let volume_eff = cx.memo(move || {
    let mut f = volume.frame.get();
    if frame.get().active
      || music_frame.get().active
      || cc_frame.get().active
      || clip_frame.get().active
    {
      f.active = false;
      f.content_alpha = 0.0;
      f.progress = 0.0;
      f.opens = false;
      f.done = false;
      f.shadow_factor = 0.0;
    }
    f
  });
  let center_frame = cx.memo(move || {
    let cal = frame.get();
    if cal.active {
      cal
    } else {
      volume_eff.get()
    }
  });
  let drawer = cx.memo(move || {
    active_drawer(&[
      frame.get(),
      music_frame.get(),
      volume_eff.get(),
      cc_frame.get(),
      clip_frame.get(),
    ])
  });

  let key = cx.memo(move || format!("{:?}|{:?}", config::bar(), config::palette()));

  // Blur and pointer region: the bar's pills, plus the calendar card while
  // it is revealing. In split layout the centre pill is replaced by the
  // card, so it isn't counted twice.
  let region = cx.memo(move || {
    let b = config::bar();
    let cf = frame.get();
    let mf = music_frame.get();
    let pick_music = pick_music_drawer(cf, mf);
    let f = drawer.get();
    let radius = b.radius;
    let panel = if f.active {
      calendar::panel_region(&f)
    } else {
      None
    };
    let mut out = if b.split && b.concave {
      let cf = frame.get();
      let mf = music_frame.get();
      let ve = volume_eff.get();
      let mut rects = vec![left_rect.get()];
      if music_shown.get() && !mf.active {
        rects.push(music_rect.get());
      }
      if !(cf.active || ve.active) {
        rects.push(center_rect.get());
      }
      rects.push(clipboard_rect.get());
      rects.push(right_rect.get());
      let mut out: Option<Region> = None;
      for rect in rects {
        if let Some(region) = attached_pill_region(rect, radius as f64) {
          out = Some(match out {
            Some(previous) => previous.union(region),
            None => region,
          });
        }
      }
      out
    } else {
      let rects = if b.split {
        let mut rects = vec![left_rect.get()];
        if music_shown.get() && !(pick_music && panel.is_some()) {
          rects.push(music_rect.get());
        }
        rects.push(clipboard_rect.get());
        rects.push(right_rect.get());
        if !(!pick_music && f.active && panel.is_some()) {
          rects.push(center_rect.get());
        }
        rects
      } else {
        vec![single_rect.get()]
      };
      panels::union_region(&rects, radius)
    };
    if let Some(extra) = panel {
      out = Some(match out {
        Some(prev) => prev.union(extra),
        None => extra,
      });
    }
    out
  });
  let blur = move || region.get();
  let mask = move || Some(region.get().unwrap_or_else(Region::empty));

  // The soft shadow of the calendar card in split layout. Cut out under
  // the box so the translucent fill never shows shadow through itself.
  // In single-bar layout the canvas paints the body's shadow around the
  // bar+panel+fillet outline instead (see `calendar::paint`).
  let shadow_visible = move || {
    let b = config::bar();
    b.split && b.shadow && drawer.with(|f| f.active && calendar::card_shadow_factor(f) > 0.001)
  };
  let card_shadow_box = Stack::new().style(move || {
    let f = drawer.get();
    let b = config::bar();
    let g = &f.geom.panel;
    let mut st = Style::new()
      .left(g.x as f32)
      .top(g.y as f32)
      .width(g.width as f32)
      .height(g.height as f32)
      .radius(g.radius as f32)
      .background(CLEAR);
    if b.shadow && let Some(shadow) = arriving_shadow(calendar::card_shadow_factor(&f)) {
      st = st.shadow(shadow);
    }
    st
  });
  let card_shadow = Stack::new()
    .visible(shadow_visible)
    .style(move || {
      let f = drawer.get();
      let b = config::bar();
      Style::new()
        .left(0.0)
        .top(0.0)
        .width(f.geom.window_width as f32)
        .height(calendar::window_height(b) as f32)
        .clip(true)
    })
    .child(card_shadow_box);

  // The bar body painted under the bar content. In single-bar layout this
  // also paints the bar background around it as one silhouette, so
  // translucent layers never stack. Attached separated bars paint one
  // concave-flared silhouette per pill in the same canvas.
  let surface = Canvas::new(move |pen| {
    let b = config::bar();
    let f = drawer.get();
    if b.split && b.concave {
      let shadow = b.shadow;
      let radius = b.radius as f64;
      let cf = frame.get();
      let mf = music_frame.get();
      let ve = volume_eff.get();
      let mut rects = vec![left_rect.get()];
      if music_shown.get() && !mf.active {
        rects.push(music_rect.get());
      }
      if !(cf.active || ve.active) {
        rects.push(center_rect.get());
      }
      rects.push(clipboard_rect.get());
      rects.push(right_rect.get());
      for rect in rects {
        paint_attached_pill(pen, rect, radius, shadow);
      }
      if f.active {
        calendar::paint(pen, &f);
      }
    } else {
      calendar::paint(pen, &f);
    }
  })
  .style(Style::new());

  let content = Row::new()
    .align(Align::Start)
    .style(move || {
      let b = config::bar();
      Style::new()
        .padding_top(b.vertical_gap.round().max(0.0) as u32)
        .padding_left(b.horizontal_gap.round().max(0.0) as u32)
        .padding_right(b.horizontal_gap.round().max(0.0) as u32)
    })
    .children_keyed(
      move || vec![key.get()],
      |k: &String| k.clone(),
      move |cx, _| {
        let b = config::bar();
        let scale = (b.height / 40.0).clamp(0.6, 1.8);
        let left = workspaces(cx, monitor.clone(), scale);
        let (music, music_hover) = music_pill(cx, scale);
        let clock = clock(cx, scale, clock_rect, center_frame);
        let status = status(cx, scale);
        let tray = crate::tray::tray(cx, scale);

        let inner = if b.split {
          let pill = move |pad_h: u32| {
            let b = config::bar();
            let edge = b.split && b.concave;
            let mut st = if edge {
              Style::new()
                .background(CLEAR)
                .radius(b.radius)
                .border(1.0, CLEAR)
                .color(text())
                .font(sans(14.0))
            } else {
              bar_style()
            };
            st = st
              .height(b.height.round().max(1.0))
              .padding(0, pad_h);
            if b.shadow && !edge {
              st = st.shadow(SHADOW);
            }
            st
          };
          let p = up(10.0, scale);
          let pill_gap = if b.concave {
            up(10.0, scale).max((b.radius * 2.0 + 4.0).round() as u32)
          } else {
            up(10.0, scale)
          };
          Row::new()
            .align(Align::Center)
            .style(move || {
              Style::new()
                .grow(1.0)
                .basis(0.0)
                .height(config::bar().height.max(1.0))
            })
            .child(
              Row::new()
                .style(move || Style::new().grow(1.0).basis(0.0))
                .align(Align::Center)
                .gap(pill_gap)
                .child(
                  Row::new()
                    .geometry(left_rect)
                    .align(Align::Center)
                    .style(move || pill(p))
                    .child(left),
                )
                .child(
                  Row::new()
                    .geometry(music_rect)
                    .align(Align::Center)
                    .style(move || {
                      let b = config::bar();
                      let f = music_frame.get();
                      let edge = b.split && b.concave;
                      let mut st = if f.active {
                        Style::new()
                          .background(CLEAR)
                          .radius(b.radius)
                          .border(1.0, CLEAR)
                          .color(text())
                          .font(sans(14.0))
                      } else if music_hover.get() {
                        if edge {
                          Style::new()
                            .background(accent().with_alpha(0.18))
                            .radius(b.radius)
                            .border(1.0, CLEAR)
                            .color(text())
                            .font(sans(14.0))
                        } else {
                          let base = shell_bg();
                          let mixed = base.mix(accent(), 0.18);
                          let bg = Color::rgba(mixed.r, mixed.g, mixed.b, base.a);
                          Style::new()
                            .background(bg)
                            .radius(b.radius)
                            .border(1.0, bar_border())
                            .color(text())
                            .font(sans(14.0))
                        }
                      } else if edge {
                        Style::new()
                          .background(CLEAR)
                          .radius(b.radius)
                          .border(1.0, CLEAR)
                          .color(text())
                          .font(sans(14.0))
                      } else {
                        bar_style()
                      };
                      st = st.height(b.height.round().max(1.0)).padding(0, 0);
                      if f.active {
                        let center = f.geom.panel.x + f.geom.panel.width / 2.0;
                        let pill_center = f.geom.closed_x + f.geom.closed_w / 2.0;
                        st = st.translate((center - pill_center) as f32, 0.0);
                      }
                      if b.shadow && !edge {
                        if f.active {
                          if let Some(shadow) = fading_shadow(f.shadow_factor as f32) {
                            st = st.shadow(shadow);
                          }
                        } else {
                          st = st.shadow(SHADOW);
                        }
                      }
                      st
                    })
                    .visible(move || music_shown.get())
                    .child(music),
                ),
            )
            .child(
              Row::new()
                .geometry(center_rect)
                .align(Align::Center)
                .style(move || {
                  let b = config::bar();
                  let f = center_frame.get();
                  let edge = b.split && b.concave;
                  // While the calendar or volume drawer is revealing, the
                  // canvas owns this pill's fill and border, and the shadow
                  // hands over to the drawer card's shadow widget.
                  let mut st = if f.active || edge {
                    Style::new()
                      .background(CLEAR)
                      .radius(b.radius)
                      .border(1.0, CLEAR)
                      .color(text())
                      .font(sans(14.0))
                  } else {
                    bar_style()
                  };
                  st = st.height(b.height.round().max(1.0)).padding(0, p);
                  if b.shadow && !edge {
                    if f.active {
                      if let Some(shadow) = fading_shadow(f.shadow_factor as f32) {
                        st = st.shadow(shadow);
                      }
                    } else {
                      st = st.shadow(SHADOW);
                    }
                  }
                  st
                })
                .child(clock),
            )
            .child(
              Row::new()
                .style(move || Style::new().grow(1.0).basis(0.0))
                .justify(Justify::End)
                .align(Align::Center)
                .gap(pill_gap)
                .child(
                  Row::new()
                    .geometry(clipboard_rect)
                    .align(Align::Center)
                    .gap(up(2.0, scale))
                    .style(move || pill(p))
                    .child(tray)
                    .child(clipboard_button(cx, scale)),
                )
                .child(
                  Row::new()
                    .geometry(right_rect)
                    .align(Align::Center)
                    .style(move || pill(p))
                    .child(status),
                ),
            )
        } else {
          Row::new()
            .geometry(single_rect)
            .style(move || {
              // The canvas owns the single-bar body: its fill, border and
              // caelestia-ink ring shadow around the bar alone (closed) or
              // the bar+calendar silhouette with junction fillets (open).
              let b = config::bar();
              Style::new()
                .background(CLEAR)
                .radius(b.radius)
                .border(1.0, CLEAR)
                .color(text())
                .font(sans(14.0))
                .height(b.height.round().max(1.0))
                .padding(0, up(12.0, scale))
                .grow(1.0)
                .basis(0.0)
            })
            .gap(up(6.0, scale))
            .align(Align::Center)
            .child(
              Row::new()
                .style(move || Style::new().grow(1.0).basis(0.0))
                .gap(up(4.0, scale))
                .align(Align::Center)
                .child(left)
                .child(
                  Row::new()
                    .geometry(music_rect)
                    .align(Align::Center)
                    .style(move || {
                      let f = music_frame.get();
                      let mut st = Style::new();
                      if f.active {
                        let center = f.geom.panel.x + f.geom.panel.width / 2.0;
                        let pill_center = f.geom.closed_x + f.geom.closed_w / 2.0;
                        // Split panels grow in width, so their center already
                        // moves with the animation. Single-bar panels keep
                        // their final width immediately, so follow the drawer
                        // progress to slide the music pill to its new center.
                        let slide = if f.geom.split { 1.0 } else { f.progress as f32 };
                        st = st.translate(((center - pill_center) as f32) * slide, 0.0);
                      } else if music_hover.get() {
                        st = st
                          .background(accent().with_alpha(0.18))
                          .radius((10.0 * scale).max(4.0));
                      }
                      st
                    })
                    .child(music),
                ),
            )
            .child(clock)
            .child(
              Row::new()
                .style(move || Style::new().grow(1.0).basis(0.0))
                .justify(Justify::End)
                .align(Align::Center)
                .gap(up(2.0, scale))
                .child(tray)
                .child(
                  Row::new()
                    .geometry(clipboard_rect)
                    .align(Align::Center)
                    .child(clipboard_button(cx, scale)),
                )
                .child(
                  Row::new()
                    .geometry(right_rect)
                    .align(Align::Center)
                    .child(status),
                ),
            )
        };
        Button::new(inner)
          .accessible_name("Bar — right-click for settings")
          .cursor(CursorShape::Default)
          .style(move || Style::new().grow(1.0).basis(0.0))
          .on_right_click(|cx| menus::bar_menu(cx))
      },
    );

  let calendar_content = calendar::content(cx, cal_open, frame);
  let music_content = music::content(cx, music_frame);
  let cc_content = cc::content(cx, cc_frame);
  let clipboard_content = clipboard::content(cx, clip_open, clip_frame);
  let volume_content = osd::content(
    cx,
    osd::VolumeDrawer {
      frame: volume_eff,
      volume: volume.volume,
      muted: volume.muted,
    },
  );
  let key_open = cx.signal(false);
  let grab_open = cx.signal(false);
  cx.effect(move || {
    let calendar_or_music = cal_open.get() || mus_open.get();
    key_open.set(
      calendar_or_music
        || (!config::bar().split && (cc_open.get() || clip_open.get())),
    );
    grab_open.set(calendar_or_music);
  });
  let catcher_active = cx.memo(move || {
    !config::bar().split && (cc_open.get() || clip_open.get())
  });
  let catcher_output = output.clone();
  cx.lazy_window(
    move || catcher_active.get(),
    move |cx| panels::single_drawer_catcher(cx, &catcher_output, cc_open, clip_open),
  );

  PanelWindow::new(output)
    .anchors(Edge::Top | Edge::Left | Edge::Right)
    .margins(Margins::new(0, 0, 0, 0))
    // The surface always has room for the expanded calendar and its liquid
    // overshoot, so revealing never has to resize the layer surface.
    .height(move || calendar::window_height(config::bar()))
    .exclusive_zone(move || {
      let b = config::bar();
      if b.reserve {
        (b.vertical_gap + b.height + b.reserve_gap).round() as i32
      } else {
        0
      }
    })
    .layer(Layer::Top)
    .namespace("warm-moon-bar")
    .style(move || Style::new())
    .blur(blur)
    .mask(mask)
    .keyboard_focus(move || {
      if key_open.get() {
        KeyboardFocus::Exclusive
      } else {
        KeyboardFocus::None
      }
    })
    .focus_grab(grab_open)
    .on_key(move |_cx, event| {
      if event.key == Key::Escape {
        if cal_open.get_untracked() {
          cal_open.set(false);
          return true;
        }
        if mus_open.get_untracked() {
          mus_open.set(false);
          return true;
        }
        if !config::bar().split {
          if cc_open.get_untracked() {
            cc_open.set(false);
            return true;
          }
          if clip_open.get_untracked() {
            clip_open.set(false);
            return true;
          }
        }
      }
      false
    })
    .child(
      Stack::new()
        .child(card_shadow)
        .child(surface)
        .child(content)
        .child(calendar_content)
        .child(music_content)
        .child(cc_content)
        .child(clipboard_content)
        .child(volume_content),
    )
}

/// How long the active workspace pill takes to slide between workspaces,
/// and the points in that slide where the liquid's head and tail move,
/// matching Warm Moon's bar animation.
const WORKSPACE_SLIDE_MS: u32 = 360;
const WORKSPACE_GOO_LEAD: f32 = 0.66;
const WORKSPACE_GOO_TAIL_START: f32 = 0.34;

/// Warm Moon's `ease_in_out_cubic` for the workspace slide.
fn ease_in_out_cubic(t: f32) -> f32 {
  let t = t.clamp(0.0, 1.0);
  if t < 0.5 {
    4.0 * t * t * t
  } else {
    let f = -2.0 * t + 2.0;
    1.0 - f * f * f / 2.0
  }
}

/// Existing workspaces on this monitor as dots; the active one stretches
/// into a pill in the accent colour. The pill slides between workspaces with
/// Warm Moon's liquid head/tail timing and overshoot while keeping the pill
/// shape.
fn workspaces(cx: &Cx, monitor: String, scale: f32) -> Stack {
  let all = cx.hyprland().workspaces_on(&monitor);
  let mine = cx.memo(move || {
    let mut mine: Vec<_> = all.with(|all| all.iter().filter(|w| !w.is_special()).cloned().collect());
    mine.sort_by_key(|w| w.number().unwrap_or(i64::MAX as _));
    mine
  });
  let dot_h = (8.0 * scale).round().max(4.0);
  let dot_w = 8.0 * scale;
  let dot_r = (dot_h / 2.0).max(2.0);
  let pill_w = 20.0 * scale;
  let half_pill = pill_w / 2.0;
  let slot_w = 20.0 * scale;
  let outer_pad = up(5.0, scale);
  let outer = outer_pad as f32;
  let pad_v = up(6.0, scale);
  let ws_h = dot_h + 2.0 * pad_v as f32;

  let initial = mine
    .get_untracked()
    .iter()
    .position(|w| w.active)
    .unwrap_or(0) as f32;
  let from = cx.signal(initial);
  let to = cx.signal(initial);
  let slide = cx.animation_controller(Transition::new(WORKSPACE_SLIDE_MS).easing(Easing::Linear));
  let progress = slide.progress();
  cx.effect(move || {
    let Some(index) = mine.with(|list| list.iter().position(|w| w.active)) else {
      return;
    };
    let index = index as f32;
    let target = to.get_untracked();
    if (index - target).abs() <= 0.001 {
      return;
    }
    let p = progress.get_untracked().clamp(0.0, 1.0);
    let start = from.get_untracked();
    let current = start + (target - start) * ease_in_out_cubic(p);
    from.set(current);
    to.set(index);
    slide.seek(0.0);
    slide.play();
  });

  let paint = Canvas::new(move |pen| {
    let list = mine.get();
    if list.is_empty() {
      return;
    }
    let max_i = (list.len() - 1) as f32;
    let from_i = from.get().clamp(0.0, max_i);
    let to_i = to.get().clamp(0.0, max_i);
    let center_x = |index: f32| outer + slot_w * (index + 0.5);
    let from_x = center_x(from_i);
    let to_x = center_x(to_i);
    let delta = to_x - from_x;
    let direction = if delta < 0.0 { -1.0 } else { 1.0 };
    let p = progress.get().clamp(0.0, 1.0);
    let lead = ease_in_out_cubic((p / WORKSPACE_GOO_LEAD).min(1.0));
    let trail = if p <= WORKSPACE_GOO_TAIL_START {
      0.0
    } else {
      ease_in_out_cubic(((p - WORKSPACE_GOO_TAIL_START) / (1.0 - WORKSPACE_GOO_TAIL_START)).min(1.0))
    };
    let overshoot =
      0.10 * delta.abs().min(40.0 * scale) * (std::f32::consts::PI * p).sin();
    let head_from = from_x + direction * half_pill;
    let head_to = to_x + direction * half_pill;
    let tail_from = from_x - direction * half_pill;
    let tail_to = to_x - direction * half_pill;
    let head_x = head_from + (head_to - head_from) * lead + direction * overshoot;
    let tail_x = tail_from + (tail_to - tail_from) * trail;
    let pill_left = head_x.min(tail_x);
    let pill_right = head_x.max(tail_x);
    let cy = ws_h / 2.0;

    // Every workspace has a dot under the active pill, so when the pill
    // leaves one workspace its dot is already there and the destination
    // dot is covered as the liquid arrives.
    for (i, ws) in list.iter().enumerate() {
      let cx = center_x(i as f32);
      let color = if ws.urgent { danger() } else { faint() };
      let dot = Path::rounded_rect(
        Rect::new(cx - dot_w / 2.0, cy - dot_h / 2.0, dot_w, dot_h),
        dot_r,
      );
      pen.fill(&dot, color);
    }

    let active_color = list.iter().find(|w| w.active).map_or_else(accent, |w| {
      if w.urgent { danger() } else { accent() }
    });
    let width = (pill_right - pill_left).max(0.0);
    if width > 0.01 {
      let pill = Path::rounded_rect(
        Rect::new(pill_left, cy - dot_h / 2.0, width, dot_h),
        dot_r,
      );
      pen.fill(&pill, active_color);
    }
  });

  let buttons = Row::new()
    .align(Align::Center)
    .padding(0, outer_pad)
    .children_keyed(
      move || mine.get(),
      |w| w.name.clone(),
      move |_cx, ws| {
        Button::new(Row::new())
          .accessible_name(move || format!("Workspace {}", ws.with(|w| w.name.clone())))
          .style(move || Style::new().width(slot_w).height(ws_h))
          .hover_style(move || Style::new().background(hover()).radius((10.0 * scale).max(4.0)))
          .on_right_click(|cx| menus::bar_menu(cx))
          .on_click(move |cx| {
            let ws = ws.get_untracked();
            let target = match ws.number() {
              Some(n) => n.to_string(),
              None => format!("name:{}", ws.name),
            };
            cx.hyprland().focus_workspace(&target);
          })
      },
    );

  Stack::new()
    .style(move || {
      let count = mine.with(|list| list.len().max(1)) as f32;
      Style::new()
        .width(2.0 * outer + count * slot_w)
        .height(ws_h)
    })
    .child(buttons)
    .child(paint)
}

fn pill_button(child: impl Widget + 'static, scale: f32) -> Button {
  let pad_v = up(7.0, scale);
  let pad_h = up(9.0, scale);
  let radius = (10.0 * scale).max(4.0);
  Button::new(child)
    .style(move || Style::new().padding(pad_v, pad_h).radius(radius).transition(FADE))
    .hover_style(move || Style::new().background(hover()))
    .pressed_style(move || Style::new().scale(0.95))
    .on_right_click(|cx| menus::bar_menu(cx))
}

/// Warm Moon's `.music_box`: previous, play/pause, stop, next and the
/// scrolling track label, all in Nerd Font glyphs on the music pill.
fn music_pill(cx: &Cx, scale: f32) -> (Row, Signal<bool>) {
  let players = cx.mpris().players();
  let player = cx.memo(move || {
    players.with(|all| {
      all.iter()
        .find(|p| p.status == PlaybackStatus::Playing)
        .or_else(|| all.iter().find(|p| p.status != PlaybackStatus::Stopped))
        .or_else(|| all.first())
        .cloned()
    })
  });
  let shown = cx.memo(move || {
    player.with(|p| p.as_ref().is_some_and(|p| p.status != PlaybackStatus::Stopped))
  });
  let title = cx.memo(move || {
    player.with(|p| p.as_ref().map(music::track_label).unwrap_or_default())
  });
  let playing = move || {
    player.with(|p| {
      p.as_ref()
        .is_some_and(|p| p.status == PlaybackStatus::Playing)
    })
  };
  let id = move || player.with(|p| p.as_ref().map(|p| p.id.clone()).unwrap_or_default());

  let bar_h = config::bar().height.round().max(1.0);
  let side_sz = (20.0 * scale).max(8.0);
  let play_sz = (14.0 * scale).max(8.0);
  let text_sz = (14.0 * scale).max(9.0);
  let item_pad = up(3.0, scale);
  let control_pad = up(6.0, scale);
  let control_style = move || Style::new().height(bar_h).padding(0, control_pad).transition(FADE);

  let prev_hover = cx.signal(false);
  let play_hover = cx.signal(false);
  let stop_hover = cx.signal(false);
  let next_hover = cx.signal(false);
  let label_hover = cx.signal(false);

  let previous = Button::new(
    Text::new(music::MUSIC_GLYPH_PREVIOUS).style(move || {
      Style::new()
        .font(nerd(side_sz))
        .line_height(1.0)
        .color(if prev_hover.get() { muted() } else { highlight() })
    }),
  )
  .accessible_name("Previous")
  .hovered(prev_hover)
  .style(control_style)
  .pressed_style(move || Style::new().scale(0.95))
  .on_click(move |cx| {
    let id = id();
    cx.mpris().previous(&id);
  });

  let play = Button::new(
    Text::new(move || {
      (if playing() {
        music::MUSIC_GLYPH_PAUSE
      } else {
        music::MUSIC_GLYPH_PLAY
      })
      .to_owned()
    })
    .style(move || {
      Style::new()
        .font(nerd(play_sz))
        .line_height(1.0)
        .color(if play_hover.get() { muted() } else { info() })
    }),
  )
  .accessible_name("Play or pause")
  .hovered(play_hover)
  .style(control_style)
  .pressed_style(move || Style::new().scale(0.95))
  .on_click(move |cx| cx.mpris().play_pause(&id()));

  let stop = Button::new(
    Text::new(music::MUSIC_GLYPH_STOP).style(move || {
      Style::new()
        .font(nerd(play_sz))
        .line_height(1.0)
        .color(if stop_hover.get() { muted() } else { danger() })
    }),
  )
  .accessible_name("Stop")
  .hovered(stop_hover)
  .style(control_style)
  .pressed_style(move || Style::new().scale(0.95))
  .on_click(move |cx| cx.mpris().stop(&id()));

  let next = Button::new(
    Text::new(music::MUSIC_GLYPH_NEXT).style(move || {
      Style::new()
        .font(nerd(side_sz))
        .line_height(1.0)
        .color(if next_hover.get() { muted() } else { highlight() })
    }),
  )
  .accessible_name("Next")
  .hovered(next_hover)
  .style(control_style)
  .pressed_style(move || Style::new().scale(0.95))
  .on_click(move |cx| {
    let id = id();
    cx.mpris().next(&id);
  });

  let max_w = (234.0 * scale).max(40.0);
  let label = Button::new(music::scroll_title(
    cx,
    title,
    playing,
    max_w,
    music::MARQUEE_GAP * scale,
    bar_h,
    text_sz,
  ))
  .accessible_name("Music")
  .hovered(label_hover)
  .style(move || Style::new().height(bar_h).padding(0, item_pad).transition(FADE))
  .on_right_click(|cx| menus::bar_menu(cx))
  .on_click(move |cx| state::toggle(cx, Panel::Music));

  (
    Row::new()
      .align(Align::Center)
      .visible(move || shown.get())
      .padding(0, up(16.0, scale))
      .child(previous)
      .child(play)
      .child(stop)
      .child(next)
      .child(label),
    label_hover,
  )
}

fn clock(
  cx: &Cx,
  scale: f32,
  rect: Signal<Rect>,
  drawer: Memo<calendar::DrawerFrame>,
) -> Button {
  let now = cx.clock(Precision::Minute);
  let text_sz = (14.0 * scale).max(9.0);
  pill_button(
    Text::new(move || now.get().strftime("%a %d %b  %I:%M %p").to_string())
      .style(move || Style::new().font(sans(text_sz)).color(text())),
    scale,
  )
  .geometry(rect)
  .hover_style(move || Style::new().background(if drawer.get().active { CLEAR } else { hover() }))
  .accessible_name("Calendar")
  .on_click(move |cx| state::toggle(cx, Panel::Calendar))
}

/// Wi-Fi/network, volume, Bluetooth, battery and power, using Warm Moon's
/// Nerd Font glyphs, palette colours and order.
fn status(cx: &Cx, scale: f32) -> Row {
  let net = cx.network();
  let wifi_enabled = net.wifi_enabled();
  let wifi_nets = net.wifi_networks();
  let net_devs = net.devices();
  let network_glyph = move || -> &'static str {
    let wired = net_devs.with(|all| {
      all.iter().any(|d| {
        d.kind == NetworkKind::Ethernet && (d.has_link || d.state == NetworkState::Connected)
      })
    });
    if wired {
      return GLYPH_ETHERNET;
    }
    let wifi_state = net_devs.with(|all| {
      all.iter()
        .find(|d| d.kind == NetworkKind::Wifi)
        .map(|d| d.state)
    });
    let Some(wifi_state) = wifi_state else {
      return GLYPH_WIFI_UNKNOWN;
    };
    if !wifi_enabled.get() || wifi_state == NetworkState::Unavailable {
      return GLYPH_WIFI_OFF;
    }
    let strength = wifi_nets.with(|all| all.iter().find(|w| w.connected).map(|w| w.strength));
    match strength {
      Some(signal) if signal <= 30 => GLYPH_WIFI_WEAK,
      Some(signal) if signal <= 59 => GLYPH_WIFI_FAIR,
      Some(signal) if signal <= 80 => GLYPH_WIFI_GOOD,
      Some(_) => GLYPH_WIFI_GREAT,
      None => GLYPH_WIFI_UNKNOWN,
    }
  };

  let sink = cx.audio().default_sink();
  let volume_glyph = move || {
    if sink.with(|s| {
      s.as_ref()
        .is_some_and(|s| s.muted || s.volume_percent == 0)
    }) {
      GLYPH_VOLUME_MUTED
    } else {
      GLYPH_VOLUME
    }
  };
  let battery = cx.upower().display_device();

  let hover_net = cx.signal(false);
  let hover_volume = cx.signal(false);
  let hover_bt = cx.signal(false);
  let hover_power = cx.signal(false);
  let control_hover = cx.memo(move || {
    hover_net.get() || hover_volume.get() || hover_bt.get()
  });

  let sz = isz(17.0, scale);
  let wifi_sz = 20.0 * scale;
  let volume_sz = 22.0 * scale;
  let bt_sz = 20.0 * scale;
  let power_sz = 18.0 * scale;
  let pad_v = up(7.0, scale);
  let pad_h = up(8.0, scale);
  // Nerd Font glyphs carry different side bearings; nudge the inner edges so
  // every gap between the four status glyphs is the same 12 px on screen.
  let volume_pad_left = pad_h + up(5.0, scale);
  let power_pad_left = up(4.0, scale);
  let power_pad_right = pad_h + up(6.0, scale);
  let radius = (10.0 * scale).max(4.0);
  let button_style = move || Style::new().padding(pad_v, pad_h).radius(radius).transition(FADE);

  let wifi = Button::new(
    Text::new(move || network_glyph().to_owned()).style(move || {
      Style::new()
        .font(nerd(wifi_sz))
        .line_height(1.0)
        .color(if hover_net.get() { muted() } else { secondary() })
    }),
  )
  .accessible_name("Wi-Fi and network")
  .hovered(hover_net)
  .style(button_style)
  .pressed_style(move || Style::new().scale(0.95))
  .on_right_click(|cx| menus::bar_menu(cx))
  .on_click(move |cx| state::toggle_control(cx, state::ControlTab::Wifi));

  let volume = Button::new(
    Text::new(move || volume_glyph().to_owned()).style(move || {
      Style::new()
        .font(nerd(volume_sz))
        .line_height(1.0)
        .color(if hover_volume.get() { muted() } else { highlight() })
    }),
  )
  .accessible_name("Volume")
  .hovered(hover_volume)
  .style(move || {
    Style::new()
      .padding(pad_v, pad_h)
      .padding_left(volume_pad_left)
      .radius(radius)
      .transition(FADE)
  })
  .pressed_style(move || Style::new().scale(0.95))
  .on_scroll(|cx, steps| cx.audio().change_volume(steps * 5))
  .on_middle_click(|cx| cx.audio().toggle_mute())
  .on_right_click(|cx| menus::bar_menu(cx))
  .on_click(move |cx| state::toggle_control(cx, state::ControlTab::Sound));

  let bluetooth = Button::new(
    Text::new(GLYPH_BLUETOOTH).style(move || {
      Style::new()
        .font(nerd(bt_sz))
        .line_height(1.0)
        .color(if hover_bt.get() { muted() } else { secondary() })
    }),
  )
  .accessible_name("Bluetooth")
  .hovered(hover_bt)
  .style(button_style)
  .pressed_style(move || Style::new().scale(0.95))
  .on_right_click(|cx| menus::bar_menu(cx))
  .on_click(move |cx| state::toggle_control(cx, state::ControlTab::Bluetooth));

  let controls = Row::new()
    .align(Align::Center)
    .gap(up(1.0, scale))
    .style(move || {
      Style::new()
        .radius(radius)
        .background(if control_hover.get() {
          accent().with_alpha(0.18)
        } else {
          CLEAR
        })
        .transition(FADE)
    })
    .child(wifi)
    .child(volume)
    .child(bluetooth);

  let battery_button = Button::new(
    Icon::new(move || {
      battery.with(|b| {
        b.as_ref()
          .map_or_else(|| named("battery-symbolic"), |b| named(&b.icon_name))
      })
    })
    .size(sz)
    .tint(move || Some(text())),
  )
  .accessible_name("Battery")
  .visible(move || battery.with(|b| b.as_ref().is_some_and(|b| b.present)))
  .style(button_style)
  .hover_style(move || Style::new().background(hover()))
  .on_right_click(|cx| menus::bar_menu(cx))
  .on_click(move |cx| state::toggle(cx, Panel::Control));

  let power = Button::new(
    Text::new(GLYPH_POWER).style(move || {
      Style::new()
        .font(nerd(power_sz))
        .line_height(1.0)
        .color(if hover_power.get() {
          muted()
        } else {
          danger()
        })
    }),
  )
  .accessible_name("Power and session")
  .hovered(hover_power)
  .style(move || {
    Style::new()
      .padding(pad_v, pad_h)
      .padding_left(power_pad_left)
      .padding_right(power_pad_right)
      .radius(radius)
      .transition(FADE)
  })
  .pressed_style(move || Style::new().scale(0.95))
  .on_right_click(|cx| menus::bar_menu(cx))
  .on_click(move |cx| state::toggle(cx, Panel::Session));

  Row::new()
    .align(Align::Center)
    .gap(up(2.0, scale))
    .child(controls)
    .child(battery_button)
    .child(power)
}

/// The clipboard-history button shown in its own small bar beside the
/// status bar in separated layout, or inline in a single bar.
fn clipboard_button(cx: &Cx, scale: f32) -> Button {
  let hover_clip = cx.signal(false);
  let glyph_sz = 20.0 * scale;
  let pad_v = up(7.0, scale);
  let pad_h = up(8.0, scale);
  let radius = (10.0 * scale).max(4.0);
  Button::new(
    Text::new(GLYPH_CLIPBOARD).style(move || {
      Style::new()
        .font(nerd(glyph_sz))
        .line_height(1.0)
        .color(if hover_clip.get() { accent() } else { text() })
        // The glyph's ink sits slightly right of its advance box; nudge it
        // left so the pill's inner gaps are optically equal.
        .translate(-scale.round(), 0.0)
    }),
  )
  .accessible_name("Clipboard history")
  .hovered(hover_clip)
  .style(move || Style::new().padding(pad_v, pad_h).radius(radius).transition(FADE))
  .hover_style(move || Style::new().background(hover()))
  .pressed_style(move || Style::new().scale(0.95))
  .on_right_click(|cx| menus::bar_menu(cx))
  .on_click(move |cx| state::toggle(cx, Panel::Clipboard))
}
