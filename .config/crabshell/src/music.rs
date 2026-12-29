//! The music panel: album art, title/artist, previous/play/next and a
//! seek bar, styled after Warm Moon's expanding music bar.

use crate::panels;
use crate::theme::*;
use crabshell::prelude::*;
use std::path::PathBuf;
use std::time::Duration;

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
        .or(all.first())
        .cloned()
    })
  })
}

pub fn panel(cx: &Cx, output: &Output, open: Signal<bool>) -> PanelWindow {
  let rect = cx.signal(Rect::default());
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

  // Album art or a music note placeholder.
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

  let card = Column::new()
    .geometry(rect)
    .style(move || panel_style().shadow(SHADOW).width(560.0).padding(20, 20))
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

  panels::top_center_blur(cx, open, output, card, rect, 18.0)
}

#[allow(dead_code)]
fn _unused(_: PathBuf) {}
