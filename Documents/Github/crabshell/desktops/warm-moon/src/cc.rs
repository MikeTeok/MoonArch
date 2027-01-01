//! Warm Moon style control center: quick tiles for Wi-Fi, Sound and
//! Bluetooth, three section tabs, and Network / Sound / Bluetooth pages.
//! Uses Crabshell's native Network, Bluetooth and Audio services.

use crate::calendar;
use crate::config;
use crate::panels;
use crate::state::{self, ControlTab as Tab, Panel};
use crate::theme::*;
use crabshell::prelude::*;
use std::collections::HashSet;

pub const BODY: f32 = 384.0;
const PAD: u32 = 12;
const INNER: f32 = BODY - 2.0 * PAD as f32;
const PAGE_H: f32 = 264.0;
const ROW_H: f32 = 40.0;

/// Embedded single-bar drawer dimensions: inner column + 12 px bottom inset.
pub const CONTENT_W: f64 = 360.0;
const CONTENT_H: f64 = 404.0;
const PAD_X: f64 = PAD as f64;

const DRAWER_OPEN: Transition = Transition::new(420).easing(Easing::Bezier(0.05, 0.7, 0.1, 1.0));
const DRAWER_CLOSE: Transition = Transition::new(240).easing(Easing::Bezier(0.3, 0.0, 0.8, 0.15));
fn tile_bg() -> Color {
  overlay().with_alpha(0.60)
}
fn tile_on() -> Color {
  accent().with_alpha(0.15)
}
fn row_selected() -> Color {
  accent().with_alpha(0.13)
}

