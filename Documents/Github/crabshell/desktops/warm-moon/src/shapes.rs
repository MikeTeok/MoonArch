//! Shapes shared by edge-attached bar pills and the concave dock.

use crabshell::prelude::*;

/// The screen edge an attached rounded shape joins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachedEdge {
  Top,
  Bottom,
}

fn attached_radius(rect: Rect, radius: f32) -> f32 {
  radius.min(rect.width.min(rect.height) * 0.5).max(0.0)
}

/// A rounded body joined to `edge` by concave flares with the same radius.
/// The free side keeps convex rounded corners; the edge-attached corners
/// flare outward where the shape meets the screen edge.
pub fn attached_path(rect: Rect, radius: f32, edge: AttachedEdge) -> Path {
  let r = attached_radius(rect, radius);
  if r <= 0.0 {
    return Path::rect(rect);
  }
  let (x, y, w, h) = (rect.x, rect.y, rect.width, rect.height);
  let pt = |x: f32, y: f32| Point::new(x, y);
  match edge {
    AttachedEdge::Top => Path::new()
      .move_to(pt(x - r, y))
      .line_to(pt(x + w + r, y))
      .arc(pt(x + w + r, y + r), r, -90.0, -90.0)
      .line_to(pt(x + w, y + h - r))
      .arc(pt(x + w - r, y + h - r), r, 0.0, 90.0)
      .line_to(pt(x + r, y + h))
      .arc(pt(x + r, y + h - r), r, 90.0, 90.0)
      .line_to(pt(x, y + r))
      .arc(pt(x - r, y + r), r, 0.0, -90.0)
      .close(),
    AttachedEdge::Bottom => Path::new()
      .move_to(pt(x + r, y))
      .line_to(pt(x + w - r, y))
      .arc(pt(x + w - r, y + r), r, -90.0, 90.0)
      .line_to(pt(x + w, y + h - r))
      .arc(pt(x + w + r, y + h - r), r, 180.0, -90.0)
      .line_to(pt(x - r, y + h))
      .arc(pt(x - r, y + h - r), r, 90.0, -90.0)
      .line_to(pt(x, y + r))
      .arc(pt(x + r, y + r), r, 180.0, 90.0)
      .close(),
  }
}

fn push_arc(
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

fn push_deduplicated(points: &mut Vec<Point>, point: Point) {
  if points.last().is_none_or(|last| {
    (last.x - point.x).abs() > 1e-4 || (last.y - point.y).abs() > 1e-4
  }) {
    points.push(point);
  }
}

fn top_outline(rect: Rect, r: f32) -> Vec<Point> {
  let (x, y, w, h) = (rect.x, rect.y, rect.width, rect.height);
  if r <= 0.0 {
    return vec![
      Point::new(x, y),
      Point::new(x + w, y),
      Point::new(x + w, y + h),
      Point::new(x, y + h),
    ];
  }
  let mut points = vec![Point::new(x - r, y), Point::new(x + w + r, y)];
  push_arc(&mut points, Point::new(x + w + r, y + r), r, -90.0, -90.0);
  push_deduplicated(&mut points, Point::new(x + w, y + h - r));
  push_arc(
    &mut points,
    Point::new(x + w - r, y + h - r),
    r,
    0.0,
    90.0,
  );
  push_arc(
    &mut points,
    Point::new(x + r, y + h - r),
    r,
    90.0,
    90.0,
  );
  push_arc(&mut points, Point::new(x - r, y + r), r, 0.0, -90.0);
  if points.len() > 1 {
    let first = points[0];
    let last = *points.last().unwrap_or(&first);
    if (first.x - last.x).abs() < 0.01 && (first.y - last.y).abs() < 0.01 {
      points.pop();
    }
  }
  points
}

fn attached_outline(rect: Rect, r: f32, edge: AttachedEdge) -> Vec<Point> {
  let top = top_outline(rect, r);
  match edge {
    AttachedEdge::Top => top,
    AttachedEdge::Bottom => top
      .into_iter()
      .map(|point| {
        Point::new(
          rect.x * 2.0 + rect.width - point.x,
          rect.y * 2.0 + rect.height - point.y,
        )
      })
      .collect(),
  }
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

fn alpha(color: Color, opacity: f32) -> Color {
  let factor = opacity.clamp(0.0, 1.0);
  Color::rgba(
    color.r,
    color.g,
    color.b,
    (color.a as f32 * factor).round() as u8,
  )
}

/// Paints an edge-attached shape with its soft drop shadow, fill and border.
#[allow(clippy::too_many_arguments)]
pub fn paint_attached(
  pen: &mut Pen,
  rect: Rect,
  radius: f32,
  edge: AttachedEdge,
  shadow: bool,
  fill: Color,
  border: Color,
  opacity: f32,
) {
  if rect.width <= 0.0 || rect.height <= 1.0 || opacity <= 0.0 {
    return;
  }
  let r = attached_radius(rect, radius);
  let body = attached_path(rect, radius, edge);
  if shadow {
    let outline = attached_outline(rect, r, edge);
    for (reach, shade) in [(9.0, 6_u8), (5.5, 9), (3.0, 12), (1.25, 16)] {
      let outer = offset_outline_path(&outline, reach);
      let ring = outer.append(&body).fill_rule(FillRule::EvenOdd);
      let shade = (f64::from(shade) * f64::from(opacity.clamp(0.0, 1.0))).round() as u8;
      pen.fill(&ring, Color::rgba(0x2b, 0x1a, 0x16, shade));
    }
  }
  pen.fill(&body, alpha(fill, opacity));
  let border = alpha(border, opacity);
  if border.a > 0 {
    pen.stroke(&body, &Stroke::new(1.0, border));
  }
}

/// Blur/pointer region for one edge-attached shape, one row at a time.
pub fn attached_region(rect: Rect, radius: f32, edge: AttachedEdge) -> Option<Region> {
  let w = rect.width as f64;
  let h = rect.height as f64;
  if w <= 0.0 || h <= 0.0 {
    return None;
  }
  let r = f64::from(radius.clamp(0.0, rect.width.min(rect.height) * 0.5));
  let x = rect.x as f64;
  let y = rect.y.round() as i32;
  let rows = h.ceil() as i32;
  let mut out: Option<Region> = None;
  for row in 0..rows {
    let py = row as f64 + 0.5;
    let distance_from_top = py;
    let distance_from_bottom = h - py;
    let (left, right) = match edge {
      AttachedEdge::Top => {
        if r > 0.0 && distance_from_top < r {
          let inset = r - (r * r - (r - distance_from_top).powi(2)).max(0.0).sqrt();
          (x - inset, x + w + inset)
        } else if r > 0.0 && distance_from_bottom < r {
          let inset = r - (r * r - (r - distance_from_bottom).powi(2)).max(0.0).sqrt();
          (x + inset, x + w - inset)
        } else {
          (x, x + w)
        }
      }
      AttachedEdge::Bottom => {
        if r > 0.0 && distance_from_top < r {
          let inset = r - (r * r - (r - distance_from_top).powi(2)).max(0.0).sqrt();
          (x + inset, x + w - inset)
        } else if r > 0.0 && distance_from_bottom < r {
          let inset = r - (r * r - (r - distance_from_bottom).powi(2)).max(0.0).sqrt();
          (x - inset, x + w + inset)
        } else {
          (x, x + w)
        }
      }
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
