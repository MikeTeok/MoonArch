//! Clipboard history panel opened from the bar.

use crate::calendar;
use crate::config;
use crate::panels;
use crate::theme::*;
use crabshell::prelude::*;

/// How many clipboard entries are kept and shown.
pub const MAX_ENTRIES: usize = 10;

const WIDTH: f32 = 340.0;
const PAD: u32 = 12;
const INNER: f32 = WIDTH - 2.0 * PAD as f32;
const LIST_INNER: f32 = INNER - 2.0;
const ROW_H: f32 = 48.0;
const LIST_ROWS: usize = 4;
const THUMB_W: u32 = 56;
const THUMB_H: u32 = 32;

/// Embedded single-bar drawer dimensions.
pub const CONTENT_W: f64 = 316.0;
const PAD_X: f64 = PAD as f64;
const HEADER_H: f64 = 28.0;
const SECTION_GAP: f64 = 8.0;
const EMPTY_H: f64 = 120.0;
const BOTTOM_PAD: f64 = 12.0;

const DRAWER_OPEN: Transition = Transition::new(420).easing(Easing::Bezier(0.05, 0.7, 0.1, 1.0));
const DRAWER_CLOSE: Transition = Transition::new(240).easing(Easing::Bezier(0.3, 0.0, 0.8, 0.15));

/// Start clipboard history tracking and keep only the newest [`MAX_ENTRIES`].
pub fn setup(cx: &Cx) {
  let clipboard = cx.clipboard();
  let history = clipboard.history();
  cx.effect(move || {
    let expired = history.with(|all| {
      all.iter()
        .skip(MAX_ENTRIES)
        .map(|entry| entry.id)
        .collect::<Vec<_>>()
    });
    for id in expired {
      clipboard.remove(id);
    }
  });
}

fn content_height(history: ReadSignal<Vec<ClipboardEntry>>) -> impl Fn() -> f64 + Copy + 'static {
  move || {
    let list_h = if history.with(Vec::is_empty) {
      EMPTY_H
    } else {
      let rows = history
        .with(|all| all.len().min(MAX_ENTRIES))
        .clamp(1, LIST_ROWS) as f64;
      rows * ROW_H as f64 + 2.0
    };
    HEADER_H + SECTION_GAP + list_h + BOTTOM_PAD
  }
}

