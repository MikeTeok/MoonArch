//! Warm Moon notification popups. Cards grow out of a small circle in the
//! chosen screen corner with a bounce, stack away from that corner, and
//! collapse back into the circle when they close.

use crate::config::{self, NotificationCorner};
use crate::panels;
use crate::theme::*;
use crabshell::prelude::*;
use std::collections::BTreeMap;
use std::time::Duration;

const CARD_W: f32 = 360.0;
const CARD_RADIUS: f32 = 18.0;
const CARD_GAP: u32 = 10;
/// Transparent room around the content stack so shadows and the bounce
/// overshoot are not clipped by the layer surface.
const PAD: u32 = 20;
/// Diameter of the circle a popup starts and ends as.
const DOT: f32 = 16.0;

const PAD_X: u32 = 14;
const PAD_Y: u32 = 13;
const ICON_BOX: f32 = 34.0;
const CLOSE_BOX: f32 = 22.0;
const CONTENT_GAP: u32 = 10;
const TEXT_W: f32 = CARD_W
  - 2.0 * PAD_X as f32
  - ICON_BOX
  - CLOSE_BOX
  - 3.0 * CONTENT_GAP as f32;

const OPEN_MS: u32 = 460;
const CLOSE_MS: u32 = 300;
/// Slightly overshoots the final size before settling, so the card bounces
/// as the small circle unfolds into it.
const OPEN_TRANSITION: Transition = Transition::new(OPEN_MS)
  .easing(Easing::Bezier(0.3, 1.38, 0.55, 1.0))
  .delay(50);
/// Reverses the bounce: a tiny bulge before collapsing back into the dot.
const CLOSE_TRANSITION: Transition =
  Transition::new(CLOSE_MS).easing(Easing::Bezier(0.4, -0.2, 0.7, 1.0));
const MOVE_TRANSITION: Transition = Transition::new(240).easing(Easing::OutCubic);
const EXIT_WAIT: Duration = Duration::from_millis((CLOSE_MS + 120) as u64);

/// Starts the desktop notification server at shell startup so it owns
/// `org.freedesktop.Notifications` even before the first toast arrives.
pub fn setup(cx: &Cx) {
  let _ = cx.notifications();
}

/// Sends a sample notification through the session bus for the Settings
/// preview button.
pub fn send_test(cx: &Cx) {
  let command: Vec<String> = [
    "gdbus",
    "call",
    "--session",
    "--dest",
    "org.freedesktop.Notifications",
    "--object-path",
    "/org/freedesktop/Notifications",
    "--method",
    "org.freedesktop.Notifications.Notify",
    "--",
    "Warm Moon",
    "0",
    "preferences-system-notifications-symbolic",
    "Test notification",
    "Notifications are working. Pick a corner in Settings and replay this preview any time.",
    "@as []",
    "@a{sv} {}",
    "-1",
  ]
  .into_iter()
  .map(str::to_owned)
  .collect();
  cx.exec_detached(command);
}

fn anchors(corner: NotificationCorner) -> Anchors {
  match corner {
    NotificationCorner::TopLeft => Edge::Top | Edge::Left,
    NotificationCorner::TopRight => Edge::Top | Edge::Right,
    NotificationCorner::BottomLeft => Edge::Bottom | Edge::Left,
    NotificationCorner::BottomRight => Edge::Bottom | Edge::Right,
  }
}



#[derive(Clone, Copy, PartialEq)]
struct CardShape {
  rect: Rect,
  radius: f32,
}

fn card_shape(slot: Rect, p: f32, corner: NotificationCorner) -> CardShape {
  let sw = if slot.width > 0.0 { slot.width } else { CARD_W };
  let sh = if slot.height > 0.0 { slot.height } else { 64.0 };
  let grow = p.clamp(0.0, 1.08);
  let shape = p.clamp(0.0, 1.0);
  let w = (DOT + (sw - DOT) * grow).max(DOT);
  let h = (DOT + (sh - DOT) * grow).max(DOT);
  let radius = (DOT / 2.0 + (CARD_RADIUS - DOT / 2.0) * shape)
    .min(w.min(h) / 2.0)
    .max(0.0);
  let left = if corner.is_right() { sw - w } else { 0.0 };
  let top = if corner.is_bottom() { sh - h } else { 0.0 };
  CardShape {
    rect: Rect::new(slot.x + left, slot.y + top, w, h),
    radius,
  }
}

fn region_for(shape: CardShape) -> Region {
  Region::rect(
    shape.rect.x.round() as i32,
    shape.rect.y.round() as i32,
    shape.rect.width.ceil().max(1.0) as u32,
    shape.rect.height.ceil().max(1.0) as u32,
  )
  .radius(shape.radius)
}

fn cards_region(cards: Signal<BTreeMap<u32, Region>>) -> impl Fn() -> Option<Region> + 'static {
  move || {
    let regions: Vec<Region> = cards.with(|map| map.values().cloned().collect());
    let mut out: Option<Region> = None;
    for region in regions {
      out = Some(match out {
        Some(previous) => previous.union(region),
        None => region,
      });
    }
    Some(out.unwrap_or_else(Region::empty))
  }
}

