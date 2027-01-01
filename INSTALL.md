# Installing the MoonArch / Warm Moon desktop from scratch

This guide rebuilds the Arch Linux + Hyprland + Warm Moon desktop recorded in this
repository. The repository root mirrors `$HOME`; `restore.sh` copies the user-level
files and the sources that are not available as packages. Binaries, build directories,
browser profiles, tokens, and generated caches are intentionally not in MoonArch.

Snapshot: **2027-01-01** — Hyprland 0.57.2, Crabshell 1.4.0, Rio 0.6.0, Gram 3.8.1,
greetd 0.10.3, Capturador fork `12ba07b`, Cajonera fork `5cb6d58` (v0.7.2 base).

## 1. Dependencies

### 1.1 Arch packages

Install an AUR helper if you do not already have one (`paru-bin` or `yay-bin` from the
AUR), then install the desktop/build dependencies:

```bash
sudo pacman -S --needed base-devel git rustup pkgconf openssl \
  hyprland xdg-desktop-portal xdg-desktop-portal-hyprland xdg-desktop-portal-gtk \
  hyprpolkitagent polkit hypr-keybind-manager \
  sway greetd fish rio gram gtk3 gtk4 \
  pipewire pipewire-alsa pipewire-jack pipewire-pulse wireplumber \
  gstreamer gst-plugins-base gst-plugin-pipewire \
  grim slurp \
  fontconfig noto-fonts noto-fonts-cjk noto-fonts-emoji \
  networkmanager bluez bluez-utils \
  mesa vulkan-radeon \
  wayland libxkbcommon libx11 libxcb libxcursor libxi libxrandr

# Optional input method (present on archmoon; Hyprland starts fcitx5)
sudo pacman -S --needed fcitx5 fcitx5-gtk fcitx5-qt fcitx5-configtool \
  fcitx5-chinese-addons fcitx5-hangul

# Optional media keys referenced by hyprland.lua (not installed on archmoon at snapshot)
sudo pacman -S --needed brightnessctl playerctl
```

Notes:

- `vulkan-radeon` is for the AMD GPU on `archmoon`; use the matching Vulkan driver for
  your hardware (`vulkan-intel`, `nvidia-utils`, etc.). A working Vulkan driver is
  required by the Rune apps (Crabshell, Capturador, Cajonera).
- `hyprland` provides `Hyprland`, `hyprctl`, `hyprland`, and `start-hyprland`.
  `hyprpm` is an optional package for Hyprland plugins; `hyprland.lua` calls
  `hyprpm reload -n`, and the optional hyprbars block is only active if that plugin is
  installed. The desktop works without it.
- `hypr-keybind-manager` 1.4.3 is from <https://github.com/tidynest/hypr-keybind-manager>
  (AUR/local package on archmoon). It is optional unless you use its keybind manager.
- `grim` and `slurp` are used by Capturador's Hyprland-native region/window capture and
  by portal region selection. `gst-plugin-pipewire` + `gst-plugins-base` are needed for
  GStreamer-backed capture paths.
- For an AUR helper, see `paru` / `yay` upstream; archmoon had both `paru-bin` and
  `yay-bin`.

### 1.2 AUR / external applications

```bash
paru -S --needed zen-browser-bin oh-my-posh-bin
# or: yay -S --needed zen-browser-bin oh-my-posh-bin
```

- **MacTahoe icon theme** (not backed up): from
  <https://github.com/vinceliuice/MacTahoe-icon-theme>:
  ```bash
  git clone https://github.com/vinceliuice/MacTahoe-icon-theme.git \
    ~/Documents/Github/MacTahoe-icon-theme
  cd ~/Documents/Github/MacTahoe-icon-theme && ./install.sh
  ```
  The backup selects `MacTahoe-dark` in GTK/settings.
- **Cursor theme** (not backed up): the backup selects
  `BreezeX-RosePineDawn-Linux` at size 30. Install that theme into
  `~/.local/share/icons/BreezeX-RosePineDawn-Linux/` (it must contain a `cursors/`
  folder); Warm Moon Settings → Cursor can then select it. Other installed cursor
  themes appear in the same list.
- **Aurora Steam client** (theme/desktop files backed up, app binary not backed up):
  download `Aurora-Linux-x86_64.tar.gz` from
  <https://github.com/mollie2999/Aurora/releases/latest>, extract it to
  `~/.local/share/aurora/`, and optionally symlink
  `~/.local/bin/aurora -> ~/.local/share/aurora/aurora`. The backed-up desktop
  entry/icon are restored by `restore.sh`; the executable path matches this layout.
  The Warm Moon theme is restored under `.config/steaminrust/themes/warm-moon/`.
  Warm Moon automatically writes its live palette and opacity to that theme and
  keeps Aurora on **Warm Moon** with theme hot reload enabled, so palette/theme
  changes in Warm Moon Settings propagate to Aurora without manual selection.
