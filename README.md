# MoonArch

A **dotfiles-style backup** of the Warm Moon Hyprland desktop on Arch Linux: a Rosé Pine
Moon palette shared across Hyprland, Warm Moon (Crabshell), the GTK file picker,
Cajonera, the login greeter, terminal, editor, and CLI.

**The repo root mirrors `$HOME`.** A file at `.config/hypr/hyprland.lua` in this repo
belongs at `~/.config/hypr/hyprland.lua`; `.local/share/themes/...` belongs under
`~/.local/share/themes/...`; `Documents/Github/...` belongs under
`~/Documents/Github/...`, and so on. The only non-home files are repo metadata:
`README.md`, `restore.sh`, `.gitignore`, and `.git/`.

Snapshot date: **2026-12-29**
Host: Arch Linux (`archmoon`), Hyprland 0.57.2, Crabshell 1.4.0, Rio 0.5.32, Gram 3.8.1,
greetd 0.10.3, Cajonera `d85dc78` (`v0.7.1-13-gd85dc78`).

Build outputs, binaries, caches, browser data, tokens, and generated databases are
intentionally excluded.

---

## Layout (`repo path` = `$HOME-relative path`)

| Repo path | What it is |
| --- | --- |
| `.config/hypr/hyprland.lua` | Hyprland Lua config: Rosé Pine Moon colours, blur, borders, animations, hyprbars, autostart, workspace keybindings |
| `.config/crabshell/` | Installed Warm Moon shell crate (`Cargo.toml`, `Cargo.lock`, `src/` incl. fonts) |
| `Documents/Github/crabshell/desktops/warm-moon/` | Working repo copy of the Warm Moon crate (matches `.config/crabshell`) |
| `.local/state/warm-moon/state.json` | Saved palette, opacity 60, icon theme, pins, bar/dock preferences, wallpaper |
| `.local/share/applications/wallpaper-picker.desktop` | Wallpaper picker launcher |
| `.local/share/themes/WarmMoon/gtk-3.0/gtk.css` | Generated GTK 3 file-picker theme snapshot |
| `.config/gtk-3.0/settings.ini` | GTK 3 theme, font, dark preference, icon theme |
| `.config/gtk-4.0/settings.ini` | GTK 4 font, dark preference, icon theme |
| `.local/share/fonts/Rubik-VF.ttf` | Rubik variable font used by Warm Moon and GTK |
| `.config/rio/config.toml`, `.config/rio/themes/` | Active Rio config and Rosé Pine themes |
| `.rio/themes/` | Older duplicate Rio theme copy present on the original machine (not active) |
| `.config/gram/settings.jsonc` | Gram font sizes and Rosé Pine Moon transparency overrides |
| `.config/opencode/cli.json` | OpenCode theme selection and UI settings |
| `.config/opencode/themes/rosepine-transparent.json` | Custom transparent Rosé Pine theme |
| `.config/cajonera/config.toml` | `theme = "warm_moon"`, `opacity = 60` |
| `.local/share/applications/cajonera.desktop` | Installed desktop entry (absolute Exec path) |
| `.local/share/icons/hicolor/` | Installed Cajonera PNG/SVG icons |
| `Documents/Github/cajonera/` | Cajonera **overlay only**: all modified/new source files + `warm-moon.patch` |
| `Documents/Github/capturador/` | Capturador **fork overlay only**: all modified/new source files + `warm-moon.patch` |
| `Documents/Github/warm-moon-greeter/` | Complete greeter source, assets, installer, and `install/` configs |
| `.config/fish/config.fish`, `.config/fish/themes/Rosé Pine Moon.theme` | Fish startup and palette |
| `.config/oh-my-posh/easy-term.omp.json` | Rosé Pine Moon Oh My Posh prompt |
| `.config/mimeapps.list` | Default apps (Zen browser for web) |
| `.config/zen/w5ve9ds7.Default (release)/chrome/` | Zen CSS only: `userChrome.css`, `userContent.css` and non-newtab `includes/` (requires `toolkit.legacyUserProfileCustomizations.stylesheets = true`; profile data excluded) |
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

Upstream baseline: `https://github.com/javicordero/cajonera.git` at commit
`d85dc789acb16721b0f1315db6eb6da41a6094c3` (`v0.7.1-13-gd85dc78`).

`Documents/Github/cajonera/` is not a full Cajonera checkout. It contains only the files
we changed/added at their real paths plus `warm-moon.patch` (tracked-file diff):

