//! Embedded calendar with Warm Moon's fixed, filleted panel.
//!
//! The calendar is a fixed-size card that hangs under the bar, joined to it
//! with concave junction fillets like caelestia-ink's drawers. The shape,
//! border and shadow are painted inside the bar window, mirrored by the
//! blur/pointer region, while the calendar widgets sit in a fixed overlay.

use crate::config;
use crate::theme::*;
use crabshell::jiff::ToSpan;
use crabshell::jiff::civil::Date;
use crabshell::prelude::*;

/// Vertical gap between the date header (bar pill) and the calendar grid.
pub const PANEL_GAP: f64 = 8.0;
/// Logical size of the calendar content inside the expanded panel.
pub const CONTENT_W: f64 = 312.0;
pub const CONTENT_H: f64 = 296.0;

/// Tallest embedded drawer (the single-bar control center needs the most
/// room), so the bar surface can stay a constant size while switching panels.
pub const MAX_DRAWER_CONTENT_H: f64 = 404.0;

/// Room under the panel for its drop shadow.
const EXTRA_HEIGHT: f64 = 24.0;

/// Material's emphasized curves, as caelestia-ink uses for its drawers.
const OPEN: Transition = Transition::new(420).easing(Easing::Bezier(0.05, 0.7, 0.1, 1.0));
const CLOSE: Transition = Transition::new(240).easing(Easing::Bezier(0.3, 0.0, 0.8, 0.15));

fn shift_month(date: Date, months: i32) -> Date {
  let first = date.first_of_month();
  let total = first.year() as i32 * 12 + first.month() as i32 - 1 + months;
  Date::new((total.div_euclid(12)) as i16, (total.rem_euclid(12) + 1) as i8, 1).unwrap_or(first)
}

fn month_name(month: i8) -> &'static str {
  match month {
    1 => "January",
    2 => "February",
    3 => "March",
    4 => "April",
    5 => "May",
    6 => "June",
    7 => "July",
    8 => "August",
    9 => "September",
    10 => "October",
    11 => "November",
    _ => "December",
  }
}

/// (date, in this month, is today) for a Monday-first 42-cell grid.
fn cells(month: Date, today: Date) -> Vec<(Date, bool, bool)> {
  let first = month.first_of_month();
  let lead = first.weekday().to_monday_zero_offset() as i64;
  let start = first.checked_sub(lead.days()).unwrap_or(first);
  (0..42)
    .map(|i| {
      let d = start.checked_add(i.days()).unwrap_or(start);
      (d, d.month() == month.month(), d == today)
    })
    .collect()
}

/// The total bar window height: room for the bar, the expanded calendar and
/// its drop shadow, kept constant so expanding never resizes the surface.

pub fn window_height(b: config::BarPrefs) -> u32 {
  let gap = b.vertical_gap.round().max(0.0) as f64;
  let bar_h = b.height.round().max(1.0) as f64;
  (gap + bar_h + PANEL_GAP + CONTENT_H.max(MAX_DRAWER_CONTENT_H) + EXTRA_HEIGHT)
    .round()
    .max(1.0) as u32
}

/// Logical geometry of the calendar panel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
  pub x: f64,
  pub y: f64,
  pub width: f64,
  pub height: f64,
  pub radius: f64,
  pub anchor_x: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelGeom {
  pub split: bool,
  pub window_width: f64,
  pub bar_y: f64,
  pub bar_h: f64,
  pub panel: Geometry,
  pub closed_x: f64,
  pub closed_w: f64,
  pub single_x: f64,
  pub single_y: f64,
  pub single_w: f64,
  pub single_h: f64,
  pub content_x: f64,
  pub content_y: f64,
}

/// State of an embedded bar drawer (calendar or music) for one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerFrame {
  pub geom: PanelGeom,
  /// True while the drawer is open.
  pub active: bool,
  pub opens: bool,
  pub done: bool,
  pub progress: f64,
  pub content_alpha: f64,
  pub shadow_factor: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DrawerAnchor {
  Center,
  Left,
  Right,
}

