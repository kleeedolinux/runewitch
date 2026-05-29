# Runewitch Bevy Atelier

Rust/Bevy rewrite of the rune spell editor.

## Native

```bash
cargo run
```

## WebAssembly

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve
```

If the Arch `trunk` package errors with `invalid value '1' for '--no-color'`, run:

```bash
env -u NO_COLOR trunk serve
env -u NO_COLOR trunk build
```

Bevy `0.18.1` is used because it is the current latest stable release on docs.rs/crates.io at the time this project was created.

## Editor Controls

- `D`: freehand ink
- `C`: circle/ring tool
- `R`: rune stamp tool
- `E`: eraser
- `S`: select/move cursor mode
- `1..9`: choose rune/component
- `[` / `]`: brush or stamp size
- `G`: grid on/off
- `H`: snap on/off
- `Space`: cast current circle into 3D
- `Escape`: return from cast mode to editor

The editor uses one viewport. In edit mode the viewport behaves like a rune canvas; when casting, the same viewport becomes a 3D spell manifestation scene.
