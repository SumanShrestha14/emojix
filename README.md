# Emojix

A fast, keyboard-first emoji picker for **Omarchy Linux**, built as a native Omarchy Shell Plugin (`overlay`) with a **Rust** search & frecency engine and **QML/Quickshell** UI.

## Features (MVP)

- **Native Omarchy integration**: Follows your active Omarchy theme (`Commons.Color.menu.*`, `Style.*`), animations, and translations (`i18n/`).
- **Rust search engine (`emojix-core`)**: Zero-dependency Rust binary with 1,870 Unicode emojis, ranked multi-token + fuzzy subsequence matching, and persistent recent/frecency history (`~/.local/state/emojix/recent.tsv`).
- **Categories**: `All`, `Recent`, `Smileys`, `People`, `Animals`, `Food`, `Travel`, `Activities`, `Objects`, `Symbols`, and `Flags` (`Tab` / `Shift+Tab` or click).
- **Keyboard-first**:
  - Type anywhere to search
  - `Arrow keys`, `PageUp`/`PageDown`, `Home`/`End` to navigate
  - `Tab` / `Shift+Tab` to cycle categories
  - `Enter` to insert into the focused app (`wl-copy` + `wtype`) and close
  - `Ctrl+Enter` to copy to clipboard without pasting
  - `Esc` to clear search or close

## Installation

1. Install via Omarchy plugin CLI (once published to GitHub):
   ```bash
   omarchy plugin add https://github.com/suman/emojix.git --enable
   ```
   Or for local development, copy/clone this repo into `~/.config/omarchy/plugins/suman.emojix` and run:
   ```bash
   omarchy plugin enable suman.emojix
   ```

2. Bind `Super + .` in Hyprland:
   ```bash
   ~/.config/omarchy/plugins/suman.emojix/scripts/install-hypr-binding.sh
   ```

3. Build or fetch `emojix-core` (also runs automatically on first open):
   ```bash
   ~/.config/omarchy/plugins/suman.emojix/bin/emojix-ensure-bin
   ```

## Development

```bash
# Run Rust unit tests
cargo test --manifest-path core/Cargo.toml

# Validate Omarchy plugin manifest
omarchy plugin validate .

# Test the search engine CLI
cargo run --manifest-path core/Cargo.toml -- query fire
```
# emojix