#[allow(clippy::too_many_arguments)]
fn drawer_layout_inner(
  b: config::BarPrefs,
  window_width: f64,
  closed: Rect,
  single: Rect,
  content_w: f64,
  content_h: f64,
  pad_x: f64,
  gap: f64,
  min_width: f64,
  progress: f64,
  anchor: DrawerAnchor,
) -> PanelGeom {
  let split = b.split;
  let vgap = b.vertical_gap.round().max(0.0) as f64;
  let bar_h = b.height.round().max(1.0) as f64;
  let radius = b.radius as f64;
  let width = if window_width > 1.0 { window_width } else { 1920.0 };

  let (single_x, single_y, single_w, single_h) = if single.width > 1.0 && single.height > 1.0 {
    (
      single.x as f64,
      single.y as f64,
      single.width as f64,
      single.height as f64,
    )
  } else {
    (0.0, vgap, width, bar_h)
  };

  let closed_w = if closed.width > 1.0 {
    closed.width as f64
  } else {
    150.0
  };
  let closed_x = if closed.width > 1.0 {
    closed.x as f64
  } else {
    match anchor {
      DrawerAnchor::Center => (width - 150.0) / 2.0,
      DrawerAnchor::Left => (width - closed_w) / 2.0,
      DrawerAnchor::Right => width - closed_w,
    }
  };
  let anchor_x = closed_x + closed_w / 2.0;

  let p = progress.clamp(0.0, 1.0);
  let available = (width - 8.0).max(1.0);
  let full_w = (content_w + 2.0 * pad_x)
    .max(min_width.min(available))
    .max(closed_w + 24.0)
    .min(available);
  // Split layout: grow the panel out of the pill's own width, in step with
  // its downward slide. Calendar cards center on the date pill; music cards
  // keep their left edge aligned with the music bar, like Warm Moon.
  let panel_w = if split {
    closed_w + (full_w - closed_w) * p
  } else {
    full_w
  };
  let panel_x = match anchor {
    DrawerAnchor::Center => {
      (anchor_x - panel_w / 2.0).clamp(0.0, (width - panel_w).max(0.0))
    }
    DrawerAnchor::Left => closed_x.clamp(0.0, (width - panel_w).max(0.0)),
    DrawerAnchor::Right => {
      // Keep the right side at least one corner radius plus a fillet's worth
      // inside the single bar, so the concave junction stays visible.
      let margin = if split { 0.0 } else { radius + 12.0 };
      let right_limit = (single_x + single_w - margin).max(0.0);
      let target = (closed_x + closed_w).min(right_limit);
      (target - panel_w).clamp(0.0, (width - panel_w).max(0.0))
    }
  };
  let content_x = panel_x + (panel_w - content_w) / 2.0;
  let content_y = vgap + bar_h + gap;
  let panel_y = vgap;
  let panel_h = bar_h + (gap + content_h) * p;

  PanelGeom {
    split,
    window_width: width,
    bar_y: vgap,
    bar_h,
    panel: Geometry {
      x: panel_x,
      y: panel_y,
      width: panel_w,
      height: panel_h,
      radius,
      anchor_x,
    },
    closed_x,
    closed_w,
    single_x,
    single_y,
    single_w,
    single_h,
    content_x,
    content_y,
  }
}

/// Drawer layout centered on the closed pill (the calendar).
pub fn drawer_layout(
  b: config::BarPrefs,
  window_width: f64,
  closed: Rect,
  single: Rect,
  content_w: f64,
  content_h: f64,
  pad_x: f64,
  progress: f64,
) -> PanelGeom {
  drawer_layout_inner(
    b, window_width, closed, single, content_w, content_h, pad_x, PANEL_GAP, 280.0, progress,
    DrawerAnchor::Center,
  )
}

