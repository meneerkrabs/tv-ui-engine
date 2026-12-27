# tv-ui-engine

Dependency-free Rust grid geometry, animated focus rings, idle dimming and local search for TV interfaces.

```sh
cargo test
cargo run --example grid > grid.svg
```

Call `begin_frame` once per frame, then `ring_width(settle(rect))` for each visible focus target. `animating()` tells the renderer whether another frame is needed. Frame state is thread local. The example emits a standalone SVG, not a platform-specific TV application.

## Idle overlay

Create `idle_dim::IdleDim::new(now)` once. Each frame, call `alpha(now, timeout, video_playing, reduced_motion)` for the black overlay opacity (0–216). Pass `None` to disable it. When `input(now)` returns true, consume that event instead of activating the focused item. `hint_position` uses 1920×1080 design coordinates; scale them to your viewport. The library does not draw the overlay or change panel brightness.

## Local search

Map remote keys to `search_input::Key`, then pass edits from `edit_for` to `apply`. The query limit is 80 Unicode scalar values. `pool` keeps the first spelling of each name. `suggestions` returns up to six matches, preferring title prefixes over word prefixes and substrings. `fold` lowercases and removes a limited set of Latin accents, not arbitrary combining marks.

```rust
use tv_ui_engine::search_input::{pool, suggestions};
let names = pool([("Blue Moon", None), ("Moonlight", Some("Clair de lune"))]);
assert_eq!(suggestions("moon", &names), ["Moonlight", "Blue Moon"]);
```

## License

MIT. See LICENSE.
