//! Warm Moon's persisted settings: dock options and pinned apps, bar layout,
//! animation timings, the eleven-colour shell palette and the icon theme.
//! Everything lives in one `saved_state` signal so edits apply live and
//! survive restarts.

use crabshell::prelude::*;
use crabshell::serde::{Deserialize, Serialize};
use std::cell::RefCell;

/// Every editable colour Warm Moon paints. The defaults are Rosé Pine Moon.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, crate = "crabshell::serde")]
pub struct Palette {
  pub base: Color,
  pub panel: Color,
  pub border: Color,
  pub text: Color,
  pub muted: Color,
  pub accent: Color,
  pub secondary: Color,
  pub highlight: Color,
  pub danger: Color,
  pub info: Color,
  pub active: Color,
}

impl Default for Palette {
  fn default() -> Self {
    ThemePreset::RosePineMoon.palette()
  }
}

/// Built-in palettes users can switch between from the Theme page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemePreset {
  RosePine,
  RosePineMoon,
  RosePineDawn,
  Dracula,
  Catppuccin,
}

impl ThemePreset {
  pub const ALL: [ThemePreset; 5] = [
    ThemePreset::RosePine,
    ThemePreset::RosePineMoon,
    ThemePreset::RosePineDawn,
    ThemePreset::Dracula,
    ThemePreset::Catppuccin,
  ];

  pub fn id(self) -> &'static str {
    match self {
      ThemePreset::RosePine => "rose_pine",
      ThemePreset::RosePineMoon => "rose_pine_moon",
      ThemePreset::RosePineDawn => "rose_pine_dawn",
      ThemePreset::Dracula => "dracula",
      ThemePreset::Catppuccin => "catppuccin",
    }
  }

  pub fn label(self) -> &'static str {
    match self {
      ThemePreset::RosePine => "Rosé Pine",
      ThemePreset::RosePineMoon => "Rosé Pine Moon",
      ThemePreset::RosePineDawn => "Rosé Pine Dawn",
      ThemePreset::Dracula => "Dracula",
      ThemePreset::Catppuccin => "Catppuccin",
    }
  }

  pub fn from_id(id: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|preset| preset.id() == id)
  }

  pub fn matching(palette: Palette) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|preset| preset.palette() == palette)
  }

  pub fn palette(self) -> Palette {
    match self {
      ThemePreset::RosePine => Palette {
        base: Color::hex("#191724"),
        panel: Color::hex("#1f1d2e"),
        border: Color::hex("#403d52"),
        text: Color::hex("#e0def4"),
        muted: Color::hex("#908caa"),
        accent: Color::hex("#c4a7e7"),
        secondary: Color::hex("#31748f"),
        highlight: Color::hex("#f6c177"),
        danger: Color::hex("#eb6f92"),
        info: Color::hex("#9ccfd8"),
        active: Color::hex("#ebbcba"),
      },
      ThemePreset::RosePineMoon => Palette {
        base: Color::hex("#232136"),
        panel: Color::hex("#2a273f"),
        border: Color::hex("#56526e"),
        text: Color::hex("#e0def4"),
        muted: Color::hex("#908caa"),
        accent: Color::hex("#c4a7e7"),
        secondary: Color::hex("#3e8fb0"),
        highlight: Color::hex("#f6c177"),
        danger: Color::hex("#eb6f92"),
        info: Color::hex("#9ccfd8"),
        active: Color::hex("#ea9a97"),
      },
      ThemePreset::RosePineDawn => Palette {
        base: Color::hex("#faf4ed"),
        panel: Color::hex("#fffaf3"),
        border: Color::hex("#cecacd"),
        text: Color::hex("#575279"),
        muted: Color::hex("#797593"),
        accent: Color::hex("#907aa9"),
        secondary: Color::hex("#286983"),
        highlight: Color::hex("#ea9d34"),
        danger: Color::hex("#b4637a"),
        info: Color::hex("#56949f"),
        active: Color::hex("#d7827e"),
      },
      ThemePreset::Dracula => Palette {
        base: Color::hex("#282a36"),
        panel: Color::hex("#44475a"),
        border: Color::hex("#6272a4"),
        text: Color::hex("#f8f8f2"),
        muted: Color::hex("#7d85b0"),
        accent: Color::hex("#bd93f9"),
        secondary: Color::hex("#8be9fd"),
        highlight: Color::hex("#f1fa8c"),
        danger: Color::hex("#ff5555"),
        info: Color::hex("#50fa7b"),
        active: Color::hex("#ff79c6"),
      },
      ThemePreset::Catppuccin => Palette {
        base: Color::hex("#1e1e2e"),
        panel: Color::hex("#313244"),
        border: Color::hex("#45475a"),
        text: Color::hex("#cdd6f4"),
        muted: Color::hex("#a6adc8"),
        accent: Color::hex("#cba6f7"),
        secondary: Color::hex("#89b4fa"),
        highlight: Color::hex("#f9e2af"),
        danger: Color::hex("#f38ba8"),
        info: Color::hex("#94e2d5"),
        active: Color::hex("#f5c2e7"),
      },
    }
  }
}

