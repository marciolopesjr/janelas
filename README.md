# Janelas 🪟

**Janelas** is a fast, robust, and highly customizable tiling window manager for X11, written in 100% Rust. Inspired by the logic and tree-based management of i3wm, it brings the safety and performance of Rust to your desktop.

## ✨ Features

- **Dynamic Tiling**: Automatic recursive tiling with support for Horizontal and Vertical splits.
- **Arena-based Tree Model**: Robust window management that avoids memory issues and race conditions.
- **Quick-Term (Built-in)**: Instant access to a scratchpad terminal (optimized for Kitty) via a single shortcut.
- **Focus Management**: Visual focus with customizable borders and click-to-focus support.
- **Configurable**: Simple TOML-based configuration for shortcuts, colors, and behavior.
- **Lightweight**: Zero-cost abstractions and minimal resource usage.

## 🚀 Quick Start

### Prerequisites

- Rust (Cargo)
- X11 Server
- Kitty (optional, for Quick-Term feature)
- `libx11-dev` and `libxcb` development headers

### Installation

```bash
git clone https://github.com/marciolopes/janelas.git
cd janelas
cargo build --release
```

To run it, add `exec path/to/janelas` to your `.xinitrc`.

## ⚙️ Configuration

Janelas generates a default configuration at `janelas.toml` on the first run.

```toml
[appearance]
border_width = 2
color_focused = "4c7899"
color_unfocused = "333333"

[keyboard]
modifier = "Mod4"     # "Mod4" for Super/Windows, "Mod1" for Alt
terminal = "kitty"    # Your favorite terminal
```

## ⌨️ Default Shortcuts

| Shortcut | Action |
|----------|--------|
| `Mod + Enter` | Open Terminal |
| `Mod + F12` | Toggle Quick-Term (Kitty) |
| `Mod + Shift + Q` | Close Focused Window |
| `Mouse Click` | Focus Window |

## 🛠️ Development

### Testing

```bash
cargo test
```

### Architecture

Janelas uses a **Node-based Arena Tree**. Instead of complex pointers, every window, workspace, and monitor is a `NodeId` in a flat `Vec`, making the layout calculations fast and borrow-checker friendly.

## 📄 License

Distributed under the MIT License. See `LICENSE` for more information.

---
*Built with 🦀 and ❤️ for the Linux community.*
