//! Warm Moon login screen for greetd: the shared (or bundled pink clouds)
//! wallpaper behind a clock, date and a glass sign-in card. Accounts are
//! detected automatically, so signing in only asks for a password (with a
//! user picker when there is more than one). After a successful login the
//! screen fades to the Rosé Pine Moon base colour while Hyprland starts, and
//! the console palette is prepared by the session wrapper (or before the
//! greeter exits) so there is no black TTY flash during the handoff.

use crabshell::prelude::*;
use std::ffi::CStr;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Set by the session wrapper once `--prepare-console` succeeded.
const CONSOLE_READY_ENV: &str = "WARM_MOON_CONSOLE_READY";

const FONT: &[u8] = include_bytes!("assets/Rubik-VF.ttf");
const MONO: &[u8] = include_bytes!("assets/CascadiaCode-VF.ttf");
const FALLBACK: &[u8] = include_bytes!("assets/pink-clouds.jpg");

/// What greetd starts after a successful login.
const SESSION: &[&str] = &["start-hyprland"];

const TEXT: Color = Color::hex("#e0def4");
const MUTED: Color = Color::hex("#908caa");
const ACCENT: Color = Color::hex("#c4a7e7");
const ACCENT_HOVER: Color = Color::hex("#d9c1ff");
const LOVE: Color = Color::hex("#eb6f92");
const BASE: Color = Color::hex("#232136");
const DARK: Color = Color::rgb(0x23, 0x21, 0x36);
const VEIL: Color = Color::rgba(0x23, 0x21, 0x36, 0x66);
const CARD: Color = Color::rgba(0x23, 0x21, 0x36, 0xd9);
const FIELD: Color = Color::rgba(0x2a, 0x27, 0x3f, 0xff);
const CHIP: Color = Color::rgba(0x39, 0x35, 0x52, 0x99);
const BORDER: Color = Color::rgba(0x56, 0x52, 0x6e, 0xbb);

const ENTER: Transition = Transition::new(650).easing(Easing::Bezier(0.16, 1.0, 0.3, 1.0));
const UI_OUT: Transition = Transition::new(280).easing(Easing::Bezier(0.4, 0.0, 1.0, 1.0));
const BG_FADE: Transition = Transition::new(650).easing(Easing::Bezier(0.4, 0.0, 0.2, 1.0));
const WELCOME_IN: Transition =
  Transition::new(420).easing(Easing::Bezier(0.16, 1.0, 0.3, 1.0));
const WELCOME_OUT: Transition = Transition::new(300).easing(Easing::Bezier(0.4, 0.0, 0.2, 1.0));
const SHAKE: Transition = Transition::new(480).easing(Easing::Linear);

#[derive(Clone)]
struct User {
  username: String,
  display_name: String,
  avatar: Option<PathBuf>,
}

fn c_string(ptr: *const libc::c_char) -> String {
  if ptr.is_null() {
    return String::new();
  }
  // SAFETY: `ptr` comes from libc's passwd entry and is NUL-terminated.
  unsafe { CStr::from_ptr(ptr) }
    .to_string_lossy()
    .into_owned()
}

/// Regular human accounts from NSS, in UID order.
///
/// Accounts with a system UID, a nologin/false shell or no home directory
/// are skipped, as are `nobody` and other unprivileged system users.
fn system_users() -> Vec<User> {
  let mut found: Vec<(u32, User)> = Vec::new();
  // SAFETY: getpwent is called sequentially on the main thread at startup
  // and paired with setpwent/endpwent.
  unsafe {
    libc::setpwent();
    loop {
      let passwd = libc::getpwent();
      if passwd.is_null() {
        break;
      }
      let passwd = &*passwd;
      let uid = passwd.pw_uid as u32;
      if !(1000..65534).contains(&uid) {
        continue;
      }

      let username = c_string(passwd.pw_name);
      if username.is_empty() {
        continue;
      }

      let shell = c_string(passwd.pw_shell);
      let shell_name = Path::new(&shell)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
      if shell_name.is_empty()
        || shell_name.ends_with("nologin")
        || shell_name.ends_with("false")
      {
        continue;
      }

      let home_text = c_string(passwd.pw_dir);
      if home_text.is_empty() {
        continue;
      }
      let home = PathBuf::from(&home_text);
      if !home.is_dir() {
        continue;
      }

      let gecos = c_string(passwd.pw_gecos);
      let real_name = gecos.split(',').next().unwrap_or("").trim();
      let display_name = if real_name.is_empty() {
        username.clone()
      } else {
        real_name.to_owned()
      };

      let mut avatar = None;
      for candidate in [home.join(".face.icon"), home.join(".face")] {
        if candidate.is_file() {
          avatar = Some(candidate);
          break;
        }
      }
      if avatar.is_none() {
        let account_icon = Path::new("/var/lib/AccountsService/icons").join(&username);
        if account_icon.is_file() {
          avatar = Some(account_icon);
        }
      }

      found.push((
        uid,
        User {
          username,
          display_name,
          avatar,
        },
      ));
    }
    libc::endpwent();
  }

  found.sort_by(|a, b| {
    a.0.cmp(&b.0)
      .then_with(|| a.1.username.cmp(&b.1.username))
  });
  found.into_iter().map(|(_, user)| user).collect()
}

