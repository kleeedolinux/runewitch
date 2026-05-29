# Runewitch Bevy Atelier

Runewitch Bevy Atelier is a Rust/Bevy spell-circle editor and simulation. It is built as a real editor first: you draw circles, runes, and subglyphs on a canvas, compile the drawing into a spell graph, then cast that graph into a 3D manifestation with element-specific effects.

The project targets both browser/WASM and native desktop builds. The browser build is useful for quick sharing and demos; the native build is useful when you want a standalone binary with fewer browser limits.

## What The System Does

The editor lets a user build magic from components instead of selecting a fixed spell from a menu. A spell is made from an outer circle, an optional inner circle, a core sigil, and two or more glyphs placed around the circle. Each glyph has an element, a role, a behavior, and a drawn template. The compiler reads the drawing, recognizes glyphs from shape and placement, and creates a `SpellGraph`.

The graph then drives the simulation. Fire becomes plume and smoke. Water uses a shader water surface and spray. Air becomes wind ribbons and spiral currents. Earth raises chunks, plates, dust, and pillars. Light, lightning, ice, shadow, and arcane effects each have their own visual behavior. Subglyphs affect the spell through graph rules: amplification raises power, bind and ward stabilize boundaries, fork/split produces branching behavior, cycle recirculates current, arrows add vector direction, and chaotic combinations can produce anomaly effects.

This is not a static particle demo. The editor and renderer are connected through the compiled spell graph: what you draw changes the active element blend, power, stability, anomaly seed, reaction links, core rendering, and effect composition.

## Project Layout

`src/main.rs` starts the Bevy app, configures the window, disables browser-problematic autoplay audio, and registers editor/effect systems.

`src/editor.rs` owns the canvas UI, tools, hotkeys, 2D drawing, 3D camera switching, random spell generation, and import/export.

`src/runes.rs` defines the glyph/component library: core sigils, elemental runes, subglyphs, triggers, roles, behaviors, and template strokes used for stamping and recognition.

`src/spell.rs` converts strokes into a mathematical spell graph. It detects rings, scores glyphs, determines center/ring/outside zones, applies element-quarter alignment, calculates power/stability, finds fusions, and derives anomalies from graph entropy.

`src/real_effects.rs` renders the compiled spell graph in 3D. It combines Bevy meshes, emissive materials, water shader materials, Hanabi GPU effects, anomaly rings, reaction nodes, reaction links, and cast-scene bloom.

`docs/spell-circle-system.md` is the long design document explaining the real-world inspiration, the mathematical conversion, and the implementation choices behind the spell compiler.

`src/bin/export.rs` is the Rust export tool for native and web release artifacts.

## Requirements

Install Rust with `rustup`. For browser export, install Trunk as well. The Arch package for Trunk works; if `NO_COLOR` causes problems, the commands below remove it for Trunk.

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
```

If Trunk is already installed from the system package manager, you can use that.

## Run In Development

Native desktop:

```bash
cargo run --bin bevy-runewitch
```

Browser/WASM:

```bash
env -u NO_COLOR trunk serve
```

Then open:

```text
http://127.0.0.1:8080
```

## Export Builds

The project includes a Rust exporter so you do not need to remember the exact release commands.

Build a native desktop binary:

```bash
cargo run --bin export -- native
```

Output:

```text
exports/native/<host-triple>/bevy-runewitch
```

Build the web/WASM bundle:

```bash
cargo run --bin export -- web
```

Output:

```text
exports/web/
```

Build both:

```bash
cargo run --bin export -- all
```

The exporter runs `cargo build --release --bin bevy-runewitch` for native builds and `trunk build --release` for web builds. It copies the final artifacts into `exports/` so they are easy to package or upload.

## Editor Tutorial

Start in edit mode. The left side is the tool and glyph library. The center is the spell canvas. The right side is the preview, inspector, actions, and camera controls.

1. Click `OUT` or choose the ring tool and place an outer circle.
2. Pick a core sigil from the glyph library. Core sigils should be placed near the center.
3. Add at least two glyphs or subglyphs around the circle. Stable spells work best when the glyphs sit inside the main ring and roughly follow their element quarter: air to the east, fire to the south, water to the west, earth to the north.
4. Use `Compile Recognition` to check the graph. The inspector shows the detected core, active runes, element blend, power, stability, and anomaly status.
5. Click `Cast Spell` or press `Space`. The canvas becomes the 3D manifestation view.
6. Click `Back To Editor` or press `Escape` to return from simulation without getting lost.

The quick-generation buttons can create complete spells automatically:

`Generate Stable Spell` creates a cleaner circle with a core and a controlled set of modifiers.

`Generate Unstable Spell` creates denser, less predictable layouts with outside triggers and chaotic subglyph placement. These are more likely to produce anomaly behavior.

## Controls

`D`: ink/freehand tool.

`C`: circle/ring tool.

`R`: rune stamp tool.

`E`: eraser.

`S`: select/move cursor mode.

`1..9`: choose the first nine components quickly.

`[` and `]`: change brush or stamp size.

`G`: toggle grid.

`H`: toggle snap.

`Space`: cast the current spell.

`Escape`: return to the editor.

The right panel also exposes brush size, stamp size, eraser size, grid size, snap, guides, camera angles, random generation, import, and export.

## Import And Export

Use `Export Spell` to serialize the current strokes into a `RUNEWITCH:1` spell payload. In the browser build, export saves the payload to local storage and writes a hex-encoded copy into the URL hash as `#spellhex=...`.