/// Builds the embedded single-bar clipboard drawer state.
pub fn controller(
  cx: &Cx,
  open: Signal<bool>,
  monitor: String,
  anchor_rect: Signal<Rect>,
  single_rect: Signal<Rect>,
) -> Memo<calendar::DrawerFrame> {
  let history = cx.clipboard().history();
  let content_h = content_height(history);
  let info = cx.output_info(monitor);
  let progress = cx.animate(
    move || if open.get() { 1.0_f32 } else { 0.0 },
    move || if open.get_untracked() { DRAWER_OPEN } else { DRAWER_CLOSE },
  );
  cx.memo(move || {
    let is_open = open.get();
    let p = f64::from(progress.get().clamp(0.0, 1.0));
    let _ = anchor_rect.get();
    let _ = single_rect.get();
    let _ = crate::theme::shell_bg();
    let _ = crate::theme::bar_border();
    let b = config::bar();
    let out_w = info.with(|o| o.as_ref().map_or(0.0, |o| o.width as f64));
    let geom = calendar::drawer_layout_right(
      b, out_w, anchor_rect.get(), single_rect.get(), CONTENT_W, content_h(), PAD_X, p,
    );
    let active = !b.split && (is_open || p > 0.001);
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

/// Single-bar embedded clipboard content, positioned inside the bar's shared
/// drawer canvas.
pub fn content(cx: &Cx, open: Signal<bool>, frame: Memo<calendar::DrawerFrame>) -> Stack {
  let history = cx.clipboard().history();
  let content_h = content_height(history);
  let body = content_column(cx, open, move || frame.get().content_alpha as f32);
  calendar::drawer_content(frame, CONTENT_W, content_h, body)
}

fn content_column(cx: &Cx, open: Signal<bool>, alpha: impl Fn() -> f32 + Copy + 'static) -> Column {
  let clipboard = cx.clipboard();
  let history = clipboard.history();
  let list_height = cx.memo(move || {
    let rows = history
      .with(|all| all.len().min(MAX_ENTRIES))
      .clamp(1, LIST_ROWS) as f32;
    rows * ROW_H + 2.0
  });

  let header = Row::new()
    .align(Align::Center)
    .gap(8)
    .style(move || Style::new().width(INNER))
    .child(
      Row::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .style(move || {
          Style::new()
            .width(28.0)
            .height(28.0)
            .radius(8.0)
            .background(accent().with_alpha(0.12))
        })
        .child(icon("clipboard-outline-symbolic", 15, move || Some(accent()))),
    )
    .child(
      Column::new()
        .gap(0)
        .style(move || Style::new().grow(1.0).basis(0.0))
        .child(
          Text::new("Clipboard")
            .style(move || Style::new().font(medium(13.5)).color(text())),
        )
        .child(
          Text::new("Last 10 copies")
            .style(move || Style::new().font(sans(10.5)).color(muted())),
        ),
    )
    .child(
      Button::new(icon("window-close-symbolic", 13, move || Some(muted())))
        .accessible_name("Close clipboard history")
        .style(move || {
          Style::new()
            .width(26.0)
            .height(26.0)
            .radius(13.0)
            .transition(FADE)
        })
        .hover_style(move || Style::new().background(hover()))
        .pressed_style(move || Style::new().scale(0.94))
        .on_click(move |_| open.set(false)),
    );

  let empty_state = Column::new()
    .align(Align::Center)
    .justify(Justify::Center)
    .gap(6)
    .style(move || Style::new().width(INNER).height(120.0))
    .visible(move || history.with(Vec::is_empty))
    .child(
      Row::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .style(move || {
          Style::new()
            .width(40.0)
            .height(40.0)
            .radius(20.0)
            .background(overlay().with_alpha(0.4))
        })
        .child(icon("clipboard-text-outline-symbolic", 20, move || Some(muted()))),
    )
    .child(
      Text::new("No clipboard history")
        .style(move || Style::new().font(medium(12.5)).color(text())),
    )
    .child(
      Text::new("Copy text or an image to see it here.")
        .max_lines(2)
        .style(move || {
          Style::new()
            .font(sans(10.5))
            .color(muted())
            .line_height(1.3)
            .text_align(TextAlign::Center)
            .max_width(INNER - 40.0)
        }),
    );

  let list = ScrollView::new(
    Column::new()
      .style(move || Style::new().width(LIST_INNER))
      .children_keyed(
        move || {
          history.with(|all| all.iter().take(MAX_ENTRIES).cloned().collect())
        },
        |entry: &ClipboardEntry| entry.id,
        move |_cx, entry: Memo<ClipboardEntry>| {
          let item = entry.with(|entry| entry.clone());
          let id = item.id;
          let is_last = move || {
            history.with(|all| {
              all.iter()
                .take(MAX_ENTRIES)
                .last()
                .is_some_and(|last| last.id == id)
            })
          };
          let preview = match item.content {
            ClipboardContent::Text(value) => {
              let collapsed = value.split_whitespace().collect::<Vec<_>>().join(" ");
              let shown = if collapsed.is_empty() {
                String::from("(blank text)")
              } else {
                collapsed
              };
              Column::new()
                .align(Align::Start)
                .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
                .child(
                  Text::new(shown)
                    .max_lines(2)
                    .elide(Elide::End)
                    .style(move || {
                      Style::new()
                        .font(sans(12.5))
                        .color(text())
                        .line_height(1.3)
                    }),
                )
            }
            ClipboardContent::Image(path) => {
              let kind = match path
                .extension()
                .and_then(|extension| extension.to_str())
                .map(str::to_ascii_lowercase)
                .as_deref()
              {
                Some("jpg" | "jpeg") => "JPEG image",
                _ => "PNG image",
              };
              Column::new()
                .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
                .child(
                  Row::new()
                    .align(Align::Center)
                    .gap(8)
                    .child(
                      Image::new(path)
                        .width(THUMB_W)
                        .height(THUMB_H)
                        .fit(Fit::Cover)
                        .decode_size((THUMB_W, THUMB_H))
                        .style(move || Style::new().radius(6.0).clip(true)),
                    )
                    .child(
                      Column::new()
                        .gap(0)
                        .style(move || Style::new().grow(1.0).basis(0.0))
                        .child(
                          Text::new("Image")
                            .style(move || Style::new().font(medium(12.0)).color(text())),
                        )
                        .child(
                          Text::new(kind)
                            .style(move || Style::new().font(sans(10.5)).color(muted())),
                        ),
                    ),
                )
            }
            _ => Column::new()
              .align(Align::Start)
              .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
              .child(
                Text::new("Clipboard item")
                  .style(move || Style::new().font(sans(12.5)).color(muted())),
              ),
          };

          let copy = Button::new(icon("edit-copy-symbolic", 14, move || Some(accent())))
            .accessible_name("Copy to clipboard")
            .style(move || {
              Style::new()
                .width(28.0)
                .height(28.0)
                .radius(8.0)
                .background(accent().with_alpha(0.10))
                .transition(FADE)
            })
            .hover_style(move || Style::new().background(accent().with_alpha(0.22)))
            .pressed_style(move || Style::new().scale(0.94))
            .focus_style(move || Style::new().border(1.0, accent().with_alpha(0.55)))
            .on_click(move |_cx| {
              clipboard.copy(id);
              open.set(false);
            });

          Row::new()
            .align(Align::Center)
            .gap(8)
            .style(move || {
              Style::new()
                .width(LIST_INNER)
                .height(ROW_H)
                .padding(0, 10)
                .border_sides([
                  BorderSide::new(0.0, CLEAR),
                  BorderSide::new(0.0, CLEAR),
                  BorderSide::new(1.0, if is_last() { CLEAR } else { border().with_alpha(0.28) }),
                  BorderSide::new(0.0, CLEAR),
                ])
            })
            .child(preview)
            .child(copy)
        },
      ),
  )
  .style(move || {
    Style::new()
      .width(INNER)
      .height(list_height.get())
      .background(overlay().with_alpha(0.24))
      .border(1.0, border().with_alpha(0.28))
      .radius(12.0)
  })
  .scroll_bar(move || {
    Some(
      Style::new()
        .width(3.0)
        .radius(1.5)
        .background(accent().with_alpha(0.38)),
    )
  })
  .visible(move || !history.with(Vec::is_empty));

  Column::new()
    .gap(8)
    .style(move || Style::new().width(INNER).opacity(alpha()))
    .child(header)
    .child(
      Column::new()
        .style(move || Style::new().width(INNER))
        .child(empty_state)
        .child(list),
    )
}

pub fn panel(cx: &Cx, output: &Output, open: Signal<bool>) -> PanelWindow {
  let rect = cx.signal(Rect::default());
  let card = Column::new()
    .geometry(rect)
    .style(move || panel_style().shadow(SHADOW).width(WIDTH).padding(PAD, PAD))
    .child(content_column(cx, open, || 1.0_f32));

  panels::top_right_blur(cx, open, output, card, rect, 18.0, panels::DROP)
}