/// Builds the embedded single-bar Control Center drawer state.
pub fn controller(
  cx: &Cx,
  open: Signal<bool>,
  monitor: String,
  anchor_rect: Signal<Rect>,
  single_rect: Signal<Rect>,
) -> Memo<calendar::DrawerFrame> {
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
      b, out_w, anchor_rect.get(), single_rect.get(), CONTENT_W, CONTENT_H, PAD_X, p,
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

/// Single-bar embedded Control Center content, positioned inside the bar's
/// shared drawer canvas.
pub fn content(cx: &Cx, frame: Memo<calendar::DrawerFrame>) -> Stack {
  let body = content_column(cx, move || frame.get().content_alpha as f32);
  calendar::drawer_content(frame, CONTENT_W, || CONTENT_H, body)
}

fn content_column(cx: &Cx, alpha: impl Fn() -> f32 + Copy + 'static) -> Column {
  // Shared with the bar glyphs so clicking Wi-Fi, Volume or Bluetooth opens
  // the Control Center directly on that page.
  let tab = state::shell(cx).control_tab;
  let from = cx.signal(tab.get_untracked());
  // The tab index eased from the old page to the new one; the indicator
  // slides on it and each page fades/slides in proportion to its distance.
  let slide = cx.animate(move || tab.get().index(), OPEN);
  Column::new()
    .gap(8)
    .style(move || Style::new().width(INNER).opacity(alpha()))
    .child(header(cx))
    .child(quick_tiles(cx))
    .child(tabs(cx, tab, from))
    .child(
      Stack::new()
        .style(move || Style::new().width(INNER).height(PAGE_H))
        .child(page_slot(0.0, slide, tab, from, wifi_page(cx)))
        .child(page_slot(1.0, slide, tab, from, sound_page(cx)))
        .child(page_slot(2.0, slide, tab, from, bt_page(cx))),
    )
}

pub fn panel(cx: &Cx, output: &Output, open: Signal<bool>) -> Vec<PanelWindow> {
  let rect = cx.signal(Rect::default());
  // Fade the content in late, once the card has almost landed, and out
  // early while it starts lifting away, like the calendar drawer.
  let shown = panels::reveal_shown(cx, open, rect, panels::CONTROL);
  let content_alpha = cx.memo(move || {
    let p = shown.get().clamp(0.0, 1.0);
    let a = ((p - 0.84) / 0.14).clamp(0.0, 1.0);
    a * a * (3.0 - 2.0 * a)
  });

  let card = Column::new()
    .geometry(rect)
    .style(move || panel_style().shadow(SHADOW).width(BODY).padding(PAD, PAD))
    .child(content_column(cx, move || content_alpha.get()));

  // Warm Moon's bar stays live while the Control Center is open, so clicking
  // another status glyph can switch sections directly. Do not grab the
  // pointer, and use a click catcher that leaves the bar strip free to the
  // bar while dismissing the panel on clicks anywhere below it.
  let no_grab = cx.signal(false);
  let main = panels::top_right_blur(cx, open, output, card, rect, 18.0, panels::CONTROL)
    .focus_grab(no_grab);
  let info = cx.output_info(output.name());
  let catcher_mask = move || {
    let top_strip = panels::top().max(0) as u32;
    let (w, h) = info.with(|i| {
      i.as_ref()
        .map_or((1920, 1080), |i| (i.width, i.height))
    });
    Some(Region::rect(
      0,
      top_strip as i32,
      w,
      h.saturating_sub(top_strip).max(1),
    ))
  };
  let catcher = PanelWindow::new(output)
    .anchors(Edge::Top | Edge::Bottom | Edge::Left | Edge::Right)
    .exclusive_zone(-1)
    .layer(Layer::Top)
    .namespace("warm-moon-control-catcher")
    .keyboard_focus(KeyboardFocus::None)
    .focus_grab(no_grab)
    .mask(catcher_mask)
    .child(
      Button::new(Stack::new())
        .style(Style::new().left(0.0).right(0.0).top(0.0).bottom(0.0))
        .cursor(CursorShape::Default)
        .accessible_name("Close Control Center")
        .on_any_press(move |_, _| open.set(false)),
    );
  vec![catcher, main]
}

/// One page of the tab stack: stays mounted while it is either the
/// destination or the page being left, fading and sliding across as the
/// eased tab index passes it.
fn page_slot(
  slot: f32,
  slide: ReadSignal<f32>,
  tab: Signal<Tab>,
  from: Signal<Tab>,
  page: impl Widget + 'static,
) -> Stack {
  let dist = move || slide.get() - slot;
  Stack::new()
    .style(move || {
      let d = dist();
      Style::new()
        .width(INNER)
        .height(PAGE_H)
        .opacity((1.0 - d.abs()).clamp(0.0, 1.0))
        .translate(d * 28.0, 0.0)
        .transition_for(Property::Transform, Transition::new(0))
    })
    .visible(move || {
      (tab.get().index() == slot || from.get().index() == slot) && dist().abs() < 0.999
    })
    .child(page)
}

fn header(_cx: &Cx) -> Row {
  Row::new()
    .align(Align::Center)
    .gap(6)
    .style(move || Style::new().width(INNER).height(30.0))
    .child(
      Column::new()
        .gap(0)
        .style(move || Style::new().grow(1.0).basis(0.0))
        .child(Text::new("Control Center").style(move || Style::new().font(medium(16.0)).color(text())))
        .child(
          Text::new("Network, sound and devices")
            .style(move || Style::new().font(sans(10.5)).color(muted())),
        ),
    )
    .child(
      Button::new(icon("window-close-symbolic", 15, move || Some(text())))
        .accessible_name("Close")
        .style(move || Style::new().padding(6, 6).radius(14.0).transition(FADE))
        .hover_style(move || Style::new().background(hover()))
        .on_click(|cx| state::shell(cx).only(Panel::Control, false)),
    )
}

// ------------------------------------------------------------------ quick tiles

fn quick_tiles(cx: &Cx) -> Row {
  let net = cx.network();
  let wifi_enabled = net.wifi_enabled();
  let wifi_nets = net.wifi_networks();
  let net_devs = net.devices();
  let wifi_state = cx.memo(move || {
    if !wifi_enabled.get() {
      return String::from("Off");
    }
    let ssid = wifi_nets.with(|all| all.iter().find(|w| w.connected).map(|w| w.ssid.clone()));
    if let Some(ssid) = ssid {
      return ssid;
    }
    let wired = net_devs.with(|all| {
      all.iter().any(|d| {
        d.kind == NetworkKind::Ethernet && d.state == NetworkState::Connected
      })
    });
    if wired { String::from("Connected") } else { String::from("Not connected") }
  });

  let sink = cx.audio().default_sink();
  let sound_on = move || sink.with(|s| s.as_ref().is_some_and(|s| !s.muted));
  let sound_state = move || if sound_on() { "On".to_owned() } else { "Muted".to_owned() };

  let adapters = cx.bluetooth().adapters();
  let bt_on = move || adapters.with(|a| a.iter().any(|a| a.powered));
  let bt_state = move || if bt_on() { "On".to_owned() } else { "Off".to_owned() };

  Row::new()
    .gap(6)
    .style(move || Style::new().width(INNER))
    .child(tile(
      "network-wireless-symbolic",
      "Wi-Fi",
      move || wifi_enabled.get(),
      move || wifi_state.get(),
      move |cx| {
        let next = !wifi_enabled.get_untracked();
        cx.network().set_wifi_enabled(next);
      },
    ))
    .child(tile(
      "audio-volume-high-symbolic",
      "Sound",
      sound_on,
      sound_state,
      move |cx| cx.audio().toggle_mute(),
    ))
    .child(tile(
      "bluetooth-symbolic",
      "Bluetooth",
      bt_on,
      bt_state,
      move |cx| {
        let first = cx
          .bluetooth()
          .adapters()
          .with_untracked(|a| a.first().map(|a| (a.path.clone(), a.powered)));
        if let Some((path, powered)) = first {
          cx.bluetooth().set_powered(&path, !powered);
        }
      },
    ))
}

fn tile(
  glyph: &'static str,
  title: &'static str,
  on: impl Fn() -> bool + Copy + 'static,
  state_text: impl Fn() -> String + 'static,
  click: impl Fn(&Cx) + 'static,
) -> Button {
  Button::new(
    Row::new()
      .align(Align::Center)
      .gap(6)
      .child(
        Icon::new(glyph)
          .size(18)
          .tint(move || Some(if on() { accent() } else { muted() })),
      )
      .child(
        Column::new()
          .gap(0)
          .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
          .child(Text::new(title).style(move || Style::new().font(medium(12.5)).color(text())))
          .child(
            Text::new(state_text)
              .elide(Elide::End)
              .style(move || Style::new().font(sans(10.5)).color(muted()).max_width(70.0)),
          ),
      ),
  )
  .accessible_name(title)
  .style(move || {
    Style::new()
      .grow(1.0)
      .basis(0.0)
      .height(44.0)
      .padding(7, 8)
      .radius(10.0)
      .background(if on() { tile_on() } else { tile_bg() })
      .border(1.0, if on() { accent() } else { bar_border() })
      .transition(FADE)
  })
  .hover_style(move || Style::new().background(hover()))
  .pressed_style(move || Style::new().scale(0.98))
  .on_click(click)
}

fn tabs(cx: &Cx, tab: Signal<Tab>, from: Signal<Tab>) -> Stack {
  let defs: [(Tab, &'static str, &'static str); 3] = [
    (Tab::Wifi, "network-wireless-symbolic", "Wi-Fi"),
    (Tab::Sound, "audio-volume-high-symbolic", "Sound"),
    (Tab::Bluetooth, "bluetooth-symbolic", "Bluetooth"),
  ];
  let tab_w = (INNER - 8.0) / 3.0;
  let index = cx.animate(move || tab.get().index(), OPEN);
  let mut row = Row::new()
    .style(move || Style::new().width(INNER).height(30.0).padding(2, 2))
    .gap(2);
  for (which, glyph, label) in defs {
    let active = move || tab.get() == which;
    let here = which.index();
    let near = move || (1.0 - (index.get() - here).abs()).clamp(0.0, 1.0);
    row = row.child(
      Button::new(
        Row::new()
          .align(Align::Center)
          .justify(Justify::Center)
          .gap(5)
          .child(
            Icon::new(glyph)
              .size(14)
              .tint(move || Some(muted().lerp(&on_accent(), near()))),
          )
          .child(
            Text::new(label).style(move || {
              Style::new()
                .font(if active() { medium(12.0) } else { sans(12.0) })
                .color(muted().lerp(&on_accent(), near()))
                .transition(FADE)
            }),
          ),
      )
      .style(move || Style::new().grow(1.0).basis(0.0).height(26.0).radius(7.0).background(CLEAR).transition(FADE))
      .hover_style(move || Style::new().background(border().with_alpha(0x44 as f32 / 255.0)))
      .on_click(move |_| {
        if tab.get() != which {
          from.set(tab.get());
          tab.set(which);
        }
      }),
    );
  }
  Stack::new()
    .style(move || Style::new().width(INNER).height(30.0).radius(9.0).background(tile_bg()))
    .child(
      Stack::new().style(move || {
        Style::new()
          .left(2.0)
          .top(2.0)
          .width(tab_w)
          .height(26.0)
          .radius(7.0)
          .background(accent())
          .translate(index.get() * (tab_w + 2.0), 0.0)
          .transition_for(Property::Transform, Transition::new(0))
      }),
    )
    .child(row)
}

// ---------------------------------------------------------------- page helpers

fn heading(title: &'static str, extra: impl Widget + 'static) -> Row {
  Row::new()
    .align(Align::Center)
    .style(move || Style::new().width(INNER - 16.0).height(22.0))
    .child(
      Text::new(title).style(
        move || Style::new()
          .font(medium(10.5))
          .color(muted())
          .grow(1.0)
          .basis(0.0),
      ),
    )
    .child(extra)
}

fn scan_pill(enabled: impl Fn() -> bool + Copy + 'static, click: impl Fn(&Cx) + 'static) -> Button {
  Button::new(
    Row::new()
      .align(Align::Center)
      .gap(4)
      .child(
        Icon::new("view-refresh-symbolic")
          .size(13)
          .tint(move || Some(if enabled() { text() } else { faint() })),
      )
      .child(
        Text::new("Scan").style(move || {
          Style::new()
            .font(medium(11.0))
            .color(if enabled() { text() } else { faint() })
        }),
      ),
  )
  .accessible_name("Scan")
  .style(move || Style::new().padding(4, 8).radius(12.0).background(tile_bg()).border(1.0, bar_border()).transition(FADE))
  .hover_style(move || Style::new().background(hover()).border(1.0, accent()))
  .enabled(enabled)
  .on_click(click)
}

fn empty_label(text: impl IntoProp<String>) -> Text {
  Text::new(text)
    .max_lines(3)
    .style(move || Style::new().font(sans(10.5)).color(muted()).width(INNER - 16.0))
}

fn scroll(content: impl Widget + 'static) -> ScrollView {
  ScrollView::new(content).style(move || Style::new().width(INNER).height(PAGE_H))
}

fn page_column(gap: u32) -> Column {
  Column::new()
    .gap(gap)
    .padding(0, 8)
    .style(move || Style::new().width(INNER))
}

fn action_button(
  label: impl Fn() -> String + 'static,
  is_danger: impl Fn() -> bool + Copy + 'static,
  click: impl Fn(&Cx) + 'static,
) -> Button {
  Button::new(
    Text::new(label).style(move || {
      Style::new()
        .font(medium(11.5))
        .color(if is_danger() { danger() } else { accent() })
    }),
  )
  .style(move || Style::new().height(26.0).padding(0, 8).radius(7.0).transition(FADE))
  .hover_style(move || Style::new().background(hover()))
  .pressed_style(move || Style::new().scale(0.96))
  .on_click(click)
}

// ------------------------------------------------------------------- Wi-Fi page

fn wifi_icon(strength: u8) -> &'static str {
  match strength {
    75.. => "network-wireless-signal-excellent-symbolic",
    50.. => "network-wireless-signal-good-symbolic",
    25.. => "network-wireless-signal-ok-symbolic",
    1.. => "network-wireless-signal-weak-symbolic",
    _ => "network-wireless-signal-none-symbolic",
  }
}