- `crates/cajonera-core/src/config/schema.rs` and `crates/cajonera/src/...`
- `crates/cajonera/src/warm_moon.rs` (new file; excluded from `warm-moon.patch`)
- `locales/*.json` and `docs/*.md`

The `warm_moon` appearance theme reads
`~/.local/state/warm-moon/state.json` (`warm-moon preferences.palette` and
`warm-moon preferences.opacity`) and polls it so palette and background-opacity edits
in Warm Moon Settings reach Cajonera live. Warm Moon's eleven roles are mapped to
Cajonera's semantic tokens; its opacity is clamped to Cajonera's 40–100 range and
mirrored read-only in Cajonera's Settings, with config `opacity` as fallback when the
state file has no number. `.config/cajonera/config.toml` selects
`theme = "warm_moon"`, `opacity = 60`, and
`navigation.terminal = "rio --working-dir %d"` (Cajonera's auto-detection doesn't
include Rio and this build's Settings window doesn't expose the terminal field).
The active tab and its curved feet stay solid (`p.bg`) even when window opacity is
below 100, so the overlapping tab shapes don't stack translucent alpha. Tab
activation uses Rune's instant changes and `Spring::NONE`, so the rounded body,
square-bottom mask and feet swap together instead of springing or fading as separate
shapes. The menu surface suppresses Rune's default focus ring because individual menu
rows draw their own focus; this keeps a sharp blue ring from showing through the
transparent corners of native popup menus.

### Capturador

Fork: `https://github.com/MikeTeok/capturador` (proper fork of
`https://github.com/javicordero/capturador`, default branch `main`, `origin` = fork,
`upstream` = upstream). The fork adds Warm Moon synchronization and English UI fixes on
top of upstream commit `5cbf06d`, in commits `7775119`, `481da6b`, `acc2ca6`, `415c2d9`, `ac88f70`, `cb7840d`, `43ad6ba`, `5c10d01` and `12ba07b`.

`Documents/Github/capturador/` is not a full checkout; it contains only the files
changed/added at their real paths plus `warm-moon.patch` (tracked-file diff; the new
`src/warm_moon.rs` is included in the overlay and excluded from the patch).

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
capture (`--capture-window`, `5c10d01`). Some desktop keyboards emit Print Screen for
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

## Restore

> `restore.sh` merges the backed-up trees into `$HOME` and overwrites files with the same
> paths. It does not delete unrelated files, use `sudo`, build binaries, or replace
> tokens. Commit or back up anything you want to keep first.

### 1. Install prerequisites

Approximate package/tool set used by the setup:

```bash
sudo pacman -S --needed hyprland rio gram greetd sway fish gtk3 \
  xdg-desktop-portal xdg-desktop-portal-hyprland hyprpolkitagent fontconfig
```

Install separately if missing (some are AUR packages on Arch):

- **Oh My Posh / Zen browser:** `oh-my-posh-bin` and `zen-browser-bin` (e.g. via
  `paru -S oh-my-posh-bin zen-browser-bin`), or install them upstream.
- **MacTahoe icon theme:** `cd ~/Documents/Github/MacTahoe-icon-theme && ./install.sh`
  (the upstream checkout installs `MacTahoe`, `MacTahoe-light`, and `MacTahoe-dark`; this
  backup selects `MacTahoe-dark`).
- **Crabshell 1.4.0:** `cargo install crabshell --version 1.4.0` (binary expected at
  `~/.cargo/bin/crabshell`).
- **Cajonera:** build from source as shown below.
- **OpenCode:** install it from your preferred upstream method; only its config/theme
  are backed up here.
- **Oh My Posh** also needs Nerd Font glyphs in the terminal font for the prompt.

### 2. Merge the home-mirrored files into `$HOME`

```bash
cd ~/Documents/Github/MoonArch
./restore.sh
```

This copies `.config/`, `.local/`, `.rio/`, `Pictures/`, and the three backed-up
`Documents/Github/` folders (`warm-moon-greeter`, `crabshell/desktops/warm-moon`,
`cajonera` overlay) into their matching locations under `$HOME`, refreshes the font
cache, sets GTK/icon gsettings when available, and updates the desktop database. It
never copies `README.md`, `restore.sh`, `.gitignore`, or `.git/`.

### 3. Finish the pieces that need building or root

**Cajonera** (user-level build/install; upstream installer may use `sudo` for system
paths depending on flags — check its output):

