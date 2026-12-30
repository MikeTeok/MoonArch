//! The music panel content and its bar-embedded expansion geometry.

use crate::calendar;
use crate::config;
use crate::theme::*;
use crabshell::prelude::*;
use std::time::Duration;

pub const PANEL_W: f32 = 560.0;
pub const PANEL_CONTENT_H: f32 = 220.0;

const OPEN: Transition = Transition::new(420).easing(Easing::Bezier(0.05, 0.7, 0.1, 1.0));
const CLOSE: Transition = Transition::new(240).easing(Easing::Bezier(0.3, 0.0, 0.8, 0.15));

/// Expands the music bar pill into its panel below, like the calendar drawer.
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
    let geom = calendar::drawer_layout(
      b,
      out_w,
      music_rect.get(),
      single_rect.get(),
      f64::from(PANEL_W),
      f64::from(PANEL_CONTENT_H),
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

fn fmt_time(d: Duration) -> String {
  let s = d.as_secs();
  format!("{}:{:02}", s / 60, s % 60)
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

  let cover_widget = Stack::new()
    .style(
      move || Style::new()
        .width(150.0)
        .height(150.0)
        .radius(18.0)
        .background(surface())
        .clip(true)
        .border(1.0, highlight_med()),
    )
    .child(
      icon("folder-music-symbolic", 54, move || Some(faint()))
        .style(move || Style::new().align_self(Align::Center).justify_self(Align::Center)),
    )
    .child(
      Image::new(move || art.get().unwrap_or_default())
        .width(150)
        .height(150)
        .fit(Fit::Cover)
        .decode_size((300, 300))
        .transition(ImageTransition::crossfade(Transition::new(300)))
        .visible(move || art.with(Option::is_some)),
    );

  let title = Text::new(move || {
    player.with(|p| {
      p.as_ref()
        .map_or_else(|| "Nothing playing".into(), |p| p.title.clone())
    })
  })
  .elide(Elide::End)
  .style(move || Style::new().font(medium(17.0)).color(text()).max_width(360.0));

  let artists = Text::new(move || {
    player.with(|p| p.as_ref().map(|p| p.artists.join(", ")).unwrap_or_default())
  })
  .elide(Elide::End)
  .style(move || Style::new().font(sans(13.5)).color(accent()).max_width(360.0));

  let album = Text::new(move || {
    player.with(|p| p.as_ref().map(|p| p.album.clone()).unwrap_or_default())
  })
  .elide(Elide::End)
  .style(move || Style::new().font(sans(12.5)).color(muted()).max_width(360.0));

  let small = |glyph: &'static str, name: &'static str, f: fn(&Cx, &str)| {
    Button::new(icon(glyph, 22, move || Some(text())))
      .accessible_name(name)
      .style(move || Style::new().padding(9, 9).radius(20.0).transition(FADE))
      .hover_style(move || Style::new().background(highlight_med()))
      .on_click(move |cx| f(cx, &id()))
  };

  let transport = Row::new()
    .align(Align::Center)
    .gap(16)
    .child(small("media-skip-backward-symbolic", "Previous", |cx, id| {
      cx.mpris().previous(id)
    }))
    .child(
      Button::new(
        Icon::new(move || {
          named(if playing() {
            "media-playback-pause-symbolic"
          } else {
            "media-playback-start-symbolic"
          })
        })
        .size(22)
        .tint(move || Some(on_accent())),
      )
      .accessible_name("Play or pause")
      .style(
        move || Style::new()
          .width(46.0)
          .height(46.0)
          .radius(23.0)
          .background(accent())
          .transition(FADE),
      )
      .hover_style(move || Style::new().background(accent_deep()))
      .on_click(move |cx| cx.mpris().play_pause(&id())),
    )
    .child(small("media-skip-forward-symbolic", "Next", |cx, id| {
      cx.mpris().next(id)
    }))
    .child(Spacer::new())
    .child(
      Button::new(icon("media-playlist-repeat-symbolic", 18, move || Some(muted())))
        .accessible_name("Stop")
        .style(move || Style::new().padding(8, 8).radius(16.0))
        .hover_style(move || Style::new().background(highlight_med()))
        .on_click(move |cx| cx.mpris().stop(&id())),
    );

  // Seek bar, updating once a second while playing and seeking while dragged.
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
        .grow(1.0)
        .height(10.0)
        .radius(5.0)
        .background(track()),
    )
    .fill_style(move || Style::new().radius(5.0).background(accent()))
    .handle_style(move || Style::new().width(16.0).height(16.0).radius(8.0).background(text()));

  let seek_row = Row::new()
    .align(Align::Center)
    .gap(10)
    .style(move || Style::new().width(510.0))
    .child(
      Text::new({
        let progress = progress;
        move || fmt_time(progress.get().1)
      })
      .style(move || Style::new().font(mono(11.5)).color(muted()).width(44.0)),
    )
    .child(bar)
    .child(
      Text::new(move || fmt_time(progress.get().2)).style(
        move || Style::new()
          .font(mono(11.5))
          .color(muted())
          .width(44.0)
          .text_align(TextAlign::End),
      ),
    );

  let body = Column::new()
    .style(move || Style::new().width(PANEL_W).height(PANEL_CONTENT_H).padding(20, 20))
    .gap(14)
    .child(
      Row::new()
        .align(Align::Center)
        .gap(18)
        .child(cover_widget)
        .child(
          Column::new()
            .gap(5)
            .style(move || Style::new().grow(1.0).shrink(1.0))
            .child(Text::new("NOW PLAYING").style(move || Style::new().font(medium(10.5)).color(muted())))
            .child(title)
            .child(artists)
            .child(album)
            .child(Row::new().style(move || Style::new().height(4.0)))
            .child(transport),
        ),
    )
    .child(seek_row);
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
        (f.progress - 1.0) * (calendar::PANEL_GAP + f64::from(PANEL_CONTENT_H))
      };
      Style::new()
        .left((f.geom.content_x - f.geom.panel.x) as f32)
        .top(dy as f32)
        .width(PANEL_W)
        .height(PANEL_CONTENT_H)
        .opacity(f.content_alpha as f32)
    }))
}