fn security_label(sec: WifiSecurity) -> &'static str {
  match sec {
    WifiSecurity::Open => "Open",
    WifiSecurity::Wep => "WEP",
    WifiSecurity::WpaPsk => "WPA",
    WifiSecurity::WpaEap => "WPA Enterprise",
    WifiSecurity::Wpa2Psk => "WPA2",
    WifiSecurity::Wpa2Eap => "WPA2 Enterprise",
    WifiSecurity::Sae => "WPA3",
    WifiSecurity::Owe => "OWE",
    WifiSecurity::Wpa3SuiteB192 => "WPA3 Enterprise",
    _ => "Secured",
  }
}

fn fail_text(reason: ConnectionFailReason) -> &'static str {
  match reason {
    ConnectionFailReason::NoSecrets => "Needs a password",
    ConnectionFailReason::WifiAuthTimeout => "Wrong password?",
    ConnectionFailReason::WifiNetworkLost => "Out of range",
    ConnectionFailReason::WifiClientDisconnected => "Dropped while joining",
    _ => "Couldn't connect",
  }
}

fn wifi_activate(
  cx: &Cx,
  w: &WifiNetwork,
  asking: Signal<Option<String>>,
  tried: Signal<Option<String>>,
  password: Signal<String>,
  pw: Option<&str>,
  main_click: bool,
) {
  let net = cx.network();
  if w.connected {
    if !main_click {
      net.disconnect(&w.device);
    }
    return;
  }
  if let Some(pw) = pw {
    tried.set(Some(w.ssid.clone()));
    asking.set(None);
    password.set(String::new());
    net.connect(w, Some(pw));
    return;
  }
  let saved = net
    .saved_connections()
    .with_untracked(|s| s.iter().any(|c| c.ssid.as_deref() == Some(w.ssid.as_str())));
  if saved {
    tried.set(Some(w.ssid.clone()));
    asking.set(None);
    net.connect(w, None);
  } else if w.secured {
    let already = asking.get_untracked().as_deref() == Some(w.ssid.as_str());
    asking.set((!already).then(|| w.ssid.clone()));
  } else {
    tried.set(Some(w.ssid.clone()));
    asking.set(None);
    net.connect(w, None);
  }
}