- **Fonts:** `Rubik-VF.ttf` is backed up in `.local/share/fonts/`. The Rio config also
  uses **Iosevka Comfy Wide Fixed** and **Iosevka Nerd Font** (not backed up because
  they are large TTFs). Install them into `~/.local/share/fonts/` (upstream Iosevka /
  Iosevka Comfy releases), then run `fc-cache -f`.
- **OpenCode:** install upstream; MoonArch backs up its config and transparent theme
  only (never `service.json`).
- **Gram:** package `gram` from the Arch repos; only `settings.jsonc` is customized.
- **Zen Browser:** `zen-browser-bin`; only the CSS under the backed-up profile chrome
  directory is customized (profile data is not backed up).
- **Oh My Posh** needs the prompt in `.config/oh-my-posh/easy-term.omp.json` and a
  Nerd Font fallback for glyphs.

### 1.3 Rust components

```bash
rustup default stable
# Rust 1.101 is installed on archmoon. Capturador pins `stable`; Cajonera requires
# Rust >= 1.100 (rustup reads its rust-toolchain.toml and installs the pinned channel).
rustup component add rustfmt clippy
```

- **Crabshell 1.4.0** (provides `~/.cargo/bin/crabshell`, used by Hyprland and the
  greeter):
  ```bash
  cargo install crabshell --version 1.4.0
  ```
- **Capturador fork:** <https://github.com/MikeTeok/capturador> (proper fork of
  `javicordero/capturador`; current commit `12ba07b`).
- **Cajonera fork:** <https://github.com/MikeTeok/cajonera> (proper fork of
  `javicordero/cajonera`; current commit `5cb6d58`, based on upstream v0.7.2
  `ece9c57`).
- **Warm Moon greeter:** complete source is in
  `Documents/Github/warm-moon-greeter/` in this repository; it depends on
  `crabshell = "1.4.0"`.

The exact explicit package snapshot from archmoon is in [`packages.txt`](packages.txt).

## 2. Restore the user configuration

From a copy of this repository:

```bash
cd ~/Documents/Github/MoonArch
./restore.sh
```

`restore.sh`:

- copies `.config/`, `.local/`, `.rio/`, `Pictures/` into `$HOME`;
- copies the backed-up sources under `Documents/Github/` (`warm-moon-greeter`,
  `crabshell/desktops/warm-moon`, and the sparse `cajonera` and `capturador`
  overlays);
- rewrites `/home/miketeok/` paths to the current `$HOME` in the restored Hyprland
  config, desktop entries, Cajonera config, and Warm Moon state;
- refreshes font/desktop caches and sets GTK/icon gsettings where available;
- does **not** use sudo, install packages, or build binaries.

If you prefer doing it manually, copy the same directories as shown at the bottom of
`restore.sh` (preserve relative paths).

## 3. Build and install the custom apps

The restored `Documents/Github/cajonera` and `Documents/Github/capturador` directories
are sparse overlays kept as offline backups. The complete, pushed forks live on GitHub;
for installation, clone them fresh (remove the sparse overlay first so `git clone` has
an empty destination):

### 3.1 Capturador (fork `12ba07b`)

```bash
rm -rf ~/Documents/Github/capturador
git clone https://github.com/MikeTeok/capturador.git ~/Documents/Github/capturador
cd ~/Documents/Github/capturador
cargo test
cargo build --release
install -Dm755 target/release/capturador ~/.local/bin/capturador
```

Then ensure the user metadata restored by `restore.sh` is present (it is already in
MoonArch):

- `~/.local/bin/capturador-capture` — executable helper used by Hyprland F12/Print
  (region capture) and Shift+F12/Shift+Print (active-window capture);
- `~/.local/share/applications/com.capturador.Capturador.desktop` — **required** so
  xdg-desktop-portal resolves the `com.capturador.Capturador` app id for
  GlobalShortcuts; its `Exec` points at `~/.local/bin/capturador` (restore.sh rewrites
  the original username);
- `~/.local/share/icons/hicolor/scalable/apps/capturador.svg`;
- `~/.local/share/Capturador/preferences.json` (theme `system`, capture `f12`, etc.).

Restart any running Capturador after replacing the binary. In Hyprland:
`F12`/`Print` captures a region (dimmed selector with clear dragged area),
`Shift+F12`/`Shift+Print` captures the active window. Some keyboards send Print Screen
for F12, so both keys are bound in `hyprland.lua`.

### 3.2 Cajonera (fork `5cb6d58`)

```bash
rm -rf ~/Documents/Github/cajonera
git clone https://github.com/MikeTeok/cajonera.git ~/Documents/Github/cajonera
cd ~/Documents/Github/cajonera
cargo build --release --locked -p cajonera
./packaging/install.sh --no-default-file-manager
# or: ./packaging/install.sh --default-file-manager
```