/// Identifies one palette entry for the colour editor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaletteKey {
  Base,
  Panel,
  Border,
  Text,
  Muted,
  Accent,
  Secondary,
  Highlight,
  Danger,
  Info,
  Active,
}

impl PaletteKey {
  pub const ALL: [PaletteKey; 11] = [
    PaletteKey::Base,
    PaletteKey::Panel,
    PaletteKey::Border,
    PaletteKey::Text,
    PaletteKey::Muted,
    PaletteKey::Accent,
    PaletteKey::Secondary,
    PaletteKey::Highlight,
    PaletteKey::Danger,
    PaletteKey::Info,
    PaletteKey::Active,
  ];

  pub fn title(self) -> &'static str {
    match self {
      PaletteKey::Base => "Background",
      PaletteKey::Panel => "Panel",
      PaletteKey::Border => "Border",
      PaletteKey::Text => "Text",
      PaletteKey::Muted => "Muted",
      PaletteKey::Accent => "Accent",
      PaletteKey::Secondary => "Secondary",
      PaletteKey::Highlight => "Highlight",
      PaletteKey::Danger => "Danger",
      PaletteKey::Info => "Info",
      PaletteKey::Active => "Active",
    }
  }

  pub fn subtitle(self) -> &'static str {
    match self {
      PaletteKey::Base => "Dock, bar, panels and window surfaces",
      PaletteKey::Panel => "Raised tiles, tabs, menus and controls",
      PaletteKey::Border => "Outlines, frames and hairlines",
      PaletteKey::Text => "Primary labels, clock and foreground text",
      PaletteKey::Muted => "Secondary text, icons and hover tint",
      PaletteKey::Accent => "Focus, switches, selection and dock glow",
      PaletteKey::Secondary => "Wi-Fi/Bluetooth glyphs and suggested actions",
      PaletteKey::Highlight => "Volume glyph and highlighted workspace dot",
      PaletteKey::Danger => "Shutdown glyph, errors and destructive actions",
      PaletteKey::Info => "Logout glyph",
      PaletteKey::Active => "Spare accent kept with saved palettes",
    }
  }

  pub fn get(self, palette: Palette) -> Color {
    match self {
      PaletteKey::Base => palette.base,
      PaletteKey::Panel => palette.panel,
      PaletteKey::Border => palette.border,
      PaletteKey::Text => palette.text,
      PaletteKey::Muted => palette.muted,
      PaletteKey::Accent => palette.accent,
      PaletteKey::Secondary => palette.secondary,
      PaletteKey::Highlight => palette.highlight,
      PaletteKey::Danger => palette.danger,
      PaletteKey::Info => palette.info,
      PaletteKey::Active => palette.active,
    }
  }

  pub fn set(self, palette: &mut Palette, color: Color) {
    match self {
      PaletteKey::Base => palette.base = color,
      PaletteKey::Panel => palette.panel = color,
      PaletteKey::Border => palette.border = color,
      PaletteKey::Text => palette.text = color,
      PaletteKey::Muted => palette.muted = color,
      PaletteKey::Accent => palette.accent = color,
      PaletteKey::Secondary => palette.secondary = color,
      PaletteKey::Highlight => palette.highlight = color,
      PaletteKey::Danger => palette.danger = color,
      PaletteKey::Info => palette.info = color,
      PaletteKey::Active => palette.active = color,
    }
  }
}