/// The notification toast layer for one output. The window stays a fixed
/// size anchored to the chosen corner so adding or removing a card never
/// moves or resizes the layer surface underneath an animation.
pub fn toasts(cx: &Cx, output: &Output) -> PanelWindow {
  let notes = cx.notifications();
  let popups = notes.popups();
  let visible_popups = popups;
  let info = cx.output_info(output.name());
  let card_regions: Signal<BTreeMap<u32, Region>> = cx.signal(BTreeMap::new());
  let list_regions = card_regions;
  let window_w = (CARD_W + 2.0 * PAD as f32).round() as u32;
  let output_h = move || info.with(|i| i.as_ref().map_or(1080, |o| o.height));

  let list = Column::new()
    .gap(CARD_GAP)
    .children_keyed(
      move || {
        let list = popups.get();
        if config::notification_corner().is_bottom() {
          // Bottom corners: newest goes nearest the screen corner, at the
          // bottom, so existing cards slide up to make room.
          let mut list = list;
          list.reverse();
          list
        } else {
          list
        }
      },
      |notification: &Notification| notification.id,
      move |cx, notification| toast(cx, notification, list_regions),
    )
    .exit(EXIT_WAIT);

  let outer = Column::new()
    .justify(move || {
      if config::notification_corner().is_bottom() {
        Justify::End
      } else {
        Justify::Start
      }
    })
    .style(move || {
      let corner = config::notification_corner();
      let top = if corner.is_bottom() { 0 } else { panels::top().max(0) as u32 };
      let bottom = if corner.is_bottom() { panels::bottom().max(0) as u32 } else { 0 };
      Style::new()
        .width(window_w as f32)
        .height(output_h() as f32)
        .padding_top(top)
        .padding_bottom(bottom)
        .padding_left(PAD)
        .padding_right(PAD)
    })
    .child(list);

  PanelWindow::new(output)
    .anchors(move || anchors(config::notification_corner()))
    .layer(Layer::Overlay)
    .exclusive_zone(-1)
    .width(window_w)
    .height(move || output_h())
    .keyboard_focus(KeyboardFocus::None)
    .namespace("warm-moon-notification")
    .visible(move || !visible_popups.with(Vec::is_empty))
    .exit(EXIT_WAIT)
    .blur(cards_region(card_regions))
    .mask(cards_region(card_regions))
    .child(outer)
}