/// Drawer layout whose left edge anchors to the closed pill (the music bar).
pub fn drawer_layout_left(
  b: config::BarPrefs,
  window_width: f64,
  closed: Rect,
  single: Rect,
  content_w: f64,
  content_h: f64,
  pad_x: f64,
  progress: f64,
) -> PanelGeom {
  drawer_layout_inner(
    b, window_width, closed, single, content_w, content_h, pad_x, PANEL_GAP, 280.0, progress,
    DrawerAnchor::Left,
  )
}

/// Drawer whose right edge aligns to a right-side bar pill (Control Center,
/// Clipboard).
#[allow(clippy::too_many_arguments)]
pub fn drawer_layout_right(
  b: config::BarPrefs,
  window_width: f64,
  closed: Rect,
  single: Rect,
  content_w: f64,
  content_h: f64,
  pad_x: f64,
  progress: f64,
) -> PanelGeom {
  drawer_layout_inner(
    b, window_width, closed, single, content_w, content_h, pad_x, PANEL_GAP, 280.0, progress,
    DrawerAnchor::Right,
  )
}

/// Centered drawer with a custom vertical gap and minimum width, used by the
/// compact volume drawer.
#[allow(clippy::too_many_arguments)]
pub fn drawer_layout_tuned(
  b: config::BarPrefs,
  window_width: f64,
  closed: Rect,
  single: Rect,
  content_w: f64,
  content_h: f64,
  pad_x: f64,
  gap: f64,
  min_width: f64,
  progress: f64,
) -> PanelGeom {
  drawer_layout_inner(
    b, window_width, closed, single, content_w, content_h, pad_x, gap, min_width, progress,
    DrawerAnchor::Center,
  )
}

fn layout(
  b: config::BarPrefs,
  window_width: f64,
  center: Rect,
  clock: Rect,
  single: Rect,
  progress: f64,
) -> PanelGeom {
  let closed = if b.split { center } else { clock };
  drawer_layout(b, window_width, closed, single, CONTENT_W, CONTENT_H, 8.0, progress)
}

/// Builds the reactive calendar state for one output and returns its frame
/// memo. `open` is the shared Calendar panel signal.
pub fn controller(
  cx: &Cx,
  open: Signal<bool>,
  monitor: String,
  center_rect: Signal<Rect>,
  clock_rect: Signal<Rect>,
  single_rect: Signal<Rect>,
) -> Memo<DrawerFrame> {
  let info = cx.output_info(monitor);
  // caelestia-ink's drawer motion: the depth grows from the edge with the
  // emphasized open/close curves; in split layout the width also grows out
  // from the date pill so its sides slide open instead of popping.
  let progress = cx.animate(
    move || if open.get() { 1.0_f32 } else { 0.0 },
    move || if open.get() { OPEN } else { CLOSE },
  );
  cx.memo(move || {
    let is_open = open.get();
    let p = f64::from(progress.get().clamp(0.0, 1.0));
    let _ = center_rect.get();
    let _ = clock_rect.get();
    let _ = single_rect.get();
    // Repaint the canvas when the palette or background opacity changes.
    let _ = crate::theme::shell_bg();
    let _ = crate::theme::bar_border();
    let b = config::bar();
    let out_w = info.with(|o| o.as_ref().map_or(0.0, |o| o.width as f64));
    let geom = layout(
      b,
      out_w,
      center_rect.get(),
      clock_rect.get(),
      single_rect.get(),
      p,
    );
    let active = is_open || p > 0.001;
    // In split layout content fades in once the card is nearly full width,
    // so the grid is never clipped sideways while the panel is expanding.
    // Single-bar layout keeps its earlier fade as the panel drops from the bar.
    let content_alpha = if b.split {
      let a = ((p - 0.84) / 0.14).clamp(0.0, 1.0);
      a * a * (3.0 - 2.0 * a)
    } else {
      (p * 1.4 - 0.2).clamp(0.0, 1.0)
    };
    DrawerFrame {
      geom,
      active,
      opens: is_open,
      done: p > 0.999,
      progress: p,
      content_alpha,
      shadow_factor: if active { 1.0 } else { 0.0 },
    }
  })
}

