# tv-ui-engine

Dependency-free Rust grid geometry, animated focus rings, idle dimming and local search for TV interfaces.

```sh
cargo test --locked --offline
cargo test --locked --offline --features webos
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

## Platform and rendering

- `input::map_key` interprets SDL numeric key pairs as host input by default. Enable `webos` for raw TV remote codes, or select explicitly with `map_key_with`. For example, symbol 37 is `%` on a keyboard but Left on a remote.
- Feed `event::Event` to `lifecycle::Lifecycle::handle`. The caller handles suspension, resumption, memory pressure and exit; no OS calls are made.
- `render::contain` gives a destination within a tile; `render::cover` gives the source crop to stretch over the tile. Both expect positive dimensions in pixels. `font_runs` splits borrowed text for a two-font renderer; `needs_fallback` is a range heuristic, not glyph detection or text shaping.
- Choose a `frame_pacing::frame_target` from idle time, motion and dimming. After presenting, wait only for `remaining`; use interruptible input waits when `rest_waits_for_input` is true. `Stats::frame` combines phase times and `frame_work::FrameWork` counters into a periodic diagnostic string.

No SDL runtime, fonts, images or device are required. Host tests exercise policy and geometry, not hardware rendering.

## License

MIT. See LICENSE.
