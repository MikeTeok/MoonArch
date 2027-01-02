# MoonArch

Backup of my Warm Moon Hyprland desktop on Arch Linux: a Rosé Pine Moon palette
shared across Hyprland, the Warm Moon (Crabshell) shell, GTK apps, the login
greeter, terminal, editor, and CLI.

**The repo root mirrors `$HOME`.** For example, `.config/hypr/hyprland.lua`
belongs at `~/.config/hypr/hyprland.lua`, and `Documents/Github/...` belongs at
`~/Documents/Github/...`. Repo-only files are `README.md`, `INSTALL.md`,
`packages.txt`, `restore.sh`, `.gitignore`, and `.git/`.

Snapshot: **2027-01-01** — Arch Linux, Hyprland 0.57.2, Crabshell 1.4.0, Rio 0.6.0,
Gram 3.8.1, greetd 0.10.3.

## What's included

| Path | Contents |
| --- | --- |
| `.config/hypr/hyprland.lua` | Hyprland Lua config: theme, blur, borders, animations, autostart, workspace and capture bindings |
| `.config/crabshell/`, `Documents/Github/crabshell/desktops/warm-moon/` | Warm Moon shell crate (installed copy and matching working copy), including notification popups with corner selection and Settings preview |
| `.local/state/warm-moon/state.json` | Saved palette, opacity 60, icon theme, pins, bar/dock settings, notification corner, wallpaper |
| `.config/rio/`, `.config/gram/`, `.config/opencode/` | Terminal, editor, and OpenCode configs/themes |
| `.config/steaminrust/themes/warm-moon/` | Aurora Steam client theme auto-synced from Warm Moon palette/opacity (Rosé Pine Moon) |
| `.config/gtk-3.0/`, `.config/gtk-4.0/`, `.local/share/themes/WarmMoon/` | GTK settings and generated file-picker theme |
| `.config/fish/`, `.config/oh-my-posh/` | Fish shell and prompt config |
| `.local/share/applications/`, `.local/share/icons/hicolor/` | Desktop entries and custom `moonarch-*` icons |
| `.local/bin/capturador-capture` | Hyprland screenshot helper for region/active-window capture |
| `Documents/Github/warm-moon-greeter/` | Full login greeter source, assets, and installer |
| `Documents/Github/cajonera/`, `Documents/Github/capturador/` | Sparse fork overlays plus `warm-moon.patch`; full forks are on GitHub |
| `Pictures/pink-clouds.jpg` | Shared desktop, lock-screen, and greeter wallpaper |

Custom app forks: [Cajonera](https://github.com/MikeTeok/cajonera) and
[Capturador](https://github.com/MikeTeok/capturador). Build details and sparse
overlay notes are in **[INSTALL.md](INSTALL.md)**.

## Restore / install

See **[INSTALL.md](INSTALL.md)** for the complete package list and step-by-step
whole-desktop setup. [`packages.txt`](packages.txt) records the explicit Arch
packages from this machine.

Quick outline:

1. Install packages and dependencies from `INSTALL.md` §1.
2. Run `./restore.sh` to merge `.config/`, `.local/`, `.rio/`, `Pictures/`, and the
   backed-up `Documents/Github/` sources into `$HOME`, rewriting `/home/miketeok/`
   paths for the current user.
3. Build/install the custom apps and login greeter from `INSTALL.md` §3.
4. Restart the session and complete the checks in `INSTALL.md` §4.

`restore.sh` never uses sudo, builds nothing, and does not copy repo metadata or
excluded files.

## Intentionally not backed up

- Compiled binaries and `target/` build directories (including Aurora under
  `~/.local/share/aurora/`).
- Caches, browser profiles, app databases/logs, shell history, and machine-local state.
- Secrets and tokens such as `.config/opencode/service.json`.
- External icon/font/cursor packages (MacTahoe, BreezeX-RosePineDawn-Linux cursors,
  Iosevka, Noto CJK) and system files under `/etc` and `/usr/local`; the greeter
  installer recreates its system files.

## Hyprland tips

- Workspaces are fixed numbered slots: `Super + 1..9, 0` focuses workspaces 1–10,
  and `Super + Shift + 1..9, 0` moves the focused window there.
- `Super + Shift + Right/Left` move a window with `r+1`/`r-1` across numbered
  workspaces, including empty slots. `N+1` is not a workspace selector.
- Empty non-persistent workspaces disappear when left; check actual names with
  `hyprctl workspaces -j`.