The installer puts the binary at `~/.local/bin/cajonera`, writes its desktop entry and
hicolor icons. MoonArch additionally overrides the desktop entry's `Icon=moonarch-cajonera`,
provides the custom `moonarch-*` icons, and sets `.config/cajonera/config.toml`
(`theme = "warm_moon"`, `opacity = 60`, `session_restore = "home"`,
`navigation.terminal = "rio --working-dir %d"`, `show_hidden = true`). If the installer
overwrote the entry or config, re-run `./restore.sh` from MoonArch (or copy those files
from the repository). Restart a running Cajonera to load the new binary.

Optional: `Super+E` opens Cajonera via the desktop entry/binary path configured in
`hyprland.lua`; `~/.config/mimeapps.list` is already backed up.

### 3.3 Warm Moon greeter (asks for sudo)

Keep **tty2** (Ctrl+Alt+F2) available as a fallback before replacing the display
manager. Ensure `crabshell` (1.4.0) is installed in `~/.cargo/bin` and `greetd`/`sway`
are installed (the installer also tries `sudo pacman -S --needed greetd sway`):

```bash
bash ~/Documents/Github/MoonArch/Documents/Github/warm-moon-greeter/install.sh
```

It builds the release greeter, installs `/usr/local/bin/warm-moon-greeter` and
`warm-moon-greeter-session`, writes `/etc/greetd/config.toml` and
`/etc/greetd/sway-config` (source copies in `warm-moon-greeter/install/`), runs
`crabshell setup lock` and `crabshell setup greeter`, and enables
`greetd.service`. Those `/etc` files are not under `$HOME` and are installed only by
the script.

The greeter's console preparation only changes palette entry 0 (background) to
`#232136`; the standard console foreground/colour entries remain intact, so
`Ctrl+Alt+F2` through `Ctrl+Alt+F6` show normal, readable getty prompts. `Ctrl+Alt+F1`
returns to the greeter on tty1. (The kernel console palette is global across VTs, so
setting every entry to `#232136` made the other TTYs appear completely blank.)
The session wrapper sends sway/greeter stdout/stderr to the journal (tag
`warm-moon-greeter`) and clears tty1 again after sway exits, so no console log text
flashes between the greeter and Hyprland.

## 4. Finish desktop integration

1. **GTK theme / icons:** after installing MacTahoe, run `restore.sh` again or:
   ```bash
   gsettings set org.gnome.desktop.interface gtk-theme 'WarmMoon'
   gsettings set org.gnome.desktop.interface color-scheme 'prefer-dark'
   gsettings set org.gnome.desktop.interface icon-theme 'MacTahoe-dark'
   ```
2. **Fish shell:** `chsh -s /usr/bin/fish` if desired; Fish config/theme and Oh My Posh
   prompt are in MoonArch.
3. **Zen Browser CSS:** `restore.sh` copies the `chrome/` CSS into the recorded profile
   path. If your Zen profile directory name differs, copy
   `.config/zen/w5ve9ds7.Default (release)/chrome/` into your actual profile's `chrome/`
   directory, then set `toolkit.legacyUserProfileCustomizations.stylesheets = true` in
   `about:config` and restart Zen. Browser profile data is not backed up.
4. **Input method:** `hyprland.lua` starts `fcitx5 -d` and sets `XMODIFIERS`,
   `GTK_IM_MODULE`, `QT_IM_MODULE`, and `SDL_IM_MODULE`; the fcitx5 packages are optional
   if you do not need CJK input.
5. **Services (optional):**
   ```bash
   sudo systemctl enable --now NetworkManager
   sudo systemctl enable --now bluetooth
   sudo systemctl enable greetd    # done by the greeter installer
   ```
6. **Session/Hyprland:** log out and back in (or reboot) after restoring
   `hyprland.lua` and installing the greeter; running GTK apps must be restarted to load
   regenerated WarmMoon CSS. Check:
   ```bash
   hyprctl configerrors
   hyprctl binds -j | grep -E 'F12|Print'
   test -x ~/.local/bin/capturador ~/.local/bin/cajonera ~/.local/bin/capturador-capture
   test -f ~/.local/share/applications/com.capturador.Capturador.desktop
   ~/.cargo/bin/crabshell --version
   ```

## 5. Updating and deleting local clones

Both custom apps are pushed to public forks:

- Capturador: <https://github.com/MikeTeok/capturador> (`main` = `12ba07b`)
- Cajonera: <https://github.com/MikeTeok/cajonera> (`main` = `5cb6d58`)

You can safely delete `~/Documents/Github/capturador` and
`~/Documents/Github/cajonera` after verifying `git status` is clean and the commits are
pushed: the installed binaries live in `~/.local/bin` and remain usable, and MoonArch
contains sparse overlays/patches as backups plus the full greeter and Warm Moon shell
source. To rebuild later, clone the fork URLs above and follow section 3 again. Local
`target/` trees and installed binaries are never in MoonArch.
