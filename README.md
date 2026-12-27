# tv-ui-engine

Dependency-free Rust grid geometry and animated focus rings for TV interfaces.

```sh
cargo test
cargo run --example grid > grid.svg
```

Call `begin_frame` once per frame, then `ring_width(settle(rect))` for each visible focus target. `animating()` tells the renderer whether another frame is needed. Frame state is thread local. The example emits a standalone SVG, not a platform-specific TV application.

## License

MIT. See LICENSE.