Use `Import Spell` to restore a spell. Import first checks the URL hash. If there is no hash payload, it loads the last exported spell from browser local storage.

This means there are two common workflows:

Export and keep working in the same browser:

```text
Export Spell -> Clear Canvas -> Import Spell
```

Share a spell:

```text
Export Spell -> copy the URL containing #spellhex=... -> open the URL -> Import Spell
```

Native import/export currently reports that the feature is browser-only because it is backed by browser URL/local-storage APIs. The spell payload format itself is plain text and can be reused later for native file dialogs or save files.

## Spell Compiler Model

The compiler treats every drawn stroke as geometry. Rings are detected by circularity, radius consistency, and point coverage. Stamped glyphs carry component IDs, while freehand glyphs are compared against component templates. Each recognized rune receives a score and a zone.

The outer circle defines the spell boundary. The center region is used for the core. The ring region holds modifiers. Outside glyphs become risky triggers or destabilizers. The compiler then calculates:

`primary`: the dominant element.

`secondary`: the strongest secondary element when present.

`power`: combined glyph strength, amplification, and graph density.

`stability`: ring quality, core placement, warding, binding, and chaotic penalties.

`tags`: semantic effects such as focused amplification, recirculating current, branching vector, sealed boundary, or negative radiance.

`anomaly`: rare emergent behavior derived from graph entropy, instability, element conflicts, placement asymmetry, and seed values.

The renderer does not need to know how the drawing was made. It receives the compiled graph and manifests that graph.

## Visual System

The cast scene uses a 3D camera and leaves the editor camera inactive. The preview camera stays lightweight so it does not trigger browser render-target bloom problems. Functional bloom is applied to the full cast camera only.

The base circle renders as layered emissive rings, aura discs, radial lens strokes, a core orb, and the drawn core sigil. Reaction nodes and links show how the recognized glyphs feed the core. Element effects are layered on top with specialized visuals:

Fire: GPU flame plume plus smoke.

Water: shader water plane plus spray.

Air: wind ribbons and spiral current emitters.

Earth: raised plate, rotating chunks, pillars, and dust.

Light/star: high-energy orbital rays.

Lightning: fast radial bolt field.

Ice: crystals plus cold light.

Shadow: dark mist.

Arcane: gate-like orbital flow.

Anomalies add extra procedural rings or plumes depending on the anomaly kind.

## Troubleshooting

If Trunk complains about color/no-color flags on Arch:

```bash
env -u NO_COLOR trunk serve
env -u NO_COLOR trunk build
```

If the browser reports audio autoplay warnings, the app already disables Bevy's audio plugin. Those warnings should not appear from this project code.

If WebGPU reports a bloom texture size error, make sure bloom is only attached to the main cast camera. The render-to-texture preview camera should not use bloom.

If the browser build fails because the WASM target is missing:

```bash
rustup target add wasm32-unknown-unknown
```

If the native build fails due to graphics driver support, update GPU drivers and try running the browser build as a fallback.

## Verification

Useful checks while developing:

```bash
cargo fmt
cargo check
cargo check --bin export
env -u NO_COLOR trunk build
```

For release artifacts:

```bash
cargo run --bin export -- all
```
