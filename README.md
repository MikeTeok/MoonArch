# MoonArch

A **dotfiles-style backup** of the Warm Moon Hyprland desktop on Arch Linux: a Rosé Pine
Moon palette shared across Hyprland, Warm Moon (Crabshell), the GTK file picker,
Cajonera, the login greeter, terminal, editor, and CLI.

**The repo root mirrors `$HOME`.** A file at `.config/hypr/hyprland.lua` in this repo
belongs at `~/.config/hypr/hyprland.lua`; `.local/share/themes/...` belongs under
`~/.local/share/themes/...`; `Documents/Github/...` belongs under
`~/Documents/Github/...`, and so on. The only non-home files are repo metadata:
`README.md`, `INSTALL.md`, `packages.txt`, `restore.sh`, `.gitignore`, and `.git/`.

Snapshot date: **2027-01-01**
Host: Arch Linux (`archmoon`), Hyprland 0.57.2, Crabshell 1.4.0, Rio 0.6.0, Gram 3.8.1,
greetd 0.10.3, Capturador fork `12ba07b`, Cajonera fork `5cb6d58` (v0.7.2 base).

Build outputs, binaries, caches, browser data, tokens, and generated databases are
intentionally excluded.

---

## Layout (`repo path` = `$HOME-relative path`)

| Repo path | What it is |
| --- | --- |
| `.config/hypr/hyprland.lua` | Hyprland Lua config: Rosé Pine Moon palette, blur, borders, animations, hyprbars (optional plugin), autostart, workspace/F-key bindings, Capturador no-anim rule |
| `.config/crabshell/` | Installed Warm Moon shell crate (`Cargo.toml`, `Cargo.lock`, `src/` incl. fonts) |
| `Documents/Github/crabshell/desktops/warm-moon/` | Working repo copy of the Warm Moon crate (matches `.config/crabshell`) |
| `.local/state/warm-moon/state.json` | Saved palette, opacity 60, icon theme, pins, bar/dock preferences, wallpaper |
| `.local/bin/capturador-capture` | Executable helper for Hyprland F12/Print (region) and Shift+F12/Shift+Print (active window); invokes `capturador --background --capture[-window]` |
| `.local/share/applications/` | Desktop entries restored by MoonArch: `cajonera.desktop`, `com.capturador.Capturador.desktop`, `rio.desktop`, `app.liten.Gram.desktop`, `zen.desktop`, `wallpaper-picker.desktop` |
| `.local/share/icons/hicolor/` | Small custom icons (`moonarch-*`, `cajonera`, `capturador.svg`, `rio.png`, `gnome-terminal-warm.png`, `kitty-warm.svg`); MacTahoe icon theme itself is excluded |
| `.local/share/themes/WarmMoon/gtk-3.0/gtk.css` | Generated GTK 3 file-picker theme snapshot |
| `.config/gtk-3.0/settings.ini`, `.config/gtk-4.0/settings.ini` | GTK 3/4 theme, font, dark preference, icon theme |
| `.local/share/fonts/Rubik-VF.ttf` | Rubik variable font used by Warm Moon and GTK (Iosevka fonts are external/large and not backed up) |
| `.config/rio/config.toml`, `.config/rio/themes/` | Active Rio config (including Iosevka font settings) and Rosé Pine themes |
| `.rio/themes/` | Older duplicate Rio theme copy present on the original machine (not active) |
| `.config/gram/settings.jsonc` | Gram font sizes and Rosé Pine Moon transparency overrides |
| `.config/opencode/cli.json`, `.config/opencode/themes/rosepine-transparent.json` | OpenCode theme selection and custom transparent Rosé Pine theme |
| `.config/cajonera/config.toml` | `theme = "warm_moon"`, `opacity = 60`, `show_hidden = true`, `session_restore = "home"`, Rio terminal |
| `.local/share/Capturador/preferences.json` | Capturador user preferences (`language = en`, `theme = system`, `capture = f12`, etc.) |
| `Documents/Github/cajonera/` | Cajonera fork **overlay only**: all files changed vs upstream v0.7.2 (`ece9c57..5cb6d58`) + `warm-moon.patch` (new `warm_moon.rs` excluded from patch, included in overlay) |
| `Documents/Github/capturador/` | Capturador fork **overlay only**: all files changed vs upstream `5cbf06d` (`5cbf06d..12ba07b`) + `warm-moon.patch` (new `src/warm_moon.rs` excluded from patch, included in overlay) |
| `Documents/Github/warm-moon-greeter/` | Complete greeter source, assets, installer, and `install/` configs |
| `.config/fish/config.fish`, `.config/fish/themes/Rosé Pine Moon.theme` | Fish startup and palette |
| `.config/oh-my-posh/easy-term.omp.json` | Rosé Pine Moon Oh My Posh prompt |
| `.config/mimeapps.list` | Default apps (Zen browser for web) |
| `.config/zen/w5ve9ds7.Default (release)/chrome/` | Zen CSS only: `userChrome.css`, `userContent.css`, non-newtab `includes/` (requires `toolkit.legacyUserProfileCustomizations.stylesheets = true`; profile data and Zen theme mods are excluded) |
| `Pictures/pink-clouds.jpg` | Shared desktop, lock screen, and greeter wallpaper |

