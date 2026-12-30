//! The Warm Moon music panel content and its bar-embedded expansion geometry.

use crate::calendar;
use crate::config;
use crate::theme::*;
use crabshell::prelude::*;
use std::time::Duration;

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

fn fmt_time(d: Duration) -> String {
  let s = d.as_secs();
  format!("{}:{:02}", s / 60, s % 60)
}

/// Turns a player's art URL into one `cx.cover_art` accepts, or `""` so a
/// lookup can fill in for players that send no artwork.
fn normalize_art_url(url: &str) -> String {
  let url = url.trim();
  if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("file://") {
    return url.to_string();
  }
  if url.starts_with('/') {
    return format!("file://{url}");
  }
  String::new()
}

fn percent_encode(s: &str) -> String {
  let mut out = String::new();
  for &b in s.as_bytes() {
    if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
      out.push(b as char);
    } else {
      out.push_str(&format!("%{b:02X}"));
    }
  }
  out
}

fn search_term(p: &Player) -> String {
  let artist = p
    .artists
    .iter()
    .map(|a| a.trim())
    .filter(|a| !a.is_empty())
    .collect::<Vec<_>>()
    .join(" ");
  let title = p.title.trim();
  match (artist.is_empty(), title.is_empty()) {
    (true, true) => String::new(),
    (true, false) => title.to_string(),
    (false, true) => artist,
    (false, false) => format!("{artist} {title}"),
  }
}

fn parse_itunes_art(body: &str) -> Option<String> {
  let json: crabshell::serde_json::Value = crabshell::serde_json::from_str(body).ok()?;
  let first = json.get("results")?.as_array()?.first()?;
  let art = first.get("artworkUrl100")?.as_str()?;
  Some(art.replace("100x100bb", "300x300bb"))
}

fn parse_xesam_url(stdout: &str) -> String {
  let needle = "'xesam:url': <'";
  let Some(start) = stdout.find(needle) else {
    return String::new();
  };
  let rest = &stdout[start + needle.len()..];
  let Some(end) = rest.find("'>") else {
    return String::new();
  };
  let url = rest[..end].trim();
  if url.starts_with("http://") || url.starts_with("https://") {
    url.to_string()
  } else {
    String::new()
  }
}

fn decode_entities(value: &str) -> String {
  value
    .replace("&amp;", "&")
    .replace("&quot;", "\"")
    .replace("&#39;", "'")
    .replace("&#x27;", "'")
    .replace("&lt;", "<")
    .replace("&gt;", ">")
}

fn attr_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
  let lower = tag.to_ascii_lowercase();
  let bytes = lower.as_bytes();
  let mut search = 0;
  while let Some(rel) = lower[search..].find(name) {
    let i = search + rel;
    let before_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
    let mut j = i + name.len();
    if !before_ok {
      search = j;
      continue;
    }
    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
      j += 1;
    }
    if j >= bytes.len() || bytes[j] != b'=' {
      search = j;
      continue;
    }
    j += 1;
    while j < bytes.len() && bytes[j].is_ascii_whitespace() {
      j += 1;
    }
    if j >= bytes.len() {
      return None;
    }
    let quote = bytes[j];
    if quote == b'"' || quote == b'\'' {
      j += 1;
      let start = j;
      while j < bytes.len() && bytes[j] != quote {
        j += 1;
      }
      return tag.get(start..j);
    }
    let start = j;
    while j < bytes.len() && !bytes[j].is_ascii_whitespace() && bytes[j] != b'>' {
      j += 1;
    }
    return tag.get(start..j);
  }
  None
}

fn resolve_url(base: &str, candidate: &str) -> String {
  if candidate.starts_with("http://") || candidate.starts_with("https://") {
    return candidate.to_string();
  }
  if candidate.starts_with("//") {
    return format!("https:{candidate}");
  }
  if candidate.starts_with('/') {
    if let Some(scheme) = base.find("://") {
      let after = &base[scheme + 3..];
      let host_end = after
        .find('/')
        .map(|i| scheme + 3 + i)
        .unwrap_or(base.len());
      return format!("{}{}", &base[..host_end], candidate);
    }
  }
  String::new()
}

