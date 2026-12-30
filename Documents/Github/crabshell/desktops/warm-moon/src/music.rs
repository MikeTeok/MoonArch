//! The Warm Moon music panel content and its bar-embedded expansion geometry.

use crate::calendar;
use crate::config;
use crate::theme::*;
use crabshell::prelude::*;

/// Warm Moon `.music_hbox` / `.music_vbox` measurements.
pub const PANEL_PAD_X: f64 = 16.0;
pub const ART_SIZE: f64 = 100.0;
pub const COL_GAP: f64 = 16.0;
pub const VBOX_W: f64 = 270.0;
pub const CONTENT_W: f64 = ART_SIZE + COL_GAP + VBOX_W;
pub const CONTENT_H: f64 = 100.0;
pub const PAD_BOTTOM: f64 = 14.0;
pub const PANEL_CONTENT_H: f64 = CONTENT_H + PAD_BOTTOM;

pub const MUSIC_GLYPH_PREVIOUS: &str = "\u{f04ae}";
pub const MUSIC_GLYPH_NEXT: &str = "\u{f04ad}";
pub const MUSIC_GLYPH_PLAY: &str = "\u{f04b}";
pub const MUSIC_GLYPH_PAUSE: &str = "\u{f04c}";
pub const MUSIC_GLYPH_STOP: &str = "\u{f04d}";
pub const MUSIC_GLYPH_NOTE: &str = "\u{f001}";

const MARQUEE_TICK_MS: u32 = 3_600_000;
const MARQUEE_DELAY: f64 = 0.8;
const MARQUEE_SPEED: f64 = 28.0;
pub const MARQUEE_GAP: f32 = 40.0;

const OPEN: Transition = Transition::new(420).easing(Easing::Bezier(0.05, 0.7, 0.1, 1.0));
const CLOSE: Transition = Transition::new(240).easing(Easing::Bezier(0.3, 0.0, 0.8, 0.15));

/// Warm Moon's track label: `artist - title`, or whichever side exists.
pub fn track_label(p: &Player) -> String {
  let artist = p.artists.join(", ");
  let artist = artist.trim();
  let title = p.title.trim();
  match (artist.is_empty(), title.is_empty()) {
    (true, true) => String::new(),
    (true, false) => title.to_string(),
    (false, true) => artist.to_string(),
    (false, false) => format!("{artist} - {title}"),
  }
}

/// Expands the music bar pill into its panel below, anchored at the music bar's
/// left edge and growing right/down like Warm Moon's `.music_ctrl`.
pub fn controller(
  cx: &Cx,
  open: Signal<bool>,
  monitor: String,
  music_rect: Signal<Rect>,
  single_rect: Signal<Rect>,
) -> Memo<calendar::DrawerFrame> {
  let info = cx.output_info(monitor);
  let progress = cx.animate(
    move || if open.get() { 1.0_f32 } else { 0.0 },
    move || if open.get_untracked() { OPEN } else { CLOSE },
  );
  cx.memo(move || {
    let is_open = open.get();
    let p = f64::from(progress.get().clamp(0.0, 1.0));
    let _ = single_rect.get();
    let _ = crate::theme::shell_bg();
    let _ = crate::theme::bar_border();
    let b = config::bar();
    let out_w = info.with(|o| o.as_ref().map_or(0.0, |o| o.width as f64));
    let geom = calendar::drawer_layout_left(
      b,
      out_w,
      music_rect.get(),
      single_rect.get(),
      CONTENT_W,
      PANEL_CONTENT_H,
      PANEL_PAD_X,
      p,
    );
    let active = is_open || p > 0.001;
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
  })
}