### Hyprland workspaces and keybindings

Hyprland 0.57.2 runs the Lua config at `.config/hypr/hyprland.lua`: Rosé Pine Moon
colours (`#c4a7e7` active border, transparent inactive border, `#232136` background),
5 px inner / 10 px outer gaps, 2 px borders, 12 px rounding, blur, animations, hyprbars
buttons, `hyprpm reload -n` plus `~/.cargo/bin/crabshell run` on startup, and the
Hyprland keybind-manager additions at the bottom of the file. `Super + E` opens Cajonera
through its installed wrapper (`/home/miketeok/.local/bin/cajonera`) instead of the
unused `fileManager = "dolphin"` placeholder.

Workspace behaviour and the fixes made during this session:

- Hyprland workspaces are **fixed numbered slots**, not a compact dynamic list.
  `Super + 1..9, 0` focuses workspace IDs 1–10; `Super + Shift + 1..9, 0` moves the
  focused window to that ID. Workspaces never renumber: windows on workspaces 1 and 4
  stay on 1 and 4.
- An empty, non-persistent workspace is destroyed when you leave it. That is why
  `e+1` / `e-1` (`Super + scroll down/up`) only visits workspaces that still exist and
  an unoccupied workspace seems to vanish until a window is placed in it.
- `Super + Shift + Right/Left` are the bindings added by `hypr-keybind-manager`. They
  use `r+1` / `r-1` to move the active window to the next/previous **numbered**
  workspace on the current monitor, including empty/nonexistent slots, so the target
  keeps a numeric ID and remains reachable with `Super + 1..0`.
- Selector gotcha: `N+1` is not a valid Hyprland selector. Unrecognized strings become
  **named** workspaces, so `workspace = "N+1"` created a workspace literally named
  `N+1`; it has no numeric ID and cannot be focused with `Super + 1..0`. Check actual
  workspace names with `hyprctl workspaces -j`.
- Valid workspace selectors used here: `r+1` / `r-1` (numbered, current monitor,
  including empty slots), `e+1` / `e-1` (existing workspaces, all monitors), and
  `empty` / `emptyn` / `emptynm` (first/next empty workspace). Named workspaces must be
  selected by name.
- Keybind-manager edits are appended under
  `-- Keybindings added by hypr-keybind-manager` in `hyprland.lua`; the iterative
  snapshots in `~/.config/hypr/backups/` are machine-local history and are not part of
  the dotfiles repo.
- No `persistent = true` workspace rules are enabled, so empty workspaces still
  disappear when left. If fixed always-present slots are wanted later, add
  `hl.workspace_rule({ workspace = tostring(i), persistent = true })` for 1–10.

### GTK file picker theme

The source of truth is `.config/crabshell/src/gtk.rs`. It generates the GTK CSS from the
live Warm Moon palette and rewrites it whenever the palette or opacity changes in Warm
Moon Settings.

- The whole chooser uses **one** background colour: `.background` and the separate CSD
  headerbar/titlebar paint `rgba(base, opacity / 100)`.
- The opacity setting of **60** is used directly as alpha **0.60**
  (`rgba(35, 33, 54, 0.60)` for Rosé Pine Moon base `#232136`), with no easing or
  conversion.
- Sidebar, path bar, toolbar, list/icon views, tree headers, and action bar are
  transparent, so they do not stack alpha on top of the single backing surface.
  Buttons, entries, selected rows, menus, and popovers keep solid palette tokens.
