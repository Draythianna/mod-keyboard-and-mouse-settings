# Keyboard and Mouse Settings

Native keyboard-and-mouse controls for GTA VI, with mouse look you can tune. Keys and mouse buttons are mapped to the game's own actions, so WASD, the mouse and the scroll wheel work like a PC game. On-screen button prompts show your keys instead of Xbox buttons.

A fork of the VIper [`kbm`](https://github.com/viper-community/viper/tree/main/mods/examples/kbm) mod, maintained by [@Draythianna](https://github.com/Draythianna). Install it from the mod store in the [VIper](https://github.com/viper-community/viper) launcher.

## Features

- **Native controls**: keys and mouse buttons drive the game's own actions (attack, aim, jump, weapon wheel, radio wheel and so on). WASD moves, and driving uses its own mapping. A real Xbox or DualSense controller keeps working, and the prompts switch back to controller buttons when you use one.
- **Three layouts**: `default`, `classic` and `left-handed`, plus a rebind for any single action.
- **Mouse look**: the mouse steers the camera. It reads raw mouse input, and also works through Moonlight in relative and absolute mouse modes.
- **Mouse tuning**: sensitivity, acceleration, a separate aiming acceleration, aim overdrive, vertical gain, smoothing, deadzone and invert Y.
- **Weapon wheel on scroll**: scrolling opens the weapon wheel, the mouse picks the slot, and the wheel closes after a delay you set. While scoped, scrolling still zooms.
- **Key prompts**: the game's button prompts (map, phone, weapon wheel, pickups, HUD hints) show your keys as keycaps, following your bindings.
- **Settings panel** in the VIper launcher, with a search box for bindings.

## Install

1. Install **Keyboard and Mouse Settings** from the mod store in the VIper launcher, or put `viper_kbm.dll` in your game's `mods` folder.
2. Start the game.
3. Open the mod's settings panel in the launcher to change the layout, rebind keys or tune the mouse.

If another mod or the emulator has already taken over the game's input, this mod skips quietly. Check `viper.log` for lines starting with `kbm`.

## Settings

Everything is in the settings panel. Settings are saved to `mods/viper_kbm.toml` under `[mod]`, which you can also edit by hand.

| Setting | Default | What it does |
|---|---|---|
| `enabled` | `true` | Turns the mod off with `false` or `0` |
| `layout` | `default` | `default`, `classic` or `left-handed` |
| `prompts` | `true` | Shows your keys in on-screen prompts |
| `bind_<action>` | layout | Rebinds one action, for example `bind_jump = "Space"` |
| `mouse_look` | `true` | The mouse moves the camera |
| `mouse_sensitivity` | `1.0` | Look speed multiplier |
| `mouse_accel` | `3.0` | Extra gain on fast movement on foot (`0` = linear) |
| `mouse_aim_accel` | `8.0` | The same while aiming |
| `mouse_aim_overdrive` | `2.0` | Highest stick value while aiming (`1.0` = normal) |
| `mouse_y_gain` | `1.8` | Multiplier on up and down movement |
| `mouse_smoothing` | `0.03` | Easing time in seconds (`0` = off) |
| `mouse_deadzone` | `0.0` | `0.0` to `0.9`; raise it if slow movement does nothing |
| `mouse_invert_y` | `false` | Inverts vertical look |
| `weapon_wheel_scroll` | `true` | Scrolling opens the weapon wheel |
| `weapon_wheel_hold` | `1.2` | Seconds the wheel stays open after the last scroll (0.3 to 5) |
| `trace` | `false` | Logs input actions to `viper.log` |

Environment variables: `VIPER_KBM=0` turns off controls and prompts, `VIPER_KBM_MOUSE=0` turns off mouse look, `VIPER_KBM_PROMPTS=0` turns off prompt rewriting, `VIPER_KBM_LAYOUT=default|classic|left-handed` overrides the layout, and `VIPER_KBM_TRACE=1` turns on logging.

## Troubleshooting

- **The camera doesn't move**: check that `mouse_look` is on, and that no mod or runtime has already taken the right stick.
- **Slow movement does nothing**: raise `mouse_deadzone` a little, or lower it if the camera feels dead near the centre.
- **Keys do nothing**: look in `viper.log` for `kbm` lines. "already patched by another module" means something else owns the input hooks.
- **Prompts still show Xbox buttons**: they switch back to controller buttons while a controller is in use.

## Building

```sh
rustup target add x86_64-pc-windows-msvc
cargo build --release --locked
```

The DLL is `target/x86_64-pc-windows-msvc/release/viper_kbm.dll`.

## Releasing

Bump `version` in `Cargo.toml`, add a `## v<version>` section to `CHANGELOG.md`, and merge the change into `main` through a pull request. GitHub Actions builds and attests the DLL, and the VIper marketplace publishes it after its checks. See [docs/mod-repos.md](https://github.com/viper-community/viper/blob/main/docs/mod-repos.md).

Don't edit `.github/` or `CODEOWNERS`: they come from the VIper template.

## License

GPL-3.0-or-later, like the `kbm` mod it is forked from. See `LICENSE`.

## Credits

- **Anna (𝕯𝖗𝖆𝖞𝖙𝖍𝖎)** (`@draythianna.com`, [Discord](https://discord.com/users/1076323113899409500), [GitHub](https://github.com/Draythianna)) — maintainer & fixes