fn wifi_page(cx: &Cx) -> ScrollView {
  let net = cx.network();
  // Periodic scanning while the page is open, like the original.
  net.scanner();
  let devices = net.devices();
  let wifi = net.wifi_networks();
  let enabled = net.wifi_enabled();
  let wifi_dev = cx.memo(move || {
    devices.with(|d| d.iter().find(|d| d.kind == NetworkKind::Wifi).map(|d| d.path.clone()))
  });
  let wired = cx.memo(move || {
    devices.with(|d| {
      d.iter()
        .filter(|d| d.kind == NetworkKind::Ethernet)
        .cloned()
        .collect::<Vec<_>>()
    })
  });
  let nearby = cx.memo(move || {
    if !enabled.get() {
      return vec![];
    }
    let mut seen = HashSet::new();
    let mut all: Vec<WifiNetwork> = wifi.with(|w| {
      w.iter()
        .filter(|n| !n.ssid.is_empty() && seen.insert(n.ssid.clone()))
        .cloned()
        .collect()
    });
    all.sort_by_key(|n| !n.connected);
    all
  });
  let saved = net.saved_connections();
  let asking = cx.signal(None::<String>);
  let tried = cx.signal(None::<String>);
  let failure = move |w: &WifiNetwork| {
    if w.connected || tried.with(|t| t.as_deref() != Some(w.ssid.as_str())) {
      return None;
    }
    devices.with(|d| {
      d.iter()
        .find(|d| d.path == w.device)
        .and_then(|d| d.fail_reason)
    })
  };

  let scan = scan_pill(
    move || wifi_dev.with(Option::is_some),
    move |cx| {
      if let Some(path) = wifi_dev.with_untracked(|p| p.clone()) {
        cx.network().scan(&path);
      }
    },
  );

  let content = page_column(5)
    .child(heading("NETWORKS", scan))
    .child(
      empty_label("Wi-Fi is off. Turn it on to see nearby networks.")
        .visible(move || !enabled.get()),
    )
    .child(
      empty_label("No Wi-Fi networks found. Try Scan.")
        .visible(move || enabled.get() && nearby.with(Vec::is_empty)),
    )
    .children_keyed(
      move || wired.get(),
      |d: &NetworkDevice| d.path.clone(),
      move |_cx, dev| {
        let on = move || dev.with(|d| d.state == NetworkState::Connected);
        let detail = move || {
          dev.with(|d| match d.state {
            NetworkState::Connected if d.link_speed > 0 => {
              format!("Connected · {} Mb/s", d.link_speed)
            }
            NetworkState::Connected => "Connected".to_owned(),
            NetworkState::Connecting => "Connecting…".to_owned(),
            NetworkState::Disconnecting => "Disconnecting…".to_owned(),
            _ if !d.has_link => "Cable unplugged".to_owned(),
            _ => "Disconnected".to_owned(),
          })
        };
        Row::new()
          .align(Align::Center)
          .gap(5)
          .style(move || {
            Style::new()
              .width(INNER - 16.0)
              .height(ROW_H)
              .padding(0, 5)
              .radius(9.0)
              .background(if on() { row_selected() } else { CLEAR })
              .border(1.0, if on() { accent() } else { CLEAR })
              .transition(FADE)
          })
          .child(
            Button::new(
              Row::new()
                .align(Align::Center)
                .gap(8)
                .style(move || Style::new().grow(1.0).basis(0.0).height(38.0).padding(0, 4))
                .child(icon("network-wired-symbolic", 18, move || Some(muted())))
                .child(
                  Column::new()
                    .gap(1)
                    .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
                    .child(
                      Text::new(move || dev.with(|d| format!("Ethernet · {}", d.interface)))
                        .elide(Elide::End)
                        .style(move || Style::new().font(medium(13.0)).color(text())),
                    )
                    .child(
                      Text::new(detail)
                        .elide(Elide::End)
                        .style(move || Style::new().font(sans(10.5)).color(muted())),
                    ),
                ),
            )
            .style(move || Style::new().grow(1.0).basis(0.0).height(38.0).radius(8.0))
            .hover_style(move || Style::new().background(border().with_alpha(0x55 as f32 / 255.0)))
            .on_click(move |cx| {
              let d = dev.get();
              if matches!(d.state, NetworkState::Connected | NetworkState::Connecting) {
                cx.network().disconnect(&d.path);
              } else {
                cx.network().connect_device(&d.path);
              }
            }),
          )
          .child(action_button(
            {
              let dev = dev;
              move || if dev.with(|d| d.state == NetworkState::Connected) { "Disconnect".into() } else { "Connect".into() }
            },
            move || on(),
            move |cx| {
              let d = dev.get();
              if matches!(d.state, NetworkState::Connected | NetworkState::Connecting) {
                cx.network().disconnect(&d.path);
              } else {
                cx.network().connect_device(&d.path);
              }
            },
          ))
      },
    )
    .children_keyed(
      move || nearby.get(),
      |w: &WifiNetwork| w.ssid.clone(),
      move |cx, netw| {
        let password = cx.signal(String::new());
        let open = move || netw.with(|w| asking.with(|a| a.as_deref() == Some(w.ssid.as_str())));
        let on = move || netw.with(|w| w.connected);
        let known = move |ssid: &str| {
          saved.with(|s| s.iter().any(|c| c.ssid.as_deref() == Some(ssid)))
        };
        let detail = move || {
          netw.with(|w| {
            let base = format!("{} · {}%", security_label(w.security), w.strength);
            if let Some(reason) = failure(w) {
              return fail_text(reason).to_owned();
            }
            if w.connected {
              format!("Connected · {base}")
            } else if known(&w.ssid) {
              format!("Saved · {base}")
            } else {
              base
            }
          })
        };
        let main = Button::new(
          Row::new()
            .align(Align::Center)
            .gap(8)
            .style(move || Style::new().grow(1.0).basis(0.0))
            .child(
              Icon::new(move || named(netw.with(|w| wifi_icon(w.strength))))
                .size(18)
                .tint(move || Some(if on() { accent() } else { muted() })),
            )
            .child(
              Column::new()
                .gap(1)
                .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
                .child(
                  Text::new(move || netw.with(|w| w.ssid.clone()))
                    .elide(Elide::End)
                    .style(move || Style::new().font(medium(13.0)).color(text())),
                )
                .child(
                  Text::new(detail)
                    .elide(Elide::End)
                    .style(move || Style::new().font(sans(10.5)).color(muted())),
                ),
            ),
        )
        .style(move || Style::new().grow(1.0).basis(0.0).height(38.0).padding(0, 4).radius(8.0))
        .hover_style(move || Style::new().background(border().with_alpha(0x55 as f32 / 255.0)))
        .on_click(move |cx| {
          let w = netw.get();
          wifi_activate(cx, &w, asking, tried, password, None, true);
        });

        let action = action_button(
          {
            let netw = netw;
            move || if netw.with(|w| w.connected) { "Disconnect".into() } else { "Connect".into() }
          },
          move || on(),
          move |cx| {
            let w = netw.get();
            wifi_activate(cx, &w, asking, tried, password, None, false);
          },
        );

        let password_row = move |_cx: &Cx| {
          Row::new()
          .align(Align::Center)
          .gap(5)
          .style(move || Style::new().width(INNER - 28.0).padding(3, 3))
          .child(
            TextInput::new(password)
              .password(true)
              .max_length(Some(63))
              .placeholder("Password")
              .focus(open)
              .on_accept(move |cx, pw| {
                if !pw.is_empty() {
                  let w = netw.get();
                  wifi_activate(cx, &w, asking, tried, password, Some(pw), false);
                }
              })
              .style(
                move || Style::new()
                  .grow(1.0)
                  .basis(0.0)
                  .height(30.0)
                  .padding(0, 8)
                  .radius(8.0)
                  .background(surface())
                  .font(sans(12.0))
                  .color(text()),
              ),
          )
          .child(
            Button::new(Text::new("Connect").style(move || Style::new().font(medium(11.5)).color(on_accent())))
              .style(move || Style::new().height(28.0).padding(0, 10).radius(8.0).background(accent()))
              .hover_style(move || Style::new().background(accent_deep()))
              .on_click(move |cx| {
                let pw = password.get_untracked();
                if !pw.is_empty() {
                  let w = netw.get();
                  wifi_activate(cx, &w, asking, tried, password, Some(&pw), false);
                }
              }),
          ) };

        Column::new()
          .gap(1)
          .style(move || {
            Style::new()
              .width(INNER - 16.0)
              .padding(2, 3)
              .radius(9.0)
              .background(if on() {
                row_selected()
              } else if open() {
                overlay().with_alpha(0xaa as f32 / 255.0)
              } else {
                CLEAR
              })
              .border(1.0, if on() { accent() } else if open() { bar_border() } else { CLEAR })
              .transition(FADE)
          })
          .child(Row::new().align(Align::Center).gap(5).child(main).child(action))
          .child_when(open, password_row)
      },
    );

  scroll(content)
}