/// Fillet radius where the panel meets the single bar's bottom edge,
/// caelestia-ink style: the concave junctions are rounded instead of sharp.
fn junction_radius(g: &PanelGeom) -> f64 {
  let rb = g.panel.radius;
  let bar_right = g.single_x + g.single_w;
  let bar_bottom = g.single_y + g.single_h;
  let panel_bottom = g.panel.y + g.panel.height;
  let mut r: f64 = 25.0;
  r = r.min(bar_right - rb - (g.panel.x + g.panel.width));
  r = r.min(g.panel.x - (g.single_x + rb));
  r = r.min(panel_bottom - rb - bar_bottom);
  r.clamp(0.0, 25.0)
}

fn bar_points(g: &PanelGeom) -> Vec<(Point, f32)> {
  let rb = g.panel.radius as f32;
  let pt = |x: f64, y: f64| Point::new(x as f32, y as f32);
  vec![
    (pt(g.single_x, g.single_y), rb),
    (pt(g.single_x + g.single_w, g.single_y), rb),
    (pt(g.single_x + g.single_w, g.single_y + g.single_h), rb),
    (pt(g.single_x, g.single_y + g.single_h), rb),
  ]
}

/// The bar+panel silhouette as one rounded outline: the bar's corners take
/// the bar radius and the two junctions where the panel meets the bar's
/// bottom edge take the fillet radius. Falls back to the bar rect alone
/// when the panel is not inside the bar's span horizontally.
fn settled_union_points(g: &PanelGeom, fillet: f64) -> Vec<(Point, f32)> {
  let p = &g.panel;
  let bar_right = g.single_x + g.single_w;
  let bar_bottom = g.single_y + g.single_h;
  let panel_right = p.x + p.width;
  let panel_bottom = p.y + p.height;
  let rb = p.radius as f32;
  let pt = |x: f64, y: f64| Point::new(x as f32, y as f32);
  let within = p.x >= g.single_x && panel_right <= bar_right && (p.y - g.single_y).abs() < 0.5;
  if !within || panel_bottom <= bar_bottom + 0.5 {
    return bar_points(g);
  }
  let fr = fillet as f32;
  vec![
    (pt(g.single_x, g.single_y), rb),
    (pt(bar_right, g.single_y), rb),
    (pt(bar_right, bar_bottom), rb),
    (pt(panel_right, bar_bottom), fr),
    (pt(panel_right, panel_bottom), rb),
    (pt(p.x, panel_bottom), rb),
    (pt(p.x, bar_bottom), fr),
    (pt(g.single_x, bar_bottom), rb),
  ]
}

