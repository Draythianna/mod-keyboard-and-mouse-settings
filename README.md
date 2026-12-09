# Keyboard and Mouse Settings

Native keyboard-and-mouse controls for GTA VI with Mouse Look tuning: key and mouse-button
mapping to the game's own actions, layout presets, on-screen K&M prompts, and mouse look
sensitivity, acceleration, smoothing, deadzone and invert-Y settings.

A fork of the VIper [`kbm`](https://github.com/viper-community/viper/tree/main/mods/examples/kbm)
mod, maintained by [@Draythianna](https://github.com/Draythianna). Install it from the mod store
in the [VIper](https://github.com/viper-community/viper) launcher.

## Building

```sh
rustup target add x86_64-pc-windows-msvc
cargo build --release --locked
```

The DLL is `target/x86_64-pc-windows-msvc/release/viper_kbm.dll`.

## Releasing

Bump `version` in `Cargo.toml`, add a `## v<version>` section to `CHANGELOG.md`, and merge the
change into `main` through a pull request. GitHub Actions builds and attests the DLL, and the
VIper marketplace publishes it after its checks. See
[docs/mod-repos.md](https://github.com/viper-community/viper/blob/main/docs/mod-repos.md).

Don't edit `.github/` or `CODEOWNERS`: they come from the VIper template.

## License

GPL-3.0-or-later, like the `kbm` mod it is forked from. See `LICENSE`.