/// A single-line Warm Moon title: centred when it fits, ellipsized while
/// paused, or marquee-scrolled while playing when it overflows.
pub fn scroll_title(
  cx: &Cx,
  source: Memo<String>,
  playing: impl Fn() -> bool + Copy + 'static,
  max_w: f32,
  gap_px: f32,
  height: f32,
  size: f32,
) -> Stack {
  let measured = cx.signal(Size::new(0.0, 0.0));
  let overflow = cx.memo(move || measured.with(|s| s.width > max_w + 0.5));
  let viewport_w = cx.memo(move || measured.with(|s| s.width.min(max_w)).max(0.0));
  let tick = cx.cycle(
    move || playing() && overflow.get(),
    Transition::new(MARQUEE_TICK_MS).easing(Easing::Linear),
  );
  let font_style = move || {
    Style::new()
      .font(sans(size))
      .line_height(1.0)
      .color(text())
  };
  let static_row = Row::new()
    .align(Align::Center)
    .justify(Justify::Start)
    .style(move || Style::new().width(viewport_w.get()).height(height))
    .visible(move || !(playing() && overflow.get()))
    .child(
      Text::new(move || source.get())
        .elide(Elide::End)
        .measured(measured)
        .style(font_style),
    );
  let scroll_row = Row::new()
    .align(Align::Center)
    .gap(gap_px.round().max(1.0) as u32)
    .style(move || {
      let p = f64::from(tick.get());
      let w = f64::from(measured.with(|s| s.width));
      let elapsed = p * f64::from(MARQUEE_TICK_MS) / 1000.0;
      let gap = f64::from(gap_px);
      let offset = if elapsed <= MARQUEE_DELAY || w <= 0.0 {
        0.0
      } else {
        ((elapsed - MARQUEE_DELAY) * MARQUEE_SPEED).rem_euclid(w + gap.max(1.0))
      };
      Style::new().translate(-offset as f32, 0.0)
    })
    .visible(move || playing() && overflow.get())
    .child(Text::new(move || source.get()).style(font_style))
    .child(Text::new(move || source.get()).style(font_style));
  Stack::new()
    .style(move || Style::new().width(viewport_w.get()).height(height).clip(true))
    .child(static_row)
    .child(scroll_row)
}

fn player(cx: &Cx) -> Memo<Option<Player>> {
  let players = cx.mpris().players();
  cx.memo(move || {
    players.with(|all| {
      all.iter()
        .find(|p| p.status == PlaybackStatus::Playing)
        .or_else(|| all.iter().find(|p| p.status != PlaybackStatus::Stopped))
        .or_else(|| all.first())
        .cloned()
    })
  })
}