/// One notification card, anchored to the selected corner and animated from
/// a dot to the full card and back.
fn toast(
  cx: &Cx,
  notification: Memo<Notification>,
  card_regions: Signal<BTreeMap<u32, Region>>,
) -> Stack {
  let id = notification.get_untracked().id;
  let leaving = cx.leaving();
  let progress = cx.animate_from(
    0.0_f32,
    move || if leaving.get() { 0.0 } else { 1.0 },
    move || {
      if leaving.get_untracked() {
        CLOSE_TRANSITION
      } else {
        OPEN_TRANSITION
      }
    },
  );
  let content_alpha = move || {
    let p = progress.get();
    let a = ((p - 0.95) / 0.05).clamp(0.0, 1.0);
    a * a * (3.0 - 2.0 * a)
  };

  let slot_rect: Signal<Rect> = cx.signal(Rect::default());
  let placed = cx.signal(false);
  let initialized = cx.signal(false);
  let target_y = cx.signal(0.0_f32);
  let y_anim = cx.animation(move || target_y.get(), MOVE_TRANSITION);
  let visual_y = y_anim.value();
  cx.effect(move || {
    let slot = slot_rect.get();
    if slot.height <= 0.0 {
      return;
    }
    if !placed.get_untracked() {
      placed.set(true);
      target_y.set(slot.y);
      y_anim.jump();
    } else if (target_y.get_untracked() - slot.y).abs() > 0.01 {
      target_y.set(slot.y);
    }
  });
  cx.effect(move || {
    if placed.get()
      && !initialized.get_untracked()
      && (visual_y.get() - target_y.get()).abs() < 0.01
    {
      initialized.set(true);
    }
  });
  let visual_offset = move || {
    if !initialized.get() {
      return 0.0;
    }
    visual_y.get() - slot_rect.get().y
  };

  cx.effect(move || {
    let slot = slot_rect.get();
    let p = progress.get();
    let y = if initialized.get() {
      visual_y.get()
    } else {
      slot.y
    };
    let shape_slot = Rect::new(slot.x, y, slot.width, slot.height);
    let region = (slot.width > 0.0 && slot.height > 0.0 && p > 0.001).then(|| {
      region_for(card_shape(shape_slot, p, config::notification_corner()))
    });
    let changed = card_regions.try_with(|map| map.get(&id) != region.as_ref());
    if changed == Some(true) {
      let _ = card_regions.try_update(|map| match region {
        Some(region) => {
          map.insert(id, region);
        }
        None => {
          map.remove(&id);
        }
      });
    }
  });
  let background = Stack::new().style(move || {
    let slot = slot_rect.get();
    let p = progress.get();
    let corner = config::notification_corner();
    let shape = card_shape(slot, p, corner);
    let sw = if slot.width > 0.0 { slot.width } else { CARD_W };
    let sh = if slot.height > 0.0 { slot.height } else { 64.0 };
    let left = if corner.is_right() { sw - shape.rect.width } else { 0.0 };
    let top = if corner.is_bottom() { sh - shape.rect.height } else { 0.0 };
    Style::new()
      .left(left as f32)
      .top(top as f32)
      .width(shape.rect.width)
      .height(shape.rect.height)
      .radius(shape.radius)
      .background(shell_bg())
      .border(1.0, bar_border())
      .shadow(SHADOW)
  });

  let hovered = cx.signal(false);
  let hold = cx.notifications();
  cx.effect(move || hold.hold_popup(id, hovered.get()));

  let icon_cx = cx.clone();
  let has_app = move || notification.with(|n| !n.app_name.is_empty());
  let has_body = move || notification.with(|n| !n.body.trim().is_empty());
  let has_actions = move || {
    notification.with(|n| n.actions.iter().any(|(key, _)| key != "default"))
  };
  let app_icon_source = move || {
    notification.with(|n| {
      if let Some(image) = &n.image {
        return image.clone();
      }
      if let Some(parsed) = IconSource::parse(&n.app_icon) {
        return parsed;
      }
      if !n.desktop_entry.is_empty() {
        return app_icon(&icon_cx, &n.desktop_entry, 22);
      }
      IconSource::Name("preferences-system-notifications-symbolic".into())
    })
  };
  let actions = Row::new()
    .gap(6)
    .style(Style::new().padding_top(6))
    .visible(has_actions)
    .children_keyed(
      move || {
        notification.with(|n| {
          n.actions
            .iter()
            .filter(|(key, _)| key != "default")
            .cloned()
            .collect::<Vec<_>>()
        })
      },
      |(key, _): &(String, String)| key.clone(),
      move |_, action: Memo<(String, String)>| {
        Button::new(
          Text::new(move || action.get().1)
            .style(move || Style::new().font(medium(11.5)).color(text())),
        )
        .style(move || {
          Style::new()
            .padding(4, 10)
            .radius(8.0)
            .background(overlay().with_alpha(0.9))
            .border(1.0, border().with_alpha(0.3))
            .transition(FADE)
        })
        .hover_style(move || Style::new().background(accent().with_alpha(0.22)))
        .on_click(move |cx| cx.notifications().invoke(id, &action.get_untracked().0))
      },
    );

  let content = Row::new()
    .align(Align::Start)
    .gap(CONTENT_GAP)
    .style(move || Style::new().width(CARD_W - 2.0 * PAD_X as f32))
    .child(
      Row::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .style(move || {
          Style::new()
            .width(ICON_BOX)
            .height(ICON_BOX)
            .radius(10.0)
            .background(overlay().with_alpha(0.65))
            .border(1.0, border().with_alpha(0.2))
        })
        .child(
          Icon::new(app_icon_source)
            .fallback("preferences-system-notifications-symbolic")
            .size(22),
        ),
    )
    .child(
      Column::new()
        .gap(2)
        .style(move || Style::new().width(TEXT_W))
        .child(
          Text::new(move || notification.get().app_name.to_uppercase())
            .elide(Elide::End)
            .visible(has_app)
            .style(move || Style::new().font(medium(10.0)).color(muted())),
        )
        .child(
          Text::new(move || notification.get().summary)
            .max_lines(2)
            .elide(Elide::End)
            .style(move || Style::new().font(medium(13.5)).color(text())),
        )
        .child(
          Text::new(move || notification.get().body)
            .max_lines(4)
            .elide(Elide::End)
            .visible(has_body)
            .style(move || Style::new().font(sans(12.2)).color(muted())),
        )
        .child(actions),
    )
    .child(
      Button::new(icon("window-close-symbolic", 12, move || Some(muted())))
        .accessible_name("Dismiss notification")
        .style(move || {
          Style::new()
            .width(CLOSE_BOX)
            .height(CLOSE_BOX)
            .radius(11.0)
            .background(CLEAR)
            .transition(FADE)
        })
        .hover_style(move || Style::new().background(highlight_med()))
        .on_click(move |cx| cx.notifications().dismiss(id)),
    );

  let button = Button::new(content)
    .accessible_name(move || notification.get().summary.clone())
    .cursor(CursorShape::Pointer)
    .hovered(hovered)
    .style(move || {
      Style::new()
        .width(CARD_W)
        .padding(PAD_Y, PAD_X)
        .opacity(content_alpha())
    })
    .on_click(move |cx| {
      let current = notification.get_untracked();
      let notes = cx.notifications();
      if let Some((key, _)) = current.actions.iter().find(|(key, _)| key == "default") {
        notes.invoke(current.id, key);
      } else {
        notes.dismiss(current.id);
      }
    });

  Stack::new()
    .geometry(slot_rect)
    .style(move || Style::new().translate(0.0, visual_offset()))
    .child(background)
    .child(button)
}