fn clean_message(message: &str) -> String {
  let one_line = message.split_whitespace().collect::<Vec<_>>().join(" ");
  if one_line.chars().count() > 96 {
    let mut shortened: String = one_line.chars().take(95).collect();
    shortened.push('…');
    shortened
  } else {
    one_line
  }
}

fn failure_notice(message: &str) -> String {
  let cleaned = clean_message(message);
  if cleaned.is_empty() {
    String::from("Couldn't sign in. Please try again.")
  } else {
    format!("Couldn't sign in: {cleaned}")
  }
}

/// Paints the kernel virtual terminal the same Rosé Pine Moon base colour
/// as the final greeter frame and Hyprland's background, clears it and
/// hides its cursor. When the Wayland surfaces disappear and logind flips
/// the VT back to text mode, the user sees a calm solid colour instead of
/// a black TTY before Hyprland draws its first frame.
///
/// The kernel console palette is global across every virtual terminal, so
/// only entry 0 (the console background) is changed to the Warm Moon base
/// colour. Keeping the standard foreground/colour entries lets Ctrl+Alt+F2
/// through Ctrl+Alt+F6 show their getty prompts normally; making every entry
/// `#232136` left those terminals with invisible text on an invisible
/// background.
///
/// This only works from a process that still has the VT as its controlling
/// terminal (or with `CAP_SYS_TTY_CONFIG`). `sway`'s `exec` calls `setsid`,
/// so the greeter session wrapper runs `--prepare-console` before starting
/// sway; `main` also exposes this mode for that purpose.
fn prepare_console() -> bool {
  const PIO_CMAP: libc::c_ulong = 0x4B71;
  const CONSOLE_BASE: [u8; 3] = [0x23, 0x21, 0x36];
  // Standard Linux console palette entries 1-15.
  const DEFAULT_RED: [u8; 16] = [
    0x00, 0xaa, 0x00, 0xaa, 0x00, 0xaa, 0x00, 0xaa, 0x55, 0xff, 0x55, 0xff, 0x55, 0xff, 0x55, 0xff,
  ];
  const DEFAULT_GREEN: [u8; 16] = [
    0x00, 0x00, 0xaa, 0xaa, 0x00, 0x00, 0xaa, 0xaa, 0x55, 0x55, 0xff, 0xff, 0x55, 0x55, 0xff, 0xff,
  ];
  const DEFAULT_BLUE: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 0xaa, 0xaa, 0xaa, 0xaa, 0x55, 0x55, 0x55, 0x55, 0xff, 0xff, 0xff, 0xff,
  ];

  let mut palette = [0_u8; 48];
  for (index, entry) in palette.chunks_exact_mut(3).enumerate() {
    let rgb = if index == 0 {
      CONSOLE_BASE
    } else {
      [DEFAULT_RED[index], DEFAULT_GREEN[index], DEFAULT_BLUE[index]]
    };
    entry.copy_from_slice(&rgb);
  }

  let mut opened = None;
  let mut last_error = None;
  for path in ["/dev/tty", "/dev/tty1"] {
    match OpenOptions::new()
      .read(true)
      .write(true)
      .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK)
      .open(path)
    {
      Ok(tty) => {
        opened = Some((path, tty));
        break;
      }
      Err(error) => last_error = Some((path, error)),
    }
  }

  let Some((path, mut tty)) = opened else {
    if let Some((path, error)) = last_error {
      eprintln!("greeter: cannot open {path} to prepare the console: {error}");
    }
    return false;
  };

  // SAFETY: `tty` is an open terminal file descriptor and `palette` is the
  // 16-entry (48 byte) RGB colour map PIO_CMAP expects.
  let palette_result = unsafe { libc::ioctl(tty.as_raw_fd(), PIO_CMAP, palette.as_ptr()) };
  let palette_ok = palette_result == 0;
  if palette_ok {
    eprintln!("greeter: console palette set to #232136 on {path}");
  } else {
    eprintln!(
      "greeter: couldn't set the console palette on {path}: {}",
      std::io::Error::last_os_error()
    );
  }

  // Reset attributes, clear the screen to the (now base-coloured) default
  // cell, home the cursor and hide it.
  let _ = tty.write_all(b"\x1b[0m\x1b[2J\x1b[H\x1b[?25l");
  let _ = tty.flush();
  palette_ok
}

