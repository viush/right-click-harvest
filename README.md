# Right-Click Harvest (Horizon Rust Mod)

A native Rust mod for **Horizon** (`horizon-rust/horizon`) that lets players right-click mature crops to harvest their drops and automatically replant them at `age=0`.

- **Author:** Viush (Mod manifest author: `NotViush`)
- **Mod ID:** `right_click_harvest`
- **Version:** `0.1.0`
- **License:** MIT
- **Target Game / Horizon SDK:** Minecraft `26.3` / Horizon commit `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` (Nightly `2026-11-22`)

## Features
- **One-click harvest & replant:** Right-click any mature supported crop with your main hand (empty or holding a tool) to harvest its vanilla loot-table drops (including Fortune/tool modifiers) and reset the crop to `age=0`.
- **Automatic seed consumption:** Consumes 1 seed/crop item from the rolled drops to replant, spawning the remaining drops as item entities.
- **Preserves block properties:** Extra block state properties (such as `facing` on cocoa beans) are preserved when replanting.

## Supported Crops
| Crop Block | Mature `age` | Replant Seed Item |
|---|---|---|
| `minecraft:wheat` | `7` | `minecraft:wheat_seeds` |
| `minecraft:carrots` | `7` | `minecraft:carrot` |
| `minecraft:potatoes` | `7` | `minecraft:potato` |
| `minecraft:beetroots` | `3` | `minecraft:beetroot_seeds` |
| `minecraft:nether_wart` | `3` | `minecraft:nether_wart` |
| `minecraft:cocoa` | `2` | `minecraft:cocoa_beans` |

## Installation (Easy Horizon / Horizon Launcher)
1. Download or use the packaged `right-click-harvest-0.1.0.hmod` file.
2. Place it in your Horizon instance's `horizon-native-mods/` folder.
3. Open **Easy Horizon** (or Horizon Launcher), turn **Right-Click Harvest** **On**, and click **Build** (using the `Nov 22` / `f1bb66f` Horizon build).

## Project Structure
```text
right_click_harvest/
├── horizon-mod.toml                  # Native mod manifest & Horizon SDK pin
├── Cargo.toml                        # Rust crate manifest (horizon-mod-api)
├── README.md                         # Documentation & GitHub release info
├── LICENSE                           # MIT License (Viush)
├── .gitignore
├── right-click-harvest-0.1.0.hmod    # Ready-to-install Horizon native mod archive
└── src/
    ├── lib.rs                        # Hooks::right_click_block server integration
    └── crops.rs                      # Crop metadata, state parser, replant & unit tests
```

## Running Unit Tests
```sh
rustc --test --edition 2024 src/crops.rs -o crops_test
./crops_test
```