- Generated snapshot: `.local/share/themes/WarmMoon/gtk-3.0/gtk.css`.
- Already-running GTK apps need a restart to reload regenerated CSS; newly launched
  file pickers load the current theme.

### Warm Moon shell

`.config/crabshell` is the installed Warm Moon shell crate. It includes the bar, dock,
launcher, calendar, music, OSD, session menu, lock screen, settings app, embedded fonts,
and:

- preserved theme constants (`SHELL_BG` alpha `0x88`, transparent `BAR_BORDER`);
- live palette and opacity handling in `theme.rs`, `config.rs`, and `state.rs`;
- icon-theme propagation in `icons.rs` (GTK settings, gsettings, and shell state);
- `gtk.rs` for the live file-picker theme.

`Documents/Github/crabshell/desktops/warm-moon/` is the matching repo working copy from
the original machine; both copies are byte-for-byte identical.

### Cajonera

Fork: `https://github.com/MikeTeok/cajonera` (proper public fork of
`https://github.com/javicordero/cajonera`, default branch `main`, `origin` = fork,
`upstream` = upstream). Current commit `5cb6d58` is based on upstream **v0.7.2**
(`ece9c57`).

`Documents/Github/cajonera/` is a sparse **overlay** (not a full checkout): all 26
files changed/added in `ece9c57..5cb6d58` at their real paths plus `warm-moon.patch`
(tracked-file diff excluding the new `crates/cajonera/src/warm_moon.rs`, which is
included in the overlay). The installed binary at `~/.local/bin/cajonera` was rebuilt
from `5cb6d58` (not backed up); restart a running Cajonera to load it.

Fork changes:
- **Warm Moon theme:** adds `warm_moon` to `appearance.theme`; reads the eleven-colour
  palette from `~/.local/state/warm-moon/state.json` and updates live when Warm Moon
  Settings changes it (Rosé Pine Moon fallback). Named `Warm Moon` in every locale.
- **Shared opacity:** reads Warm Moon's `preferences.opacity`, clamped to Cajonera's
  40–100 range, and mirrors it read-only in Settings; config `opacity = 60` is the
  fallback. Active tab and curved feet stay solid `p.bg` while the window is
  translucent; tabs switch instantly (no spring/fade between separate shapes); popup
  menus remove the blue focus ring behind transparent corners.
- **Config:** `.config/cajonera/config.toml` uses `theme = "warm_moon"`,
  `opacity = 60`, `show_hidden = true`, `session_restore = "home"`, and
  `navigation.terminal = "rio --working-dir %d"`. The desktop entry uses custom
  `Icon=moonarch-cajonera`; its PNG/SVG icons are backed up. `session_restore = "home"`
  is config-file only (not in Settings UI) and opens a fresh Home tab on launch while
  restoring window geometry/sidebar; delete `~/.local/state/cajonera/session.toml` for
  a full state reset (state is not backed up).

### Capturador

Fork: `https://github.com/MikeTeok/capturador` (proper fork of
`https://github.com/javicordero/capturador`, default branch `main`, `origin` = fork,
`upstream` = upstream). The fork adds Warm Moon synchronization and English UI fixes on
top of upstream commit `5cbf06d`, in commits `7775119`, `481da6b`, `acc2ca6`, `415c2d9`, `ac88f70`, `cb7840d`, `43ad6ba`, `5c10d01` and `12ba07b`.

The current fork HEAD is `12ba07b` (pushed to `origin/main`). The installed release
binary at `~/.local/bin/capturador` is built from it (not backed up), alongside the
backed-up helper `~/.local/bin/capturador-capture`, the desktop entry
`com.capturador.Capturador.desktop`, its icon, and
`.local/share/Capturador/preferences.json`.

`Documents/Github/capturador/` is a sparse **overlay** (not a full checkout): all files
changed/added in `5cbf06d..12ba07b` at their real paths plus `warm-moon.patch`
(tracked-file diff; the new `src/warm_moon.rs` is included in the overlay and excluded
from the patch; the vendored `vendor/desktop-region/src/lib.rs` dim-selector change is
part of the fork).