// ------------------------------------------------------------------- Sound page

fn audio_row(
  row: Memo<(String, String, bool)>,
  input: bool,
  select: impl Fn(&Cx, &str) + Copy + 'static,
) -> Button {
  let glyph = if input {
    "audio-input-microphone-symbolic"
  } else {
    "audio-speakers-symbolic"
  };
  let subtitle = move || {
    row.with(|(_, _, sel)| {
      match (input, *sel) {
        (false, true) => "Default output",
        (false, false) => "Select output",
        (true, true) => "Default input",
        (true, false) => "Select input",
      }
      .to_owned()
    })
  };
  Button::new(
    Row::new()
      .align(Align::Center)
      .gap(8)
      .style(move || Style::new().width(INNER - 16.0))
      .child(
        Icon::new(glyph)
          .size(18)
          .tint(move || Some(if row.with(|(_, _, sel)| *sel) { accent() } else { muted() })),
      )
      .child(
        Column::new()
          .gap(1)
          .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
          .child(
            Text::new(move || row.with(|(desc, _, _)| desc.clone()))
              .elide(Elide::End)
              .style(move || Style::new().font(medium(13.0)).color(text())),
          )
          .child(
            Text::new(subtitle)
              .elide(Elide::End)
              .style(move || Style::new().font(sans(10.5)).color(muted())),
          ),
      )
      .child(
        Row::new()
          .child(icon("object-select-symbolic", 14, move || Some(accent())))
          .visible(move || row.with(|(_, _, sel)| *sel)),
      )
      .child(
        Row::new()
          .child(Text::new("Use").style(move || Style::new().font(sans(11.0)).color(muted())))
          .visible(move || !row.with(|(_, _, sel)| *sel)),
      ),
  )
  .accessible_name(move || row.with(|(_, name, _)| name.clone()))
  .style(move || {
    let selected = row.with(|(_, _, sel)| *sel);
    Style::new()
      .width(INNER - 16.0)
      .height(ROW_H)
      .padding(0, 6)
      .radius(9.0)
      .background(if selected { row_selected() } else { CLEAR })
      .border(1.0, if selected { accent() } else { CLEAR })
      .transition(FADE)
  })
  .hover_style(move || Style::new().background(border().with_alpha(0x55 as f32 / 255.0)))
  .on_click(move |cx| {
    let name = row.with_untracked(|(_, n, _)| n.clone());
    select(cx, &name);
  })
}