```bash
git clone https://github.com/javicordero/cajonera.git ~/Documents/Github/cajonera
cd ~/Documents/Github/cajonera
git checkout d85dc789acb16721b0f1315db6eb6da41a6094c3
git apply ~/Documents/Github/MoonArch/Documents/Github/cajonera/warm-moon.patch
cp -a ~/Documents/Github/MoonArch/Documents/Github/cajonera/. .
./packaging/install.sh
```

Then re-run `./restore.sh` from MoonArch (or copy `.config/cajonera/config.toml`,
`.local/share/applications/cajonera.desktop`, and the hicolor icons) if the upstream
installer overwrote the desktop entry or config. The desktop entry contains
`/home/miketeok/.local/bin/cajonera`; `restore.sh` rewrites `/home/miketeok/` to your
`$HOME`, so adjust further if your install location differs.

**Warm Moon greeter** (asks for `sudo`; keep tty2 available as a fallback):

```bash
bash ~/Documents/Github/MoonArch/Documents/Github/warm-moon-greeter/install.sh
```

It builds the release binary, installs `/usr/local/bin/warm-moon-greeter` and
`/usr/local/bin/warm-moon-greeter-session`, writes `/etc/greetd/config.toml` and
`/etc/greetd/sway-config` from `install/`, runs `crabshell setup lock` and
`crabshell setup greeter`, and enables `greetd.service`. Those two `/etc/greetd` files
and the session wrapper are not under `$HOME`, so their source copies live in
`Documents/Github/warm-moon-greeter/install/` and are installed by `install.sh`.

**Warm Moon shell:** Hyprland's `hyprland.start` hook launches
`~/.cargo/bin/crabshell run`; Crabshell builds and runs `~/.config/crabshell` (Warm Moon)
and reloads it when source changes. On a fresh install, log into a TTY and run
`~/.cargo/bin/crabshell run` or start Hyprland after placing the files.

**Restore manually instead of using `restore.sh`:**

```bash
cd ~/Documents/Github/MoonArch
cp -a .config .local .rio Pictures ~/
mkdir -p ~/Documents/Github/crabshell/desktops ~/Documents/Github/cajonera
cp -a Documents/Github/warm-moon-greeter ~/Documents/Github/
cp -a Documents/Github/crabshell/desktops/warm-moon ~/Documents/Github/crabshell/desktops/
cp -a Documents/Github/cajonera/. ~/Documents/Github/cajonera/
```

**Shell:** set Fish as login shell if desired (`chsh -s /usr/bin/fish`), install the Nerd
Font used in Rio if needed, and restart the session/apps. Run `hyprctl reload` (or log
out and back in) after restoring `hyprland.lua`. Existing GTK apps (including browsers)
must be restarted to reload the regenerated WarmMoon theme. `state.json` contains
`/home/miketeok/...` absolute paths; `restore.sh` rewrites them to your `$HOME`.

---

## Intentionally not backed up

- `.config/opencode/service.json` (contains a service password/token) and OpenCode
  runtime data under `.local/share/opencode`, `.local/state/opencode`, `.opencode/bin/`.
- Gram databases, logs, downloaded language servers, and extensions under
  `.local/share/gram`; only `.config/gram/settings.jsonc` is custom.
- Cajonera/greeter compiled binaries (`~/.local/bin/cajonera`) and `target/` build
  directories (source and installer are included).
- Browser profiles/caches (Zen), shell history, dconf/pulse cookies, and other
  machine-local state. Only the Zen CSS (`userChrome.css`, `userContent.css` + `includes/`) is
  backed up; enable `toolkit.legacyUserProfileCustomizations.stylesheets` in `about:config`
  and restart Zen after restoring.
- MacTahoe icon theme files under `.local/share/icons/MacTahoe*` (install from upstream).
- System-owned package files and `/etc/pam.d/*`.

## Upstream references

- Crabshell: <https://github.com/w0x7y/crabshell> (Warm Moon crate uses `crabshell 1.4.0`)
- Cajonera: <https://github.com/javicordero/cajonera> (`d85dc78`)
- MacTahoe icons: <https://github.com/vinceliuice/MacTahoe-icon-theme>
- Rosé Pine Rio themes: <https://github.com/rose-pine/rio-terminal>
- Rio terminal: <https://github.com/raphamorim/rio>
- Gram editor: <https://gram-editor.com>