The **System** theme (the default; stable code `system`) now follows the live Warm
Moon palette and shared `opacity` from `warm-moon preferences` in
`~/.local/state/warm-moon/state.json` (`$XDG_STATE_HOME/warm-moon/state.json`), like
Cajonera. There is no separate Warm Moon theme option; legacy saved `warm_moon`
preferences migrate to `system`. While System is active the panel, Settings and gallery
poll the state file, refresh the palette and repaint all windows live. The eleven Warm
Moon roles map onto Capturador's semantic `Palette` tokens; Warm Moon opacity (60 =
alpha 0.60) is applied as real window transparency on the panel, HUD, gallery, Settings,
toast and pinned-capture bar, while Light and Dark remain explicit opaque alternatives.
Hardcoded Spanish UI strings in the gallery, save dialogs/messages, pinned-capture and
startup notices, plus shortcut key names (`Impr Pant` → `Print Screen`, `Mayús` →
`Shift`, etc.) are localized to English. Bare F1–F24 shortcuts (such as F12) are accepted as global shortcuts, and shortcut recording/validation notices are localized to English. On Hyprland Wayland, region capture uses `grim` plus Capturador's own fullscreen Rune overlay instead of the xdg-desktop-portal share picker; the overlay dims the whole screen and keeps the dragged selection clear (`12ba07b`). Window/Monitor/Primary/Desktop use `hyprctl` + `grim`, and scroll capture is disabled for now. Other Wayland desktops keep the portal fallback. Linux user-visible messages (including show-in-folder fallback logs), the tray menu/tooltip and shortcut recording notices are English; the Hyprland config has a `capturador-no-anim` window rule so the panel disappears instantly before `grim` captures the desktop. Tests (`cargo test`, 1134 passed), `cargo check`
and `cargo build --release` were verified from source. The current release build is
installed at `~/.local/bin/capturador` (not backed up), with the matching
`~/.local/share/applications/com.capturador.Capturador.desktop` (`Exec` absolute) and
hicolor icon; the desktop entry is required so `xdg-desktop-portal` resolves the
`com.capturador.Capturador` app id during Wayland `GlobalShortcuts` registration.
Hyprland's `GlobalShortcuts` portal ignores the trigger sent by apps, so
`Ctrl+Print` → `session-toggle`, `Ctrl+Shift+Print` → `session-finish`, and
`Ctrl+Shift+S` → `save-batch` use explicit `hl.dsp.global` portal-id binds. `F12` and
`Print` both run the backed-up `~/.local/bin/capturador-capture` helper for region
capture, while `Shift+F12` and `Shift+Print` run it with `window` for active-window
capture (`--capture-window`, `5c10d01`). The region overlay dims the whole screen and
keeps the dragged selection clear with a border (`12ba07b`). Some desktop keyboards emit Print Screen for
the F12 key (the user's F12 key arrives as xkb keycode 107/`KEY_SYSRQ`), hence both
keys are bound. The helper invokes `~/.local/bin/capturador --background --capture` or
`--capture-window`: if Capturador is already running, Rune forwards the arguments
through single-instance and the running app starts region/window capture (`43ad6ba`);
if not, Capturador starts hidden and captures immediately. Background/panel-less
capture works, and launching Capturador normally while it is running hidden reopens
the panel. The saved `capture` preference is `f12`. If the region shortcut is changed
later in Capturador Settings, update the matching Hyprland bind or helper. A Capturador
process started before this build must be restarted to pick it up.

### Rio, Gram, OpenCode

- **Rio:** `.config/rio/config.toml` selects `rose-pine-moon.toml`, sets 0.7 window
  opacity, disables decorations, hides the single-tab strip, and uses 12px margins. The
  active Moon theme uses background `#201727`. `.rio/themes` is an older duplicate from
  the original machine and is not the active config.
- **Gram:** `.config/gram/settings.jsonc` selects built-in Rosé Pine Moon with
  `theme_overrides` making the window, editor, panels, title/status bars, tabs, toolbar,
  and terminal transparent (base `#232136bf`). No extra custom Gram theme files existed.
- **OpenCode:** `.config/opencode/cli.json` selects `rosepine-transparent`;
  `.config/opencode/themes/rosepine-transparent.json` makes the main background
  transparent (`"none"`) and uses Rosé Pine Moon surfaces, borders, and syntax colours.

---

## Install / restore

The full dependency list and step-by-step guide for rebuilding the whole desktop are
in **[INSTALL.md](INSTALL.md)**. An exact snapshot of explicit Arch packages is in
[`packages.txt`](packages.txt).

Quick outline:

1. Install the Arch packages, AUR apps (`zen-browser-bin`, `oh-my-posh-bin`), MacTahoe
   icons, Iosevka fonts, and Rust/Crabshell from `INSTALL.md` §1.
2. Run `./restore.sh` from this repository to merge `.config/`, `.local/`, `.rio/`,
   `Pictures/`, and the backed-up `Documents/Github/` sources into `$HOME`, rewriting
   `/home/miketeok/` paths for the current user and refreshing font/desktop/GTK caches.
3. Build/install the pushed forks (see `INSTALL.md` §3):
   - Capturador: clone `https://github.com/MikeTeok/capturador` (`12ba07b`), run
     `cargo build --release`, install to `~/.local/bin/capturador`.
   - Cajonera: clone `https://github.com/MikeTeok/cajonera` (`5cb6d58`), run
     `cargo build --release --locked -p cajonera`, then
     `./packaging/install.sh --no-default-file-manager` (or `--default-file-manager`).
4. Install the greeter with
   `bash Documents/Github/warm-moon-greeter/install.sh` (asks for sudo; keep tty2).
5. Enable Zen CSS (`toolkit.legacyUserProfileCustomizations.stylesheets = true`), restart
   the session/GTK apps, and verify with the commands in `INSTALL.md` §4.

`restore.sh` never uses sudo, builds nothing, and does not copy `.git/`, `README.md`,
`INSTALL.md`, `packages.txt`, or `restore.sh` itself.

## Intentionally not backed up

- Compiled binaries (`~/.local/bin/capturador`, `~/.local/bin/cajonera`,
  `~/.cargo/bin/crabshell`, greeter binaries) and all `target/` build directories.
  Build/install instructions are in `INSTALL.md`; fork sources are on GitHub.
- `.config/opencode/service.json` (contains a service password/token) and OpenCode
  runtime data under `.local/share/opencode`, `.local/state/opencode`, `.opencode/bin/`.
- Gram databases, logs, downloaded language servers, and extensions under
  `.local/share/gram`; only `.config/gram/settings.jsonc` is backed up.
- Capturador history/clipboard/cache data under `~/.local/share/Capturador/History` and
  `~/.local/share/Capturador/Clipboard` (preferences are backed up).
- Cajonera machine state under `~/.local/state/cajonera` (session, journal, recents,
  bookmarks) and its compiled binary; source is on GitHub and sparse overlay/patch is
  backed up.
- Greeter compiled binaries and installed system files under `/usr/local/bin` and
  `/etc/greetd` (source copies and installer live in `Documents/Github/warm-moon-greeter/`).
- External themes/fonts: MacTahoe icons under `.local/share/icons/MacTahoe*`, Iosevka
  Comfy/Iosevka Nerd Font TTFs, and system Noto CJK packages (only `Rubik-VF.ttf` is
  backed up).
- Browser profiles, caches, cookies, and Zen theme mods under `~/.config/zen`; only the
  custom CSS (`userChrome.css`, `userContent.css` + non-newtab `includes/`) is backed up.
  Enable `toolkit.legacyUserProfileCustomizations.stylesheets = true` in `about:config`.
- Shell history, dconf/pulse cookies, and other machine-local runtime state. System
  packages and `/etc/pam.d/*` are managed by packages, not this repo.

## Upstream references

- Hyprland: <https://github.com/hyprwm/Hyprland> (0.57.2 Lua config)
- Crabshell: <https://github.com/w0x7y/crabshell> (Warm Moon crate uses `crabshell 1.4.0`)
- Capturador fork: <https://github.com/MikeTeok/capturador>; upstream:
  <https://github.com/javicordero/capturador>
- Cajonera fork: <https://github.com/MikeTeok/cajonera>; upstream:
  <https://github.com/javicordero/cajonera>
- MacTahoe icons: <https://github.com/vinceliuice/MacTahoe-icon-theme>
- Hyprland keybind manager: <https://github.com/tidynest/hypr-keybind-manager>
- Rosé Pine Rio themes: <https://github.com/rose-pine/rio-terminal>
- Rio terminal: <https://github.com/raphamorim/rio>
- Gram editor: <https://gram-editor.com>
- Oh My Posh: <https://ohmyposh.dev>
