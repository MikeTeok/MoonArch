#!/usr/bin/env bash
# Restore MoonArch user-level files into $HOME.
# The repo root mirrors $HOME; this script merges the backed-up trees into place.
# It does not use sudo, build anything, or touch service tokens/runtime data.
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
say() { printf '==> %s\n' "$*"; }

copy_tree() {
  local rel="$1"
  [ -d "$ROOT/$rel" ] || return 0
  say "$rel -> $HOME/$rel"
  mkdir -p "$HOME/$rel"
  cp -a "$ROOT/$rel/." "$HOME/$rel/"
}

# Home-mirrored files: repo-relative path == $HOME-relative path.
copy_tree .config
copy_tree .local
copy_tree .rio
copy_tree Pictures
copy_tree Documents/Github/warm-moon-greeter
copy_tree Documents/Github/crabshell
copy_tree Documents/Github/cajonera
copy_tree Documents/Github/capturador

# Keep the backed-up desktop entries/state usable under a different username.
for desktop in "$HOME"/.local/share/applications/*.desktop; do
  [ -f "$desktop" ] && sed -i "s#/home/miketeok/#${HOME}/#g" "$desktop"
done
for file in \
  "$HOME/.config/hypr/hyprland.lua" \
  "$HOME/.config/cajonera/config.toml" \
  "$HOME/.local/state/warm-moon/state.json"; do
  [ -f "$file" ] && sed -i "s#/home/miketeok/#${HOME}/#g" "$file"
done

# Match the original private permissions and refresh desktop/font caches.
[ -f "$HOME/.config/mimeapps.list" ] && chmod 600 "$HOME/.config/mimeapps.list"

if command -v fc-cache >/dev/null 2>&1; then
  say "Refreshing font cache"
  fc-cache -f "$HOME/.local/share/fonts" >/dev/null 2>&1 || true
fi

if command -v gsettings >/dev/null 2>&1; then
  say "Setting GTK and icon theme in gsettings"
  gsettings set org.gnome.desktop.interface gtk-theme 'WarmMoon' 2>/dev/null || true
  gsettings set org.gnome.desktop.interface color-scheme 'prefer-dark' 2>/dev/null || true
  gsettings set org.gnome.desktop.interface icon-theme 'MacTahoe-dark' 2>/dev/null || true
fi

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
fi

cat <<'EOF'

User-level restore complete.

Still do these separately (full guide: INSTALL.md):
  1. MacTahoe icons and Iosevka fonts (external; see INSTALL.md).
  2. Crabshell 1.4.0: cargo install crabshell --version 1.4.0
  3. Build/install the GitHub forks into ~/.local/bin:
       Capturador: https://github.com/MikeTeok/capturador (12ba07b)
       Cajonera:   https://github.com/MikeTeok/cajonera (5cb6d58)
     The sparse Documents/Github/{capturador,cajonera} overlays restored here are
     offline backups; replace them with fresh `git clone`s before building.
  4. Greeter: bash Documents/Github/warm-moon-greeter/install.sh (asks for sudo).
  5. Restart GTK apps and the desktop session so palette/theme changes reload.
See INSTALL.md and README.md for details.
EOF