pub fn hex_string(color: Color) -> String {
  format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

/// Which monitor corner notification popups grow out of.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", crate = "crabshell::serde")]
pub enum NotificationCorner {
  TopLeft,
  #[default]
  TopRight,
  BottomLeft,
  BottomRight,
}

impl NotificationCorner {
  pub const ALL: [NotificationCorner; 4] = [
    NotificationCorner::TopLeft,
    NotificationCorner::TopRight,
    NotificationCorner::BottomLeft,
    NotificationCorner::BottomRight,
  ];

  pub fn label(self) -> &'static str {
    match self {
      NotificationCorner::TopLeft => "Top left",
      NotificationCorner::TopRight => "Top right",
      NotificationCorner::BottomLeft => "Bottom left",
      NotificationCorner::BottomRight => "Bottom right",
    }
  }

  pub fn is_right(self) -> bool {
    matches!(self, NotificationCorner::TopRight | NotificationCorner::BottomRight)
  }

  pub fn is_bottom(self) -> bool {
    matches!(self, NotificationCorner::BottomLeft | NotificationCorner::BottomRight)
  }
}

/// Dock preferences, applied live.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, crate = "crabshell::serde")]
pub struct DockPrefs {
  /// Icon size in logical pixels, 24 to 96.
  pub icon_size: f32,
  /// Space between icons, in pixels at the normal icon size.
  pub gap: f32,
  /// Attach the dock to the bottom screen edge with concave flares.
  pub concave: bool,
  /// Gap between the dock and the bottom screen edge.
  pub edge_gap: f32,
  /// Corner radius of the dock background.
  pub radius: f32,
  /// Zoom (spread) duration in ms.
  pub zoom_time: f32,
  /// Hover zoom level in percent: how much the hovered icon grows.
  pub zoom_amount: f32,
  /// Click darken duration in ms.
  pub click_time: f32,
  /// Launch bounce duration in ms.
  pub bounce_time: f32,
  /// Item add/remove slide duration in ms.
  pub move_time: f32,
  /// Focused-application glow fade duration in ms.
  pub glow_time: f32,
  /// Hide (auto-hide) slide duration in ms.
  pub hide_time: f32,
  /// Fade (auto-hide) duration in ms.
  pub fade_time: f32,
}

impl Default for DockPrefs {
  fn default() -> Self {
    Self {
      icon_size: 44.0,
      gap: 8.0,
      concave: false,
      edge_gap: 10.0,
      radius: 20.0,
      zoom_time: 200.0,
      zoom_amount: 38.0,
      click_time: 300.0,
      bounce_time: 600.0,
      move_time: 450.0,
      glow_time: 300.0,
      hide_time: 250.0,
      fade_time: 250.0,
    }
  }
}

/// Dock layout presets: a floating pill or an edge-attached concave dock.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DockPreset {
  Floating,
  Concave,
}

impl DockPreset {
  pub const ALL: [DockPreset; 2] = [DockPreset::Floating, DockPreset::Concave];

  pub fn label(self) -> &'static str {
    match self {
      DockPreset::Floating => "Floating dock",
      DockPreset::Concave => "Concave dock",
    }
  }

  pub fn matching(dock: DockPrefs) -> Self {
    if dock.concave {
      DockPreset::Concave
    } else {
      DockPreset::Floating
    }
  }

  pub fn apply(self, mut dock: DockPrefs) -> DockPrefs {
    match self {
      DockPreset::Floating => {
        dock.concave = false;
        if dock.edge_gap < 1.0 {
          dock.edge_gap = 6.0;
        }
      }
      DockPreset::Concave => {
        dock.concave = true;
        dock.edge_gap = 0.0;
      }
    }
    dock
  }
}

/// Derived dock metrics shared by the dock and the panels above it.
#[derive(Clone, Copy, Debug)]
pub struct DockMetrics {
  pub icon: u32,
  pub btn_pad: u32,
  pub card_pad_v: u32,
  pub card_pad_h: u32,
  pub gap: u32,
  pub height: f32,
  pub radius: f32,
}

