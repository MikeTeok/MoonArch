# Warm Moon (Aurora theme)

Rosé Pine Moon palette matching the Warm Moon Hyprland desktop.

- Base: `#232136`
- Panel: `#2a273f`
- Border: `#56526e`
- Text: `#e0def4`
- Muted: `#908caa`

The `theme.toml` colors are generated automatically from Warm Moon's live
palette and opacity by `aurora::sync_theme` in the Warm Moon shell. Palette,
theme preset and opacity changes in Warm Moon Settings are written to this
theme; Aurora's theme hot reload is enabled so it updates live when running.

`layout.toml` provides a library-only layout with transparent left and center
panels. Aurora's outer shell background shows through both, so the library
sidebar, main area, top bar, bottom bar and Friends pane use one consistent
background layer while foreground text stays opaque.