pub fn content(cx: &Cx, frame: Memo<calendar::DrawerFrame>) -> Stack {
  let player = player(cx);
  let art_url = cx.memo(move || {
    player.with(|p| p.as_ref().map(|p| p.art_url.clone()).unwrap_or_default())
  });
  let cover = cx.cover_art(move || art_url.get());
  let art = cx.memo(move || cover.get());
  let title = cx.memo(move || player.with(|p| p.as_ref().map(track_label).unwrap_or_default()));
  let playing = move || {
    player.with(|p| {
      p.as_ref()
        .is_some_and(|p| p.status == PlaybackStatus::Playing)
    })
  };
  let id = move || player.with(|p| p.as_ref().map(|p| p.id.clone()).unwrap_or_default());

  let position = cx
    .mpris()
    .position(move || player.with(|p| p.as_ref().map(|p| p.id.clone())));
  let progress = cx.memo(move || {
    let at = position.get();
    let len = player.with(|p| p.as_ref().and_then(|p| p.length).unwrap_or_default());
    let frac = if len.is_zero() {
      0.0
    } else {
      (at.as_secs_f32() / len.as_secs_f32()).clamp(0.0, 1.0)
    };
    (frac, at, len)
  });

  // Album art: rounded 100px thumbnail, or a quiet note tile, like Warm Moon.
  let cover_widget = Stack::new()
    .style(move || {
      Style::new()
        .width(ART_SIZE as f32)
        .height(ART_SIZE as f32)
        .radius(8.0)
        .background(base().with_alpha(0.55))
        .clip(true)
    })
    .child(
      Text::new(MUSIC_GLYPH_NOTE).style(move || {
        Style::new()
          .font(nerd(38.0))
          .line_height(1.0)
          .color(muted())
          .align_self(Align::Center)
          .justify_self(Align::Center)
      }),
    )
    .child(
      Image::new(move || art.get().unwrap_or_default())
        .width(100)
        .height(100)
        .fit(Fit::Cover)
        .decode_size((200, 200))
        .transition(ImageTransition::crossfade(Transition::new(300)))
        .visible(move || art.with(Option::is_some)),
    );

  let title_row = Row::new()
    .align(Align::Center)
    .justify(Justify::Center)
    .style(move || Style::new().width(VBOX_W as f32).height(18.0))
    .child(scroll_title(
      cx,
      title,
      playing,
      VBOX_W as f32,
      MARQUEE_GAP,
      18.0,
      14.0,
    ));

  let prev_hover = cx.signal(false);
  let play_hover = cx.signal(false);
  let stop_hover = cx.signal(false);
  let next_hover = cx.signal(false);
  let control_style = move || Style::new().height(48.0).padding(0, 16).transition(FADE);
  let previous = Button::new(
    Text::new(MUSIC_GLYPH_PREVIOUS).style(move || {
      Style::new()
        .font(nerd(48.0))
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
        MUSIC_GLYPH_PAUSE
      } else {
        MUSIC_GLYPH_PLAY
      })
      .to_owned()
    })
    .style(move || {
      Style::new()
        .font(nerd(32.0))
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
    Text::new(MUSIC_GLYPH_STOP).style(move || {
      Style::new()
        .font(nerd(32.0))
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
    Text::new(MUSIC_GLYPH_NEXT).style(move || {
      Style::new()
        .font(nerd(48.0))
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

  let controls = Row::new()
    .align(Align::Center)
    .justify(Justify::Center)
    .style(move || Style::new().width(VBOX_W as f32).height(48.0))
    .child(previous)
    .child(play)
    .child(stop)
    .child(next);

  // Seek bar: Warm Moon's #6e6e6e trough filled with the pine secondary.
  let value = cx.signal(0.0_f32);
  let dragging = cx.signal(false);
  cx.effect(move || {
    let f = progress.get().0;
    if !dragging.get_untracked() {
      value.set(f);
    }
  });
  let seek = cx.clone();
  cx.effect(move || {
    if !dragging.get() {
      return;
    }
    let v = value.get();
    untrack(|| {
      player.with(|p| {
        if let Some(p) = p.as_ref().filter(|p| p.can_seek) {
          let len = p.length.unwrap_or_default();
          seek.mpris().set_position(&p.id, len.mul_f32(v));
        }
      })
    });
  });

  let bar = Slider::new(value)
    .range(0.0, 1.0)
    .step(0.001)
    .wheel_step(0.02)
    .dragging(dragging)
    .style(
      move || Style::new()
        .width(VBOX_W as f32)
        .height(8.0)
        .radius(4.0)
        .background(Color::rgb(0x6e, 0x6e, 0x6e)),
    )
    .fill_style(move || Style::new().radius(4.0).background(secondary()))
    .handle_style(move || Style::new().width(1.0).height(1.0).background(CLEAR));

  let vbox = Column::new()
    .style(move || Style::new().width(VBOX_W as f32).height(CONTENT_H as f32))
    .gap(0)
    .child(Row::new().style(move || Style::new().height(4.0)))
    .child(title_row)
    .child(Row::new().style(move || Style::new().height(4.0)))
    .child(controls)
    .child(Row::new().style(move || Style::new().height(6.0)))
    .child(bar);

  let body = Row::new()
    .align(Align::Start)
    .gap(COL_GAP.round() as u32)
    .style(move || Style::new().width(CONTENT_W as f32).height(PANEL_CONTENT_H as f32))
    .child(cover_widget)
    .child(vbox);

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
    .child(body.style(move || {
      let f = frame.with(|f| *f);
      let dy = if f.geom.split {
        0.0
      } else {
        (f.progress - 1.0) * (calendar::PANEL_GAP + PANEL_CONTENT_H)
      };
      Style::new()
        .left((f.geom.content_x - f.geom.panel.x) as f32)
        .top(dy as f32)
        .width(CONTENT_W as f32)
        .height(PANEL_CONTENT_H as f32)
        .opacity(f.content_alpha as f32)
    }))
}