pub fn dock_metrics() -> DockMetrics {
  metrics_for(dock())
}

pub fn metrics_for(d: DockPrefs) -> DockMetrics {
  let icon = d.icon_size.clamp(24.0, 96.0).round();
  let icon_u = icon.max(1.0) as u32;
  let btn_pad = (icon * 0.14).round().max(2.0) as u32;
  let card_pad_v = (icon * 0.16).round().max(3.0) as u32;
  let card_pad_h = (icon * 0.27).round().max(4.0) as u32;
  DockMetrics {
    icon: icon_u,
    btn_pad,
    card_pad_v,
    card_pad_h,
    gap: d.gap.clamp(0.0, 40.0).round() as u32,
    height: icon + 2.0 * btn_pad as f32 + 2.0 * card_pad_v as f32,
    radius: d.radius.clamp(0.0, 40.0),
  }
}

/// Bar layout saved by the presets and the Advanced section.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, crate = "crabshell::serde")]
pub struct BarPrefs {
  pub split: bool,
  /// Edge-attached separated bars: flat top corners with concave flares
  /// where each bar joins the top screen edge.
  pub concave: bool,
  pub height: f32,
  pub radius: f32,
  pub shadow: bool,
  pub vertical_gap: f32,
  pub horizontal_gap: f32,
  pub reserve: bool,
  pub reserve_gap: f32,
}

impl Default for BarPrefs {
  fn default() -> Self {
    BarPreset::Separated.layout()
  }
}

impl BarPrefs {
  pub fn clamped(self) -> Self {
    Self {
      split: self.split,
      concave: self.concave,
      height: self.height.clamp(22.0, 80.0).round(),
      radius: self.radius.clamp(0.0, 60.0).round(),
      shadow: self.shadow,
      vertical_gap: self.vertical_gap.clamp(0.0, 200.0).round(),
      horizontal_gap: self.horizontal_gap.clamp(0.0, 200.0).round(),
      reserve: self.reserve,
      reserve_gap: self.reserve_gap.clamp(0.0, 200.0).round(),
    }
  }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BarPreset {
  Separated,
  SeparatedBars,
  SingleFloating,
  Single,
}

impl BarPreset {
  pub const ALL: [BarPreset; 4] = [
    BarPreset::Separated,
    BarPreset::SeparatedBars,
    BarPreset::SingleFloating,
    BarPreset::Single,
  ];

  pub fn label(self) -> &'static str {
    match self {
      BarPreset::Separated => "Separated floating bar",
      BarPreset::SeparatedBars => "Separated bars",
      BarPreset::SingleFloating => "Single floating bar",
      BarPreset::Single => "Single bar",
    }
  }

  pub fn layout(self) -> BarPrefs {
    let separated = BarPrefs {
      split: true,
      concave: false,
      height: 33.0,
      radius: 12.0,
      shadow: true,
      vertical_gap: 6.0,
      horizontal_gap: 6.0,
      reserve: true,
      reserve_gap: 0.0,
    };
    match self {
      BarPreset::Separated => separated,
      BarPreset::SeparatedBars => BarPrefs {
        split: true,
        concave: true,
        vertical_gap: 0.0,
        horizontal_gap: 0.0,
        ..separated
      },
      BarPreset::SingleFloating => BarPrefs {
        split: false,
        ..separated
      },
      BarPreset::Single => BarPrefs {
        split: false,
        radius: 0.0,
        vertical_gap: 0.0,
        horizontal_gap: 0.0,
        ..separated
      },
    }
  }

  pub fn matching(layout: BarPrefs) -> Option<Self> {
    let layout = layout.clamped();
    Self::ALL
      .into_iter()
      .find(|preset| preset.layout().clamped() == layout)
  }
}