/// Offsets a rounded-corner outline outward by `d`: every corner moves to
/// the miter point of its offset edges, convex corners grow by `d` and
/// concave corners shrink by `d` (so the junction fillets tighten into the
/// notch). The result is the boundary of the body grown by `d`.
fn offset_outline(points: &[(Point, f32)], d: f64) -> Vec<(Point, f32)> {
  let n = points.len();
  let unit = |a: Point, b: Point| {
    let dx = f64::from(b.x - a.x);
    let dy = f64::from(b.y - a.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-6 { (0.0, 0.0) } else { (dx / len, dy / len) }
  };
  (0..n)
    .map(|i| {
      let prev = points[(i + n - 1) % n].0;
      let (v, r) = points[i];
      let next = points[(i + 1) % n].0;
      let din = unit(prev, v);
      let dout = unit(v, next);
      // Outward normals of a clockwise outline in y-down coordinates.
      let nin = (din.1, -din.0);
      let nout = (dout.1, -dout.0);
      let cross = din.0 * dout.1 - din.1 * dout.0;
      let dot = nin.0 * nout.0 + nin.1 * nout.1;
      let denom = 1.0 + dot;
      let (ox, oy) = if denom > 1e-4 {
        ((nin.0 + nout.0) / denom, (nin.1 + nout.1) / denom)
      } else if din == (0.0, 0.0) {
        nout
      } else if dout == (0.0, 0.0) {
        nin
      } else {
        nin
      };
      let radius = if cross > 1e-6 {
        f64::from(r) + d
      } else if cross < -1e-6 {
        (f64::from(r) - d).max(0.0)
      } else {
        f64::from(r)
      };
      (
        Point::new(
          v.x + (ox * d) as f32,
          v.y + (oy * d) as f32,
        ),
        radius as f32,
      )
    })
    .collect()
}

/// The soft shadow around the body, caelestia-ink style: four thin rings
/// reaching into the wallpaper, each filled between the body outline and
/// an outward copy of it, so nothing paints under the translucent fill.
fn paint_body_shadow(pen: &mut Pen, body: &[(Point, f32)]) {
  let body_path = Path::rounded_polygon_corners(body);
  if body_path.commands().is_empty() {
    return;
  }
  for (reach, alpha) in [(9.0, 6_u8), (5.5, 9), (3.0, 12), (1.25, 16)] {
    let outer = offset_outline(body, reach);
    let ring = Path::rounded_polygon_corners(&outer)
      .append(&body_path)
      .fill_rule(FillRule::EvenOdd);
    pen.fill(&ring, Color::rgba(0x2b, 0x1a, 0x16, alpha));
  }
}

/// Pointer/blur region of the open calendar panel, including the junction
/// fillets in single-bar layout.
pub fn panel_region(f: &DrawerFrame) -> Option<Region> {
  if !f.active {
    return None;
  }
  let g = &f.geom.panel;
  let mut region = Region::rect(
    g.x.round() as i32,
    g.y.round() as i32,
    g.width.ceil() as u32,
    g.height.ceil() as u32,
  )
  .radius(g.radius as f32);
  if !f.geom.split {
    let fillet = junction_radius(&f.geom);
    if fillet > 0.5 {
      let bb = f.geom.single_y + f.geom.single_h;
      let pr = g.x + g.width;
      let m = fillet * (1.0 - std::f64::consts::FRAC_1_SQRT_2);
      let quad = |pts: [(f64, f64); 4]| Region::quad(pts.map(|(x, y)| (x as f32, y as f32)));
      region = region.union(quad([
        (pr + fillet, bb),
        (pr, bb),
        (pr, bb + fillet),
        (pr + m, bb + m),
      ]));
      region = region.union(quad([
        (g.x - fillet, bb),
        (g.x, bb),
        (g.x, bb + fillet),
        (g.x - m, bb + m),
      ]));
    }
  }
  Some(region)
}

/// How strongly the calendar card's own shadow shows for this frame.
pub fn card_shadow_factor(f: &DrawerFrame) -> f64 {
  if f.active { 1.0 } else { 0.0 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rgba {
  r: f64,
  g: f64,
  b: f64,
  a: f64,
}

impl Rgba {
  fn from_color(c: Color) -> Self {
    Self {
      r: f64::from(c.r) / 255.0,
      g: f64::from(c.g) / 255.0,
      b: f64::from(c.b) / 255.0,
      a: f64::from(c.a) / 255.0,
    }
  }

  fn stop(self, alpha: f64) -> Color {
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::rgba(byte(self.r), byte(self.g), byte(self.b), byte(alpha))
  }
}

fn draw_rounded_border(
  pen: &mut Pen,
  x: f64,
  y: f64,
  width: f64,
  height: f64,
  radius: f64,
  color: Color,
  alpha: f64,
) {
  if alpha <= 0.001 || color.a == 0 {
    return;
  }
  let inset = 0.5;
  let w = (width - inset * 2.0).max(0.0);
  let h = (height - inset * 2.0).max(0.0);
  let r = (radius - inset).max(0.0);
  let path = Path::rounded_rect(
    Rect::new((x + inset) as f32, (y + inset) as f32, w as f32, h as f32),
    r as f32,
  );
  let c = Rgba::from_color(color);
  pen.stroke(&path, &Stroke::new(1.0, c.stop(alpha)));
}

fn draw_border(pen: &mut Pen, geom: &Geometry, color: Color, alpha: f64) {
  draw_rounded_border(
    pen, geom.x, geom.y, geom.width, geom.height, geom.radius, color, alpha,
  );
}

/// Paints the calendar panel (or, in single-bar layout, the bar alone when
/// closed and the bar+panel body with fillets when open). The fill and
/// shadow are flat caelestia-ink shapes — no gradient, no mesh.
pub fn paint(pen: &mut Pen, f: &DrawerFrame) {
  let g = &f.geom;
  let border = bar_border();
  let border_alpha = f64::from(border.a) / 255.0;

  if g.split {
    if !f.active {
      return;
    }
    let p = &g.panel;
    let path = Path::rounded_rect(
      Rect::new(p.x as f32, p.y as f32, p.width as f32, p.height as f32),
      p.radius as f32,
    );
    pen.fill(&path, shell_bg());
    draw_border(pen, p, border, border_alpha);
    return;
  }

  let fillet = if f.active { junction_radius(g) } else { 0.0 };
  let body = if f.active {
    settled_union_points(g, fillet)
  } else {
    bar_points(g)
  };
  if config::bar().shadow {
    paint_body_shadow(pen, &body);
  }
  if f.active {
    let path = Path::rounded_polygon_corners(&body);
    pen.fill(&path, shell_bg());
    draw_rounded_border(
      pen,
      g.panel.x,
      g.panel.y,
      g.panel.width,
      g.panel.height,
      g.panel.radius,
      border,
      border_alpha,
    );
  } else {
    let path = Path::rounded_rect(
      Rect::new(
        g.single_x as f32,
        g.single_y as f32,
        g.single_w as f32,
        g.single_h as f32,
      ),
      g.panel.radius as f32,
    );
    pen.fill(&path, shell_bg());
  }
  draw_rounded_border(
    pen,
    g.single_x,
    g.single_y,
    g.single_w,
    g.single_h,
    g.panel.radius,
    border,
    border_alpha,
  );
}

/// Shared positioned/clipped content wrapper for embedded bar drawers
/// (single-bar Control Center and Clipboard).
pub fn drawer_content(
  frame: Memo<DrawerFrame>,
  content_w: f64,
  content_h: impl Fn() -> f64 + Copy + 'static,
  body: impl Widget + 'static,
) -> Stack {
  Stack::new()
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
      Row::new()
        .style(move || {
          let f = frame.with(|f| *f);
          let dy = if f.geom.split {
            0.0
          } else {
            (f.progress - 1.0) * (PANEL_GAP + content_h())
          };
          Style::new()
            .left((f.geom.content_x - f.geom.panel.x) as f32)
            .top(dy as f32)
            .width(content_w as f32)
            .height(content_h() as f32)
            .opacity(f.content_alpha as f32)
        })
        .child(body),
    )
}

pub fn content(cx: &Cx, open: Signal<bool>, frame: Memo<DrawerFrame>) -> Stack {
  let day = cx.clock(Precision::Day);
  let today = cx.memo(move || day.get().date());
  let shift = cx.signal(0_i32);
  let shown = cx.memo(move || shift_month(today.get(), shift.get()));
  let grid_cells = cx.memo(move || cells(shown.get(), today.get()));
  let selected = cx.signal(today.get_untracked());
  // Every fresh open returns to the current month and today's selection.
  cx.effect(move || {
    if open.get() {
      shift.set(0);
      selected.set(today.get_untracked());
    }
  });

  let nav = |glyph: &'static str, by: i32| {
    Button::new(icon(glyph, 16, move || Some(text())))
      .style(move || Style::new().padding(6, 6).radius(9.0).transition(FADE))
      .hover_style(move || Style::new().background(highlight_med()))
      .on_click(move |_| shift.update(|m| *m += by))
  };

  let header = Row::new()
    .align(Align::Center)
    .child(
      Text::new(move || format!("{} {}", month_name(shown.get().month()), shown.get().year()))
        .style(move || Style::new().font(medium(15.0)).color(text())),
    )
    .child(Spacer::new())
    .child(
      Button::new(Text::new("Today").style(move || Style::new().font(sans(12.5)).color(accent())))
        .style(move || Style::new().padding(5, 10).radius(8.0))
        .hover_style(move || Style::new().background(highlight_med()))
        .on_click(move |_| {
          shift.set(0);
          selected.set(today.get_untracked());
        }),
    )
    .child(nav("go-previous-symbolic", -1))
    .child(nav("go-next-symbolic", 1));

  let mut grid = Grid::new().columns(7).row_gap(3).column_gap(3);
  for name in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
    grid = grid.child(
      Text::new(name).style(
        move || Style::new()
          .font(medium(12.0))
          .color(muted())
          .text_align(TextAlign::Center)
          .height(26.0),
      ),
    );
  }
  for i in 0..42_usize {
    let cell = move || grid_cells.with(|c| c[i]);
    let hovered = cx.signal(false);
    grid = grid.child(
      Button::new(
        Stack::new()
          .style(move || Style::new().height(34.0).width(42.0))
          .child(
            Row::new().style(move || {
              let (date, inside, is_today) = cell();
              let is_selected = selected.get() == date;
              Style::new()
                .width(32.0)
                .height(32.0)
                .radius(16.0)
                .background(if is_today {
                  accent()
                } else if is_selected {
                  accent().with_alpha(0.22)
                } else if hovered.get() {
                  hover()
                } else if inside {
                  overlay().with_alpha(0x66 as f32 / 255.0)
                } else {
                  CLEAR
                })
                .border(1.0, if is_selected && !is_today {
                  accent()
                } else {
                  CLEAR
                })
                .transition(FADE)
                .align_self(Align::Center)
                .justify_self(Align::Center)
            }),
          )
          .child(
            Text::new(move || cell().0.day().to_string()).style(move || {
              let (date, inside, is_today) = cell();
              let is_selected = selected.get() == date;
              Style::new()
                .font(if is_selected && !is_today {
                  medium(13.0)
                } else {
                  sans(13.0)
                })
                .color(if is_today {
                  on_accent()
                } else if is_selected {
                  accent()
                } else if inside {
                  text()
                } else {
                  faint()
                })
                .align_self(Align::Center)
                .justify_self(Align::Center)
            }),
          ),
      )
      .accessible_name(move || {
        let (date, _, _) = cell();
        format!("{} {}", month_name(date.month()), date.day())
      })
      .hovered(hovered)
      .style(move || Style::new().padding(0, 0))
      .pressed_style(move || Style::new().scale(0.95))
      .on_click(move |_| {
        let date = grid_cells.with(|c| c[i].0);
        selected.set(date);
        let current = shown.get_untracked();
        let target = (date.year() as i32) * 12 + i32::from(date.month());
        let now = (current.year() as i32) * 12 + i32::from(current.month());
        let diff = target - now;
        if diff != 0 {
          shift.update(|m| *m += diff);
        }
      }),
    );
  }

  let body = Column::new().gap(10).child(header).child(grid);
  // Content is clipped to the panel's revealed area below the bar; split
  // layout keeps it at its final position and fades it in once the card has
  // widened, while single-bar slides it down into view.
  Stack::new()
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
      body.style(move || {
        let f = frame.with(|f| *f);
        // Split layout reveals the page in place through the growing clip
        // (no slide, so nothing is sliced mid-width); single-bar keeps the
        // downward slide into view.
        let dy = if f.geom.split {
          0.0
        } else {
          (f.progress - 1.0) * (PANEL_GAP + CONTENT_H)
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
