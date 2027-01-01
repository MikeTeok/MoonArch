//! Clipboard history panel opened from the bar.

use crate::panels;
use crate::theme::*;
use crabshell::prelude::*;

const WIDTH: f32 = 400.0;
const PAD: u32 = 12;
const INNER: f32 = WIDTH - 2.0 * PAD as f32;
const LIST_W: f32 = INNER - 8.0;
const LIST_MAX: f32 = 360.0;
const ROW_ESTIMATE: f32 = 76.0;
const THUMB_W: u32 = 104;
const THUMB_H: u32 = 56;

pub fn panel(cx: &Cx, output: &Output, open: Signal<bool>) -> PanelWindow {
  let clipboard = cx.clipboard();
  let history = clipboard.history();
  let rect = cx.signal(Rect::default());

  let list_height = cx.memo(move || {
    let count = history.with(Vec::len);
    (count as f32 * ROW_ESTIMATE).clamp(ROW_ESTIMATE, LIST_MAX)
  });

  let header = Row::new()
    .align(Align::Center)
    .gap(8)
    .style(move || Style::new().width(INNER))
    .child(icon("clipboard-outline-symbolic", 18, move || Some(accent())))
    .child(
      Text::new("Clipboard")
        .style(move || Style::new().font(medium(15.0)).color(text()).grow(1.0).basis(0.0)),
    );

  let empty_state = Column::new()
    .align(Align::Center)
    .justify(Justify::Center)
    .gap(6)
    .style(move || Style::new().width(INNER).height(132.0))
    .visible(move || history.with(Vec::is_empty))
    .child(icon("clipboard-text-outline-symbolic", 30, move || Some(muted())))
    .child(
      Text::new("Nothing copied yet")
        .style(move || Style::new().font(medium(13.0)).color(text())),
    )
    .child(
      Text::new("Copy text or an image and it will appear here.")
        .max_lines(2)
        .style(move || {
          Style::new()
            .font(sans(11.5))
            .color(muted())
            .text_align(TextAlign::Center)
            .max_width(INNER - 40.0)
        }),
    );

  let list = ScrollView::new(
    Column::new()
      .gap(6)
      .style(move || Style::new().width(LIST_W))
      .children_keyed(
        move || history.with(|all| all.clone()),
        |entry: &ClipboardEntry| entry.id,
        move |_cx, entry: Memo<ClipboardEntry>| {
          let item = entry.with(|entry| entry.clone());
          let id = item.id;
          let preview = match item.content {
            ClipboardContent::Text(value) => {
              let trimmed = value.trim();
              let shown = if trimmed.is_empty() {
                value.clone()
              } else {
                trimmed.to_owned()
              };
              Column::new()
                .align(Align::Start)
                .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
                .child(
                  Text::new(shown)
                    .max_lines(3)
                    .elide(Elide::End)
                    .style(move || {
                      Style::new()
                        .font(sans(12.5))
                        .color(text())
                        .line_height(1.35)
                    }),
                )
            }
            ClipboardContent::Image(path) => Column::new()
              .align(Align::Start)
              .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
              .child(
                Image::new(path)
                  .width(THUMB_W)
                  .height(THUMB_H)
                  .fit(Fit::Cover)
                  .decode_size((THUMB_W, THUMB_H))
                  .style(move || Style::new().radius(8.0).clip(true)),
              ),
            _ => Column::new()
              .align(Align::Start)
              .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
              .child(
                Text::new("Clipboard item")
                  .style(move || Style::new().font(sans(12.5)).color(muted())),
              ),
          };

          let copy = Button::new(icon("edit-copy-symbolic", 16, move || Some(accent())))
            .accessible_name("Copy to clipboard")
            .style(move || {
              Style::new()
                .padding(8, 8)
                .radius(8.0)
                .background(accent().with_alpha(0.10))
                .transition(FADE)
            })
            .hover_style(move || Style::new().background(accent().with_alpha(0.22)))
            .pressed_style(move || Style::new().scale(0.94))
            .on_click(move |_cx| {
              clipboard.copy(id);
              open.set(false);
            });

          Row::new()
            .align(Align::Center)
            .gap(10)
            .style(move || {
              Style::new()
                .width(LIST_W)
                .padding(8, 9)
                .radius(10.0)
                .background(overlay().with_alpha(0.32))
            })
            .child(preview)
            .child(copy)
        },
      ),
  )
  .style(move || Style::new().width(INNER).height(list_height.get()))
  .scroll_bar(move || {
    Some(
      Style::new()
        .width(5.0)
        .radius(3.0)
        .background(accent().with_alpha(0.38)),
    )
  })
  .visible(move || !history.with(Vec::is_empty));

  let card = Column::new()
    .geometry(rect)
    .style(move || panel_style().shadow(SHADOW).width(WIDTH).padding(PAD, PAD))
    .gap(10)
    .child(header)
    .child(
      Column::new()
        .style(move || Style::new().width(INNER))
        .child(empty_state)
        .child(list),
    );

  panels::top_right_blur(cx, open, output, card, rect, 18.0, panels::DROP)
}