/// Everything the Settings window edits, stored under one saved_state key.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, crate = "crabshell::serde")]
pub struct Prefs {
  pub palette: Palette,
  /// Shell background opacity in percent, shared by the bar, dock, panels,
  /// OSD and lock pill. Seeded from the alpha of `theme::SHELL_BG`.
  pub opacity: f32,
  pub dock: DockPrefs,
  pub bar: BarPrefs,
  /// Desktop entry IDs pinned to the dock, in order.
  pub pinned: Vec<String>,
  /// Desktop entry IDs pinned to the launcher (favorites), in order.
  /// `None` until migrated from the old shared dock pin list.
  pub launcher_pinned: Option<Vec<String>>,
  /// Icon theme directory name, shared by the shell and desktop apps.
  pub icon_theme: String,
  /// Cursor theme directory name, shared by Hyprland, GTK and desktop apps.
  pub cursor_theme: String,
  /// Cursor size in logical pixels.
  pub cursor_size: f32,
  /// Screen corner notification popups grow out of.
  pub notification_corner: NotificationCorner,
}

impl Default for Prefs {
  fn default() -> Self {
    Self {
      palette: Palette::default(),
      opacity: crate::theme::SHELL_BG.a as f32 / 255.0 * 100.0,
      dock: DockPrefs::default(),
      bar: BarPrefs::default(),
      pinned: vec![
        "app.liten.Gram".into(),
        "rio".into(),
        "zen".into(),
      ],
      launcher_pinned: None,
      icon_theme: crate::icons::DEFAULT.to_owned(),
      cursor_theme: crate::cursor::DEFAULT_THEME.to_owned(),
      cursor_size: crate::cursor::DEFAULT_SIZE,
      notification_corner: NotificationCorner::default(),
    }
  }
}

struct Derived {
  palette: Memo<Palette>,
  opacity: Memo<f32>,
  dock: Memo<DockPrefs>,
  bar: Memo<BarPrefs>,
  pinned: Memo<Vec<String>>,
  launcher_pinned: Memo<Vec<String>>,
  icon_theme: Memo<String>,
  cursor_theme: Memo<String>,
  cursor_size: Memo<f32>,
  notification_corner: Memo<NotificationCorner>,
}

thread_local! {
  static PREFS: RefCell<Option<Signal<Prefs>>> = const { RefCell::new(None) };
  static DERIVED: RefCell<Option<Derived>> = const { RefCell::new(None) };
}

/// Creates the persisted settings signal and installs it, with derived memos
/// for each group so unrelated changes don't invalidate every style.
/// Call once from the root closure before building any window.
pub fn install(cx: &Cx) -> Signal<Prefs> {
  let prefs = cx.saved_state("warm-moon preferences", Prefs::default());
  // Migrate the old shared dock/launcher pin list into a separate launcher
  // favorites list once, then keep the two independent.
  if prefs.with(|p| p.launcher_pinned.is_none()) {
    let favorites = prefs.with(|p| p.pinned.clone());
    prefs.update(|p| p.launcher_pinned = Some(favorites));
  }
  let derived = Derived {
    palette: cx.memo(move || prefs.with(|p| p.palette)),
    opacity: cx.memo(move || prefs.with(|p| p.opacity)),
    dock: cx.memo(move || prefs.with(|p| p.dock)),
    bar: cx.memo(move || prefs.with(|p| p.bar).clamped()),
    pinned: cx.memo(move || prefs.with(|p| p.pinned.clone())),
    launcher_pinned: cx.memo(move || {
      prefs.with(|p| p.launcher_pinned.clone().unwrap_or_default())
    }),
    icon_theme: cx.memo(move || prefs.with(|p| p.icon_theme.clone())),
    cursor_theme: cx.memo(move || prefs.with(|p| p.cursor_theme.clone())),
    cursor_size: cx.memo(move || prefs.with(|p| p.cursor_size)),
    notification_corner: cx.memo(move || prefs.with(|p| p.notification_corner)),
  };
  PREFS.with(|slot| *slot.borrow_mut() = Some(prefs));
  DERIVED.with(|slot| *slot.borrow_mut() = Some(derived));
  prefs
}

pub fn signal() -> Signal<Prefs> {
  PREFS.with(|slot| {
    slot
      .borrow()
      .expect("config::install runs in the root closure before any window")
  })
}

/// The current settings. Reading this inside a binding or effect subscribes
/// to every settings change.
pub fn prefs() -> Prefs {
  signal().get()
}