fn main() {
  if std::env::args_os().skip(1).any(|arg| arg == "--prepare-console") {
    std::process::exit(if prepare_console() { 0 } else { 1 });
  }
  crabshell::run(greeter);
}

pub fn greeter(cx: &Cx) {
  cx.add_font(FONT);
  cx.add_font(MONO);
  cx.set_icon_theme("Adwaita");

  let greetd = cx.greetd();
  let state = greetd.state();
  let users = Rc::new(system_users());
  let has_users = !users.is_empty();
  eprintln!(
    "greeter: detected {} account(s): {}",
    users.len(),
    users
      .iter()
      .map(|user| user.username.as_str())
      .collect::<Vec<_>>()
      .join(", ")
  );

  // Which detected account is selected. `None` is the fallback username
  // prompt, used only when no normal account could be detected.
  let selected = cx.signal(has_users.then_some(0_usize));
  let manual_user = cx.signal(String::new());
  let entry = cx.signal(String::new());
  let notice = cx.signal(String::new());
  let retry = cx.signal(false);
  // A password (or other answer) was actually sent to greetd and failed,
  // as opposed to create_session itself failing.
  let submitted = cx.signal(false);

  let success = cx.signal(false);
  let welcome_show = cx.signal(false);
  let welcome_hide = cx.signal(false);
  let visual_done = cx.signal(false);
  let started = cx.signal(false);
  let session_started = cx.signal(false);
  let success_gen = cx.signal(0_u64);
  let focus_pulse = cx.signal(0_u64);

  let shake = cx.animation_controller(SHAKE);
  let shake_value = shake.value();

  // Drive the greetd state machine centrally, once for the whole greeter.
  {
    let greetd = greetd.clone();
    let shell = cx.clone();
    let users = users.clone();
    let state = state;
    cx.effect(move || {
      let now = state.get();
      eprintln!("greetd: {now:?}");
      match now {
        GreetState::Asking { .. } => {
          retry.set(false);
          focus_pulse.update(|pulse| *pulse = pulse.wrapping_add(1));
        }
        GreetState::Authenticated => {
          if session_started.get_untracked() {
            return;
          }
          session_started.set(true);
          notice.set(String::new());
          retry.set(false);
          welcome_show.set(false);
          welcome_hide.set(false);
          visual_done.set(false);
          success_gen.update(|generation| *generation = generation.wrapping_add(1));
          let generation = success_gen.get_untracked();
          success.set(true);

          let command = SESSION.iter().map(|part| (*part).to_owned()).collect();
          greetd.start_session(command, Vec::new());

          let cx = shell.clone();
          cx.after(Duration::from_millis(150), move || {
            if success.get_untracked() && success_gen.get_untracked() == generation {
              welcome_show.set(true);
            }
          });
          let cx = shell.clone();
          cx.after(Duration::from_millis(1400), move || {
            if success.get_untracked() && success_gen.get_untracked() == generation {
              welcome_hide.set(true);
            }
          });
          let cx = shell.clone();
          cx.after(Duration::from_millis(1750), move || {
            if success.get_untracked() && success_gen.get_untracked() == generation {
              visual_done.set(true);
            }
          });
        }
        GreetState::Started => {
          started.set(true);
        }
        GreetState::Failed { message, auth } => {
          let was_submitted = submitted.get_untracked();
          submitted.set(false);

          // If starting the session itself failed after authentication,
          // leave the success animation and return to the sign-in card.
          if success.get_untracked() {
            success.set(false);
            welcome_show.set(false);
            welcome_hide.set(false);
            visual_done.set(false);
            started.set(false);
            session_started.set(false);
            success_gen.update(|generation| *generation = generation.wrapping_add(1));
            retry.set(true);
            notice.set(failure_notice(&message));
            entry.set(String::new());
            shake.stop();
            shake.play();
            focus_pulse.update(|pulse| *pulse = pulse.wrapping_add(1));
            return;
          }

          if auth && was_submitted {
            // A password attempt failed: show a friendly error, play the
            // shake, clear the field and arm the same account again. The
            // next prompt is then ready without any user-name step.
            retry.set(false);
            notice.set(
              if selected.get_untracked().is_some() {
                "Incorrect password. Please try again."
              } else {
                "Incorrect username or password. Please try again."
              }
              .to_owned(),
            );
            entry.set(String::new());
            shake.stop();
            shake.play();
            let user = match selected.get_untracked() {
              Some(index) => users
                .get(index)
                .map(|user| user.username.clone())
                .unwrap_or_default(),
              None => manual_user.get_untracked(),
            };
            if !user.is_empty() {
              greetd.create_session(&user);
            }
            focus_pulse.update(|pulse| *pulse = pulse.wrapping_add(1));
          } else {
            // A session setup failure (unknown user, greetd unreachable,
            // etc.) stops here in an explicit retry state. Never loop.
            retry.set(true);
            notice.set(failure_notice(&message));
            if selected.get_untracked().is_some() {
              entry.set(String::new());
            } else {
              entry.set(manual_user.get_untracked());
            }
            shake.stop();
            shake.play();
            focus_pulse.update(|pulse| *pulse = pulse.wrapping_add(1));
          }
        }
        GreetState::Busy | GreetState::Idle => {}
        _ => {}
      }
    });
  }

  // Leave only once greetd accepted the session start and the final solid
  // base frame has been shown. The session wrapper already prepared the
  // VT before sway started; if the greeter was launched another way, try
  // here too, then exit after a short paint margin.
  {
    let shell = cx.clone();
    let exit_scheduled = cx.signal(false);
    cx.effect(move || {
      if started.get() && visual_done.get() && !exit_scheduled.get_untracked() {
        exit_scheduled.set(true);
        eprintln!("greeter: session started; handing over");
        if std::env::var_os(CONSOLE_READY_ENV).is_none() {
          prepare_console();
        }
        let shell_for_exit = shell.clone();
        shell.after(Duration::from_millis(140), move || {
          eprintln!("greeter: leaving for Hyprland");
          shell_for_exit.exit(0);
        });
      }
    });
  }

  // Sending an answer or creating a session. `text` is what the field held
  // when Enter or the arrow button was used.
  let submit: Rc<dyn Fn(&str)> = Rc::new({
    let greetd = greetd.clone();
    let users = users.clone();
    move |text: &str| {
      match state.get_untracked() {
        GreetState::Asking { .. } => {
          notice.set(String::new());
          retry.set(false);
          submitted.set(true);
          greetd.respond(text);
          entry.set(String::new());
        }
        GreetState::Idle | GreetState::Failed { .. } => {
          let user = if let Some(index) = selected.get_untracked() {
            users
              .get(index)
              .map(|user| user.username.clone())
              .unwrap_or_default()
          } else {
            let typed = text.trim();
            if typed.is_empty() {
              return;
            }
            manual_user.set(typed.to_owned());
            typed.to_owned()
          };
          if user.is_empty() {
            return;
          }
          submitted.set(false);
          retry.set(false);
          notice.set(String::new());
          entry.set(String::new());
          focus_pulse.update(|pulse| *pulse = pulse.wrapping_add(1));
          greetd.create_session(&user);
        }
        _ => {}
      }
    }
  });

  // Choosing an account chip. Clicking the already selected account while
  // in the retry state tries again; otherwise it just refocuses the field.
  let switch_to: Rc<dyn Fn(usize)> = Rc::new({
    let greetd = greetd.clone();
    let users = users.clone();
    move |index| {
      if success.get_untracked() {
        return;
      }
      let Some(user) = users.get(index) else {
        return;
      };
      let same = selected.get_untracked() == Some(index);
      if same {
        if matches!(
          state.get_untracked(),
          GreetState::Failed { .. } | GreetState::Idle
        ) {
          notice.set(String::new());
          retry.set(false);
          submitted.set(false);
          entry.set(String::new());
          greetd.create_session(&user.username);
        }
        focus_pulse.update(|pulse| *pulse = pulse.wrapping_add(1));
        return;
      }

      selected.set(Some(index));
      notice.set(String::new());
      retry.set(false);
      submitted.set(false);
      entry.set(String::new());
      focus_pulse.update(|pulse| *pulse = pulse.wrapping_add(1));
      greetd.create_session(&user.username);
    }
  });

  // Fallback username mode only: return to the username prompt so a typo
  // (or an invalid account) is not a dead end.
  let change_user: Rc<dyn Fn()> = Rc::new({
    let greetd = greetd.clone();
    move || {
      if success.get_untracked() {
        return;
      }
      greetd.cancel();
      manual_user.set(String::new());
      entry.set(String::new());
      notice.set(String::new());
      retry.set(false);
      submitted.set(false);
      focus_pulse.update(|pulse| *pulse = pulse.wrapping_add(1));
    }
  });

  // With detected accounts, arm the first one immediately: the only thing
  // the user sees is the password prompt for their own account.
  if let Some(first) = users.first() {
    greetd.create_session(&first.username);
  }

  let wallpaper = cx.shared_wallpaper();
  let users_for_outputs = users.clone();
  let submit_for_outputs = submit.clone();
  let switch_for_outputs = switch_to.clone();
  let change_for_outputs = change_user.clone();

  cx.per_output(move |cx, output| {
    let users = users_for_outputs.clone();
    let submit = submit_for_outputs.clone();
    let switch_to = switch_for_outputs.clone();
    let change_user = change_for_outputs.clone();
    let clock = cx.clock(Precision::Minute);

    let screen_bg = cx.animate(
      move || if success.get() { BASE } else { VEIL },
      BG_FADE,
    );

    let intro = cx.animate_from(0.0_f32, || 1.0, ENTER);
    let ui_out = cx.animate(
      move || if success.get() { 0.0 } else { 1.0 },
      UI_OUT,
    );
    let ui_shift = cx.animate(
      move || if success.get() { -18.0 } else { 0.0 },
      UI_OUT,
    );
    let ui_scale = cx.animate(
      move || if success.get() { 0.975 } else { 1.0 },
      UI_OUT,
    );

    let welcome_in = cx.animate(
      move || if success.get() && welcome_show.get() {
        1.0
      } else {
        0.0
      },
      WELCOME_IN,
    );
    let welcome_out = cx.animate(
      move || if welcome_hide.get() { 1.0 } else { 0.0 },
      WELCOME_OUT,
    );

    let shake_x = move || {
      let t = shake_value.get();
      (t * std::f32::consts::PI * 4.0).sin() * (1.0 - t) * 10.0
    };

    let password_mode = move || {
      selected.get().is_some() || matches!(state.get(), GreetState::Asking { .. })
    };
    let read_only = move || {
      let now = state.get();
      if success.get() {
        return true;
      }
      match now {
        GreetState::Asking { .. } => false,
        GreetState::Idle | GreetState::Failed { .. } => selected.get().is_some(),
        _ => true,
      }
    };

    let name_of: Rc<dyn Fn() -> String> = Rc::new({
      let users = users.clone();
      move || match selected.get() {
        Some(index) => users
          .get(index)
          .map(|user| user.display_name.clone())
          .unwrap_or_else(|| String::from("Welcome")),
        None => {
          let manual = manual_user.get();
          if manual.is_empty() {
            String::from("Welcome")
          } else {
            manual
          }
        }
      }
    });
    let handle_of: Rc<dyn Fn() -> String> = Rc::new({
      let users = users.clone();
      move || match selected.get() {
        Some(index) => users
          .get(index)
          .map(|user| format!("@{}", user.username))
          .unwrap_or_default(),
        None => {
          let manual = manual_user.get();
          if manual.is_empty() {
            String::new()
          } else {
            format!("@{manual}")
          }
        }
      }
    });
    let avatar_of: Rc<dyn Fn() -> Option<IconSource>> = Rc::new({
      let users = users.clone();
      move || {
        selected
          .get()
          .and_then(|index| users.get(index))
          .and_then(|user| user.avatar.as_ref())
          .map(|path| IconSource::File(path.clone()))
      }
    });
    let has_handle = {
      let handle_of = handle_of.clone();
      move || !handle_of().is_empty()
    };
    let has_avatar = {
      let avatar_of = avatar_of.clone();
      move || avatar_of().is_some()
    };

    let avatar = Stack::new()
      .style(
        Style::new()
          .width(78.0)
          .height(78.0)
          .radius(39.0)
          .background(Color::rgba(0x39, 0x35, 0x52, 0xff))
          .gradient(Gradient::linear(
            145.0,
            Color::rgba(0x45, 0x40, 0x66, 0xff),
            Color::rgba(0x2d, 0x29, 0x46, 0xff),
          ))
          .border(1.0, ACCENT.with_alpha(0.45))
          .shadow(Shadow::new(0.0, 6.0, 18.0, Color::rgba(0, 0, 0, 0x40)))
          .clip(true)
          .align_self(Align::Center)
          .justify_self(Align::Center),
      )
      .child(
        Icon::new("avatar-default-symbolic")
          .size(34)
          .tint(ACCENT)
          .style(
            Style::new()
              .align_self(Align::Center)
              .justify_self(Align::Center),
          ),
      )
      .child(
        Image::from_source({
          let avatar_of = avatar_of.clone();
          move || avatar_of()
        })
        .width(78)
        .height(78)
        .fit(Fit::Cover)
        .style(
          Style::new()
            .align_self(Align::Center)
            .justify_self(Align::Center),
        )
        .visible(has_avatar),
      );

    let click_submit: Rc<dyn Fn()> = Rc::new({
      let submit = submit.clone();
      move || {
        let text = entry.get_untracked();
        submit(&text);
      }
    });

    let arrow = Button::new(
      Icon::new("go-next-symbolic")
        .size(16)
        .tint(DARK),
    )
    .accessible_name("Sign in")
    .style(
      Style::new()
        .width(34.0)
        .height(34.0)
        .radius(17.0)
        .background(ACCENT),
    )
    .hover_style(Style::new().background(ACCENT_HOVER))
    .pressed_style(Style::new().scale(0.94))
    .focus_style(Style::new().background(ACCENT_HOVER))
    .visible(move || !retry.get() && !success.get())
    .on_click({
      let click = click_submit.clone();
      move |_| click()
    });

    let input = TextInput::new(entry)
      .password(password_mode)
      .placeholder(move || {
        String::from(if password_mode() {
          "Password"
        } else {
          "Username"
        })
      })
      .read_only(read_only)
      .focus(move || {
        focus_pulse.get();
        !success.get_untracked()
      })
      .selection_color(ACCENT.with_alpha(0.4))
      .on_accept({
        let submit = submit.clone();
        move |_cx, text| submit(text)
      })
      .style(
        Style::new()
          .grow(1.0)
          .font(Font::new("Rubik", 14.5))
          .color(TEXT),
      );

    let pill = Row::new()
      .align(Align::Center)
      .gap(10)
      .padding(0, 10)
      .style(
        Style::new()
          .width(352.0)
          .height(46.0)
          .radius(23.0)
          .background(FIELD)
          .border(1.0, BORDER),
      )
      .child(
        Icon::new(move || {
          IconSource::Name(
            if password_mode() {
              "dialog-password-symbolic"
            } else {
              "system-users-symbolic"
            }
            .into(),
          )
        })
        .size(16)
        .tint(MUTED),
      )
      .child(input)
      .child(arrow);

    let retry_button = Button::new(
      Row::new()
        .align(Align::Center)
        .justify(Justify::Center)
        .gap(6)
        .child(
          Icon::new("view-refresh-symbolic")
            .size(14)
            .tint(DARK),
        )
        .child(
          Text::new("Try again").style(
            Style::new()
              .font(Font::new("Rubik", 13.0).weight(500))
              .color(DARK),
          ),
        ),
    )
    .accessible_name("Try again")
    .style(
      Style::new()
        .padding(8, 18)
        .radius(18.0)
        .background(ACCENT),
    )
    .hover_style(Style::new().background(ACCENT_HOVER))
    .pressed_style(Style::new().scale(0.97))
    .focus_style(Style::new().background(ACCENT_HOVER))
    .visible(move || retry.get() && !success.get())
    .on_click({
      let click = click_submit.clone();
      move |_| click()
    });

    let error_text = Text::new(move || notice.get()).style(move || {
      Style::new()
        .font(Font::new("Rubik", 12.5).weight(500))
        .color(if notice.get().is_empty() {
          Color::rgba(0, 0, 0, 0)
        } else {
          LOVE
        })
        .text_align(TextAlign::Center)
        .width(352.0)
        .height(34.0)
        .line_height(1.25)
    });

    let mut chips = Row::new()
      .wrap(true)
      .justify(Justify::Center)
      .gap(6)
      .style(Style::new().max_width(352.0));
    for (index, user) in users.iter().enumerate() {
      let display = user.display_name.clone();
      let username = user.username.clone();
      let switch = switch_to.clone();
      let is_selected = move || selected.get() == Some(index);
      chips = chips.child(
        Button::new(
          Row::new()
            .align(Align::Center)
            .gap(6)
            .child(
              Icon::new("avatar-default-symbolic")
                .size(13)
                .tint(move || {
                  Some(if is_selected() { ACCENT } else { MUTED })
                }),
            )
            .child(Text::new(display).style(move || {
              Style::new()
                .font(Font::new("Rubik", 12.5).weight(if is_selected() {
                  500
                } else {
                  400
                }))
                .color(if is_selected() { TEXT } else { MUTED })
            })),
        )
        .accessible_name(format!("Sign in as {username}"))
        .style(move || {
          Style::new()
            .padding(6, 11)
            .radius(15.0)
            .background(if is_selected() {
              ACCENT.with_alpha(0.16)
            } else {
              CHIP
            })
            .border(
              1.0,
              if is_selected() {
                ACCENT.with_alpha(0.55)
              } else {
                BORDER
              },
            )
        })
        .hover_style(move || {
          Style::new().background(if is_selected() {
            ACCENT.with_alpha(0.22)
          } else {
            Color::rgba(0x45, 0x40, 0x66, 0xcc)
          })
        })
        .pressed_style(Style::new().scale(0.97))
        .focus_style(Style::new().border(1.0, ACCENT))
        .on_click(move |_| switch(index)),
      );
    }

    let account_count = users.len();
    let change_user_button = Button::new(
      Row::new()
        .align(Align::Center)
        .gap(5)
        .child(
          Icon::new("system-users-symbolic")
            .size(12)
            .tint(MUTED),
        )
        .child(
          Text::new("Use a different username").style(
            Style::new()
              .font(Font::new("Rubik", 11.5))
              .color(MUTED),
          ),
        ),
    )
    .accessible_name("Use a different username")
    .style(
      Style::new()
        .padding(5, 12)
        .radius(14.0)
        .background(Color::rgba(0, 0, 0, 0)),
    )
    .hover_style(Style::new().background(CHIP))
    .pressed_style(Style::new().scale(0.97))
    .focus_style(Style::new().border(1.0, ACCENT.with_alpha(0.5)))
    .visible(move || {
      account_count == 0
        && !success.get()
        && !manual_user.get().is_empty()
        && matches!(
          state.get(),
          GreetState::Asking { .. } | GreetState::Failed { .. }
        )
    })
    .on_click(move |_| change_user());

    let selector = Column::new()
      .align(Align::Center)
      .gap(6)
      .visible(move || account_count > 1)
      .child(
        Text::new("Accounts").style(
          Style::new()
            .font(Font::new("Rubik", 11.0).weight(500))
            .color(MUTED),
        ),
      )
      .child(chips);

    let hint = Text::new(move || {
      if retry.get() {
        String::from("Press Enter or choose Try again")
      } else if password_mode() {
        String::from("Press Enter to sign in")
      } else {
        String::from("Press Enter to continue")
      }
    })
    .style(
      Style::new()
        .font(Font::new("Rubik", 11.5))
        .color(MUTED),
    );

    let card = Column::new()
      .align(Align::Center)
      .gap(8)
      .style(move || {
        Style::new()
          .width(404.0)
          .padding(24, 26)
          .radius(26.0)
          .background(CARD)
          .border(1.0, BORDER)
          .shadow(Shadow::new(
            0.0,
            12.0,
            34.0,
            Color::rgba(0, 0, 0, 0x59),
          ))
          .translate(shake_x(), 0.0)
      })
      .child(avatar)
      .child(
        Column::new()
          .align(Align::Center)
          .gap(2)
          .child(
            Text::new({
              let name_of = name_of.clone();
              move || name_of()
            })
            .style(
              Style::new()
                .font(Font::new("Rubik", 21.0).weight(500))
                .color(TEXT)
                .text_align(TextAlign::Center)
                .width(352.0),
            ),
          )
          .child(
            Text::new({
              let handle_of = handle_of.clone();
              move || handle_of()
            })
            .visible(has_handle)
            .style(
              Style::new()
                .font(Font::new("Rubik", 13.0))
                .color(MUTED)
                .text_align(TextAlign::Center)
                .width(352.0),
            ),
          ),
      )
      .child(Row::new().style(Style::new().height(6.0)))
      .child(pill)
      .child(error_text)
      .child(retry_button)
      .child(change_user_button)
      .child(selector)
      .child(hint);

    let main_content = Column::new()
      .align(Align::Center)
      .justify(Justify::Center)
      .style(move || {
        let enter = intro.get();
        Style::new()
          .opacity(enter * ui_out.get())
          .translate(0.0, (1.0 - enter) * 18.0 + ui_shift.get())
          .scale((0.98 + 0.02 * enter) * ui_scale.get())
      })
      .child(
        Text::new(move || clock.get().strftime("%H:%M").to_string()).style(
          Style::new()
            .font(Font::new("Rubik", 92.0).weight(500))
            .color(TEXT)
            .shadow(
              Shadow::new(0.0, 2.0, 12.0, Color::rgba(0, 0, 0, 0x55))
                .follow_content(),
            ),
        ),
      )
      .child(Row::new().style(Style::new().height(4.0)))
      .child(
        Text::new(move || clock.get().strftime("%A, %d %B").to_string()).style(
          Style::new()
            .font(Font::new("Rubik", 19.0).weight(500))
            .color(ACCENT)
            .text_align(TextAlign::Center),
        ),
      )
      .child(Row::new().style(Style::new().height(22.0)))
      .child(card);

    let welcome = Column::new()
      .align(Align::Center)
      .justify(Justify::Center)
      .gap(12)
      .style(move || {
        Style::new()
          .opacity(welcome_in.get() * (1.0 - welcome_out.get()))
          .translate(0.0, (1.0 - welcome_in.get()) * 16.0)
      })
      .child(
        Stack::new()
          .style(
            Style::new()
              .width(92.0)
              .height(92.0)
              .radius(46.0)
              .background(Color::rgba(0x39, 0x35, 0x52, 0xe6))
              .gradient(Gradient::linear(
                145.0,
                Color::rgba(0x45, 0x40, 0x66, 0xff),
                Color::rgba(0x2a, 0x27, 0x3f, 0xff),
              ))
              .border(1.0, ACCENT.with_alpha(0.55))
              .shadow(Shadow::new(
                0.0,
                10.0,
                28.0,
                Color::rgba(0, 0, 0, 0x59),
              ))
              .align_self(Align::Center)
              .justify_self(Align::Center),
          )
          .child(
            Icon::new("object-select-symbolic")
              .size(40)
              .tint(ACCENT)
              .style(
                Style::new()
                  .align_self(Align::Center)
                  .justify_self(Align::Center),
              ),
          ),
      )
      .child(
        Text::new({
          let name_of = name_of.clone();
          move || {
            let name = name_of();
            if name == "Welcome" {
              String::from("Welcome")
            } else {
              format!("Welcome, {name}")
            }
          }
        })
        .style(
          Style::new()
            .font(Font::new("Rubik", 26.0).weight(500))
            .color(TEXT)
            .text_align(TextAlign::Center),
        ),
      )
      .child(
        Text::new("Signing you in…").style(
          Style::new()
            .font(Font::new("Rubik", 14.5))
            .color(MUTED)
            .text_align(TextAlign::Center),
        ),
      );

    let screen = Stack::new()
      .child(main_content)
      .child(welcome.visible(move || success.get()));

    let greeter_window = PanelWindow::new(output)
      .anchors(Edge::Top | Edge::Bottom | Edge::Left | Edge::Right)
      .layer(Layer::Overlay)
      .keyboard_focus(KeyboardFocus::Exclusive)
      .exclusive_zone(-1)
      .namespace("warm-moon-greeter")
      .style(move || {
        Style::new()
          .background(screen_bg.get())
          .color(TEXT)
          .font(Font::new("Rubik", 14.0))
      })
      .child(screen);

    let mut windows: Vec<PanelWindow> = Vec::new();
    match wallpaper.clone() {
      Some(path) => windows.push(Wallpaper::new(path).window(cx, output)),
      None => windows.push(
        Wallpaper::from_source(move || Some(IconSource::Bytes(FALLBACK)))
          .window(cx, output),
      ),
    }
    windows.push(greeter_window);
    windows
  });
}
