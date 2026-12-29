#!/usr/bin/env bash
# Install the Warm Moon Crabshell greeter and make greetd the login screen.
# Run as your normal user (asks for sudo). Keep tty2 (Ctrl+Alt+F2) available
# as a fallback terminal if the greeter has a problem.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CRABSHELL="${CRABSHELL:-$HOME/.cargo/bin/crabshell}"

echo "==> Building warm-moon-greeter (release)…"
(cd "$HERE" && cargo build --release --locked 2>/dev/null || cargo build --release)

echo "==> Installing packages: greetd, sway…"
sudo pacman -S --needed --noconfirm greetd sway

echo "==> Installing greeter binary to /usr/local/bin/warm-moon-greeter…"
sudo install -Dm755 "$HERE/target/release/warm-moon-greeter" /usr/local/bin/warm-moon-greeter
sudo install -Dm755 "$HERE/install/greeter-session" /usr/local/bin/warm-moon-greeter-session

echo "==> Writing /etc/greetd/sway-config and /etc/greetd/config.toml…"
sudo mkdir -p /etc/greetd
if [ -f /etc/greetd/config.toml ] && [ ! -f /etc/greetd/config.toml.bak ]; then
  sudo cp -a /etc/greetd/config.toml /etc/greetd/config.toml.bak
fi
sudo install -Dm644 "$HERE/install/sway-config" /etc/greetd/sway-config
sudo install -Dm644 "$HERE/install/greetd-config.toml" /etc/greetd/config.toml

echo "==> Setting up crabshell PAM (lock screen) and the shared wallpaper folder…"
sudo "$CRABSHELL" setup lock
sudo "$CRABSHELL" setup greeter

echo "==> Enabling greetd as the display manager…"
sudo systemctl enable greetd.service

cat <<'EOF'

Done. Reboot to see the Warm Moon login screen.
If login fails, switch to tty2 (Ctrl+Alt+F2), log in, and inspect:
  journalctl -u greetd -b
  cat /etc/greetd/config.toml
Restore the old greetd config with: sudo cp /etc/greetd/config.toml.bak /etc/greetd/config.toml
EOF