fn sound_page(cx: &Cx) -> ScrollView {
  let audio = cx.audio();
  let sink = audio.default_sink();
  let sinks = audio.sinks();
  let sources = audio.sources();
  let default_source = audio.default_source();
  let sink_muted = move || sink.with(|s| s.as_ref().is_some_and(|s| s.muted));
  let volume = move || sink.with(|s| s.as_ref().map_or(0, |s| s.volume_percent));

  // Slider follows the default sink and sends only real changes.
  let v = cx.signal(volume() as f32);
  cx.effect(move || {
    let target = sink.with(|s| s.as_ref().map_or(0.0, |s| s.volume_percent as f32));
    if (v.get_untracked() - target).abs() > 0.5 {
      v.set(target);
    }
  });
  let sender = cx.clone();
  cx.effect(move || {
    let now = v.get().round() as u32;
    let cur = sink.with(|s| s.as_ref().map(|s| s.volume_percent));
    if cur.is_some_and(|c| c != now) {
      let name = untrack(|| sink.with(|s| s.as_ref().map(|s| s.name.clone())));
      if let Some(name) = name {
        sender.audio().set_sink_volume(&name, now);
      }
    }
  });

  let volume_card = Column::new()
    .gap(6)
    .style(move || Style::new().width(INNER - 16.0).padding(8, 8).radius(10.0).background(tile_bg()))
    .child(
      Row::new()
        .align(Align::Center)
        .child(
          Text::new("Output volume")
            .style(move || Style::new().font(medium(13.0)).color(text()).grow(1.0).basis(0.0)),
        )
        .child(
          Text::new(move || format!("{}%", v.get().round()))
            .style(move || Style::new().font(sans(11.0)).color(muted())),
        ),
    )
    .child(
      Row::new()
        .align(Align::Center)
        .gap(8)
        .child(
          Button::new(
            Icon::new(move || {
              named(if sink_muted() {
                "audio-volume-muted-symbolic"
              } else {
                "audio-volume-high-symbolic"
              })
            })
            .size(16)
            .tint(move || Some(text())),
          )
          .accessible_name("Mute")
          .style(move || Style::new().padding(6, 6).radius(12.0).background(pill()).transition(FADE))
          .hover_style(move || Style::new().background(hover()))
          .on_click(|cx| cx.audio().toggle_mute()),
        )
        .child(
          Slider::new(v)
            .range(0.0, 100.0)
            .step(1.0)
            .wheel_step(5.0)
            .style(
              move || Style::new()
                .grow(1.0)
                .basis(0.0)
                .height(8.0)
                .radius(4.0)
                .background(pill()),
            )
            .fill_style(move || Style::new().radius(4.0).background(accent()))
            .handle_style(move || Style::new().width(14.0).height(14.0).radius(7.0).background(text())),
        ),
    );

  let out_rows = cx.memo(move || {
    let default = sink.with(|s| s.as_ref().map(|s| s.name.clone()));
    sinks.with(|all| {
      let mut rows: Vec<(String, String, bool)> = all
        .iter()
        .map(|n| {
          (
            if n.description.is_empty() { n.name.clone() } else { n.description.clone() },
            n.name.clone(),
            default.as_deref() == Some(n.name.as_str()),
          )
        })
        .collect();
      rows.sort_by_key(|(_, _, sel)| !*sel);
      rows
    })
  });

  let in_rows = cx.memo(move || {
    let default = default_source.with(|s| s.as_ref().map(|s| s.name.clone()));
    sources.with(|all| {
      let mut rows: Vec<(String, String, bool)> = all
        .iter()
        .filter(|n| !n.name.ends_with(".monitor") && !n.description.starts_with("Monitor of"))
        .map(|n| {
          (
            if n.description.is_empty() { n.name.clone() } else { n.description.clone() },
            n.name.clone(),
            default.as_deref() == Some(n.name.as_str()),
          )
        })
        .collect();
      rows.sort_by_key(|(_, _, sel)| !*sel);
      rows
    })
  });

  let content = page_column(5)
    .child(volume_card)
    .child(heading("OUTPUT DEVICES", Row::new()))
    .child(
      empty_label("No audio outputs found.")
        .visible(move || out_rows.with(Vec::is_empty)),
    )
    .child(
      Column::new().gap(3).children_keyed(
        move || out_rows.get(),
        |(_, name, _)| name.clone(),
        move |_cx, row| {
          audio_row(row, false, |cx, name| cx.audio().set_default_sink(name))
        },
      ),
    )
    .child(heading("INPUT DEVICES", Row::new()))
    .child(
      empty_label("No audio inputs found.")
        .visible(move || in_rows.with(Vec::is_empty)),
    )
    .child(
      Column::new().gap(3).children_keyed(
        move || in_rows.get(),
        |(_, name, _)| name.clone(),
        move |_cx, row| {
          audio_row(row, true, |cx, name| cx.audio().set_default_source(name))
        },
      ),
    );

  scroll(content)
}