pub fn palette() -> Palette {
  DERIVED.with(|slot| slot.borrow().as_ref().expect("config::install").palette.get())
}

pub fn opacity() -> f32 {
  DERIVED.with(|slot| slot.borrow().as_ref().expect("config::install").opacity.get())
}

pub fn dock() -> DockPrefs {
  DERIVED.with(|slot| slot.borrow().as_ref().expect("config::install").dock.get())
}

pub fn bar() -> BarPrefs {
  DERIVED.with(|slot| slot.borrow().as_ref().expect("config::install").bar.get())
}

pub fn pinned() -> Vec<String> {
  DERIVED.with(|slot| slot.borrow().as_ref().expect("config::install").pinned.get())
}

pub fn launcher_pinned() -> Vec<String> {
  DERIVED.with(|slot| {
    slot
      .borrow()
      .as_ref()
      .expect("config::install")
      .launcher_pinned
      .get()
  })
}

pub fn icon_theme() -> String {
  DERIVED.with(|slot| slot.borrow().as_ref().expect("config::install").icon_theme.get())
}

pub fn cursor_theme() -> String {
  DERIVED.with(|slot| slot.borrow().as_ref().expect("config::install").cursor_theme.get())
}

pub fn cursor_size() -> f32 {
  DERIVED.with(|slot| slot.borrow().as_ref().expect("config::install").cursor_size.get())
}

pub fn notification_corner() -> NotificationCorner {
  DERIVED.with(|slot| {
    slot
      .borrow()
      .as_ref()
      .expect("config::install")
      .notification_corner
      .get()
  })
}

pub fn update(f: impl FnOnce(&mut Prefs)) {
  signal().update(f);
}

pub fn set_palette(palette: Palette) {
  update(|p| p.palette = palette);
}

pub fn set_opacity(opacity: f32) {
  update(|p| p.opacity = opacity.clamp(0.0, 100.0));
}

pub fn set_bar(bar: BarPrefs) {
  update(|p| p.bar = bar.clamped());
}

pub fn set_dock(dock: DockPrefs) {
  update(|p| p.dock = dock);
}

pub fn set_icon_theme(theme: &str) {
  let theme = theme.trim();
  if !theme.is_empty() && !theme.contains('/') {
    update(|p| p.icon_theme = theme.to_owned());
  }
}

pub fn set_cursor_theme(theme: &str) {
  let theme = theme.trim();
  if !theme.is_empty()
    && !theme.contains('/')
    && !theme.contains('\n')
    && !theme.contains('\r')
    && !theme.contains('"')
    && !theme.contains('\\')
  {
    update(|p| p.cursor_theme = theme.to_owned());
  }
}

pub fn set_cursor_size(size: f32) {
  update(|p| {
    p.cursor_size = size
      .round()
      .clamp(crate::cursor::MIN_SIZE, crate::cursor::MAX_SIZE)
  });
}

pub fn set_notification_corner(corner: NotificationCorner) {
  update(|p| p.notification_corner = corner);
}

pub fn pin(id: &str) {
  update(|p| {
    if !p.pinned.iter().any(|x| x == id) {
      p.pinned.push(id.to_owned());
    }
  });
}

pub fn unpin(id: &str) {
  update(|p| p.pinned.retain(|x| x != id));
}

pub fn pin_launcher(id: &str) {
  update(|p| {
    let list = p.launcher_pinned.get_or_insert_with(Vec::new);
    if !list.iter().any(|x| x == id) {
      list.push(id.to_owned());
    }
  });
}

pub fn unpin_launcher(id: &str) {
  update(|p| {
    if let Some(list) = &mut p.launcher_pinned {
      list.retain(|x| x != id);
    }
  });
}

/// Saves a new order for the pinned entries loaded in the dock. Pinned ids
/// that could not be loaded stay at the end so a reorder never drops them.
pub fn reorder_pinned(loaded: &[String]) {
  if loaded.is_empty() {
    return;
  }
  update(|p| {
    let mut next = loaded.to_vec();
    for id in &p.pinned {
      if !next.iter().any(|x| x == id) {
        next.push(id.clone());
      }
    }
    if next != p.pinned {
      p.pinned = next;
    }
  });
}
