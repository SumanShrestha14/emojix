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

1. Install from GitHub with the Omarchy plugin CLI:
   ```bash
   omarchy plugin add https://github.com/SumanShrestha14/emojix.git --enable
   ```
   For local development, clone this repo into `~/.config/omarchy/plugins/io.github.sumanshrestha.emojix` and run:
   ```bash
   omarchy plugin enable io.github.sumanshrestha.emojix
   ```

2. Bind `Super + .` in Hyprland:
   ```bash
   ~/.config/omarchy/plugins/io.github.sumanshrestha.emojix/scripts/install-hypr-binding.sh
   ```
   This appends the binding to `~/.config/hypr/bindings.lua` if it is not already present.

## Dependencies

- `wl-clipboard` (`wl-copy`) is required to copy or insert emojis; `wtype` is additionally required to insert them.
- Rust and Cargo are needed to build `emojix-core` on first use. `curl` and a SHA-256 utility (`sha256sum`, `shasum`, or `openssl`) are used only when a pinned GitHub release version and SHA-256 digest are configured in `bin/emojix-ensure-bin` (optional detached GPG signature verification uses `gpg`).

## Removal

Remove the plugin with:

```bash
omarchy plugin remove io.github.sumanshrestha.emojix
```

Then remove the `Emojix emoji picker` binding from `~/.config/hypr/bindings.lua`. To also delete the emoji history, remove `~/.local/state/emojix/recent.tsv`.

## Development

```bash
# Run Rust unit tests
cargo test --manifest-path core/Cargo.toml

# Validate Omarchy plugin manifest
omarchy plugin validate .

# Test the search engine CLI
cargo run --manifest-path core/Cargo.toml -- query fire
```