/// Extracts the page's `og:image` (or Twitter card image) from HTML.
fn parse_page_image(html: &str, page_url: &str) -> String {
  let lower = html.to_ascii_lowercase();
  let mut search = 0;
  while let Some(rel) = lower[search..].find("<meta") {
    let start = search + rel;
    let end = lower[start..]
      .find('>')
      .map(|i| start + i)
      .unwrap_or(lower.len());
    let tag = &html[start..end];
    let kind = attr_value(tag, "property")
      .or_else(|| attr_value(tag, "name"))
      .unwrap_or("");
    if kind.eq_ignore_ascii_case("og:image") || kind.eq_ignore_ascii_case("twitter:image") {
      if let Some(content) = attr_value(tag, "content") {
        let decoded = decode_entities(content.trim());
        let resolved = resolve_url(page_url, &decoded);
        if !resolved.is_empty() {
          return resolved;
        }
      }
    }
    search = end + 1;
    if search >= lower.len() {
      break;
    }
  }
  String::new()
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
  let direct_art = cx.memo(move || {
    player.with(|p| {
      p.as_ref()
        .map(|p| normalize_art_url(&p.art_url))
        .unwrap_or_default()
    })
  });
  // Players that send no `mpris:artUrl` (browsers, some streams) can still be
  // illustrated: read the track page URL from MPRIS and take its og:image,
  // falling back to an iTunes artwork search for songs.
  let proc_id = cx.memo(move || {
    player.with(|p| {
      p.as_ref()
        .filter(|p| normalize_art_url(&p.art_url).is_empty())
        .map(|p| p.id.clone())
        .unwrap_or_default()
    })
  });
  let meta_proc = cx.process(move || {
    let id = proc_id.get();
    if id.is_empty() {
      return Vec::new();
    }
    vec![
      "gdbus".to_owned(),
      "call".to_owned(),
      "--session".to_owned(),
      "--dest".to_owned(),
      id,
      "--object-path".to_owned(),
      "/org/mpris/MediaPlayer2".to_owned(),
      "--method".to_owned(),
      "org.freedesktop.DBus.Properties.Get".to_owned(),
      "org.mpris.MediaPlayer2.Player".to_owned(),
      "Metadata".to_owned(),
    ]
  });
  let page_url = cx.memo(move || parse_xesam_url(&meta_proc.stdout().get()));
  let page = cx.http_get(move || page_url.get()).max_size(2 * 1024 * 1024);
  let page_image = cx.memo(move || {
    if page.loading().get() || page_url.get().is_empty() {
      return String::new();
    }
    parse_page_image(&page.body().get().unwrap_or_default(), &page_url.get())
  });
  let itunes_url = cx.memo(move || {
    if !direct_art.get().is_empty() || page.loading().get() || !page_image.get().is_empty() {
      return String::new();
    }
    player.with(|p| {
      let Some(p) = p.as_ref() else {
        return String::new();
      };
      let term = search_term(p);
      if term.is_empty() {
        String::new()
      } else {
        format!(
          "https://itunes.apple.com/search?term={}&media=music&entity=song&limit=1",
          percent_encode(&term)
        )
      }
    })
  });
  let itunes = cx.http_get(move || itunes_url.get()).max_size(512 * 1024);
  let itunes_art = cx.memo(move || {
    if itunes.loading().get() || itunes_url.get().is_empty() {
      return String::new();
    }
    parse_itunes_art(&itunes.body().get().unwrap_or_default()).unwrap_or_default()
  });
  let art_url = cx.memo(move || {
    let direct = direct_art.get();
    if !direct.is_empty() {
      return direct;
    }
    let page = page_image.get();
    if !page.is_empty() {
      return page;
    }
    itunes_art.get()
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
        .grow(1.0)
        .height(8.0)
        .radius(4.0)
        .background(Color::rgb(0x6e, 0x6e, 0x6e)),
    )
    .fill_style(move || Style::new().radius(4.0).background(secondary()))
    .handle_style(move || Style::new().width(1.0).height(1.0).background(CLEAR));

  let time_now = cx.memo(move || {
    let (_, at, len) = progress.get();
    if dragging.get() {
      fmt_time(len.mul_f32(value.get()))
    } else {
      fmt_time(at)
    }
  });
  let time_total = cx.memo(move || fmt_time(progress.get().2));
  let time_style = move || Style::new().font(mono(10.5)).color(muted());
  let progress_row = Row::new()
    .align(Align::Center)
    .gap(6)
    .style(move || Style::new().width(VBOX_W as f32).height(12.0))
    .child(
      Text::new(move || time_now.get())
        .style(move || time_style().width(34.0)),
    )
    .child(bar)
    .child(
      Text::new(move || time_total.get()).style(move || {
        time_style()
          .width(34.0)
          .text_align(TextAlign::End)
      }),
    );

  let vbox = Column::new()
    .style(move || Style::new().width(VBOX_W as f32).height(CONTENT_H as f32))
    .gap(0)
    .child(Row::new().style(move || Style::new().height(4.0)))
    .child(title_row)
    .child(Row::new().style(move || Style::new().height(4.0)))
    .child(controls)
    .child(Row::new().style(move || Style::new().height(6.0)))
    .child(progress_row);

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