// --------------------------------------------------------------- Bluetooth page

fn bt_page(cx: &Cx) -> ScrollView {
  let bt = cx.bluetooth();
  let adapters = bt.adapters();
  let devices = bt.devices();
  let adapter = cx.memo(move || adapters.with(|a| a.first().cloned()));
  let powered = move || adapter.with(|a| a.as_ref().is_some_and(|a| a.powered));
  let scanning = cx.signal(false);
  let discovering = move || adapter.with(|a| a.as_ref().is_some_and(|a| a.discovering));
  let list = cx.memo(move || {
    if !powered() {
      return vec![];
    }
    let mut all: Vec<BluetoothDevice> = devices.with(|d| {
      d.iter()
        .filter(|d| d.paired || (!d.name.is_empty() && !d.address.is_empty()))
        .cloned()
        .collect()
    });
    all.sort_by_key(|d| (!d.connected, !d.paired, d.name.to_lowercase()));
    all
  });

  let scan = scan_pill(
    move || powered(),
    move |_| scanning.update(|on| *on = !*on),
  );

  let content = page_column(5)
    .child(heading("DEVICES", scan))
    // Scoped discovery stays active while scanning and powered.
    .child_when(
      move || scanning.get() && powered(),
      |cx| {
        cx.bluetooth().discovery();
        Row::new()
      },
    )
    .child(
      empty_label("Bluetooth is off. Turn it on to pair devices.")
        .visible(move || !powered()),
    )
    .child(
      empty_label(move || {
        if discovering() {
          "Scanning for devices…".to_owned()
        } else {
          "No Bluetooth devices found. Try Scan.".to_owned()
        }
      })
      .visible(move || powered() && list.with(Vec::is_empty)),
    )
    .children_keyed(
      move || list.get(),
      |d: &BluetoothDevice| d.path.clone(),
      move |_cx, dev| {
        let on = move || dev.with(|d| d.connected);
        let status = move || {
          dev.with(|d| {
            let s = if d.connected {
              "Connected"
            } else if d.paired {
              "Paired"
            } else {
              "Available"
            };
            format!("{s} · {}", d.address)
          })
        };
        let label = {
          let dev = dev;
          move || {
            dev.with(|d| {
              if d.connected {
                "Disconnect".to_owned()
              } else if d.paired {
                "Connect".to_owned()
              } else {
                "Pair".to_owned()
              }
            })
          }
        };
        let click = move |cx: &Cx| {
          let d = dev.get();
          if d.connected {
            cx.bluetooth().disconnect(&d.path);
          } else if d.paired {
            cx.bluetooth().connect(&d.path);
          } else {
            cx.bluetooth().pair(&d.path);
          }
        };
        let main = Button::new(
          Row::new()
            .align(Align::Center)
            .gap(8)
            .style(move || Style::new().grow(1.0).basis(0.0))
            .child(
              Icon::new("bluetooth-symbolic")
                .size(18)
                .tint(move || Some(if on() { accent() } else { muted() })),
            )
            .child(
              Column::new()
                .gap(1)
                .style(move || Style::new().grow(1.0).basis(0.0).shrink(1.0))
                .child(
                  Text::new(move || dev.with(|d| d.name.clone()))
                    .elide(Elide::End)
                    .style(move || Style::new().font(medium(13.0)).color(text())),
                )
                .child(
                  Text::new(status)
                    .elide(Elide::End)
                    .style(move || Style::new().font(sans(10.5)).color(muted())),
                ),
            ),
        )
        .style(move || Style::new().grow(1.0).basis(0.0).height(38.0).padding(0, 4).radius(8.0))
        .hover_style(move || Style::new().background(border().with_alpha(0x55 as f32 / 255.0)))
        .on_click(move |cx| {
          let d = dev.get();
          if !d.connected {
            if d.paired {
              cx.bluetooth().connect(&d.path);
            } else {
              cx.bluetooth().pair(&d.path);
            }
          }
        });

        let action = action_button(
          {
            let label = label;
            move || label()
          },
          move || on(),
          click,
        );

        Row::new()
          .align(Align::Center)
          .gap(5)
          .style(move || {
            Style::new()
              .width(INNER - 16.0)
              .height(ROW_H)
              .padding(0, 5)
              .radius(9.0)
              .background(if on() { row_selected() } else { CLEAR })
              .border(1.0, if on() { accent() } else { CLEAR })
              .transition(FADE)
          })
          .child(main)
          .child(action)
      },
    );

  scroll(content)
}
