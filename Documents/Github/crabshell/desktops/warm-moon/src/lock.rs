//! The lock screen: the chosen wallpaper behind a big clock, the date and a
//! PAM-checked password field. Locks on suspend and from the session menu.

use crate::state;
use crate::theme::*;
use crabshell::prelude::*;
use std::path::PathBuf;
use std::rc::Rc;

const SERVICE: &str = "crabshell";

pub fn setup(cx: &Cx) {
  let sh = state::shell(cx);
  let locked = sh.locked;

  let pam = cx.pam(SERVICE);
  let state = pam.state();
  let entry = cx.signal(String::new());
  let notice = cx.signal(String::new());

  cx.effect(move || match state.get() {
    PamState::Asking { message, .. } => notice.set(message),
    PamState::Done(result) => {
      entry.set(String::new());
      match result {
        PamResult::Success => {
          notice.set(String::new());
          locked.set(false);
        }
        PamResult::Failure => notice.set("Wrong password, try again".into()),
        PamResult::Error { message, .. } => notice.set(message),
        _ => notice.set("Authentication failed".into()),
      }
    }
    _ => {}
  });

  let accept = Rc::new(move |text: &str| match state.get_untracked() {
    PamState::Asking { .. } => {
      pam.respond(text);
      entry.set(String::new());
    }
    PamState::Busy => {}
    _ if text.is_empty() => {}
    _ => {
      notice.set(String::new());
      pam.check(text);
      entry.set(String::new());
    }
  });

  let logind = cx.logind();
  let sleeping = logind.preparing_for_sleep();
  cx.effect(move || {
    if sleeping.get() {
      locked.set(true);
    }
  });

  let refused = cx.signal(false);
  let shown = cx.session_lock(
    SessionLock::new()
      .locked(move || locked.get())
      .refused(refused)
      .style(move || Style::new().background(base()).color(text()).font(sans(14.0)))
      .on_key(move |_, key| {
        if key.key == Key::Escape {
          entry.set(String::new());
          return true;
        }
        false
      })
      .surface(move |cx, output| {
        let accept = Rc::clone(&accept);
        screen(cx, output, sh.wall, entry, notice, accept)
      }),
  );
  logind.delay_sleep_until(move || shown.get() || refused.get());
  cx.effect(move || {
    if refused.get() {
      locked.set(false);
    }
  });
}

fn screen(
  cx: &Cx,
  output: &Output,
  wallpaper: Signal<String>,
  entry: Signal<String>,
  notice: Signal<String>,
  accept: Rc<dyn Fn(&str)>,
) -> Stack {
  let clock = cx.clock(Precision::Minute);
  let info = cx.output_info(output.name());
  let size = cx.memo(move || info.with(|o| o.as_ref().map_or((1920, 1080), |o| (o.width, o.height))));
  Stack::new()
    .child(
      Image::new(move || PathBuf::from(wallpaper.get()))
        .width(move || size.get().0)
        .height(move || size.get().1)
        .decode_size(move || Some((size.get().0 / 4, size.get().1 / 4)))
        .fit(Fit::Cover)
        .brightness(0.5),
    )
    .child(
      Column::new()
        .style(move || Style::new().width(size.get().0 as f32).height(size.get().1 as f32))
        .align(Align::Center)
        .justify(Justify::Center)
        .gap(6)
        .child(
          Text::new(move || clock.get().strftime("%H:%M").to_string())
            .style(move || Style::new().font(medium(96.0)).color(text())),
        )
        .child(
          Text::new(move || clock.get().strftime("%A, %d %B").to_string())
            .style(move || Style::new().font(sans(20.0)).color(accent())),
        )
        .child(Row::new().style(move || Style::new().height(18.0)))
        .child(
          Row::new()
            .gap(10)
            .align(Align::Center)
            .style(
              move || Style::new()
                .width(320.0)
                .padding(8, 16)
                .radius(22.0)
                .background(shell_bg())
                .border(1.0, bar_border()),
            )
            .child(icon("system-lock-screen-symbolic", 18, move || Some(muted())))
            .child(
              TextInput::new(entry)
                .password(true)
                .placeholder("Password")
                .focus(true)
                .selection_color(accent().with_alpha(0.4))
                .on_accept(move |_, text| accept(text))
                .style(move || Style::new().grow(1.0).font(sans(15.0)).color(text())),
            ),
        )
        .child(
          Text::new(move || notice.get())
            .style(move || Style::new().font(sans(13.0)).color(danger()).height(20.0)),
        ),
    )
}
