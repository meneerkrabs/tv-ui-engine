use tv_ui_engine::{
    event::Rect,
    input::{map_key, Key},
    render::{contain, cover, font_runs, needs_fallback},
};

#[test]
fn remote_mode_is_opt_in() {
    assert_eq!(
        map_key(0, 37),
        if cfg!(feature = "webos") {
            Key::Left
        } else {
            Key::Ascii('%')
        }
    );
}
#[test]
fn fitting_returns_destination_but_cropping_returns_source() {
    let dst = Rect::new(10, 20, 100, 100);
    assert_eq!(contain(200, 100, dst), Some(Rect::new(10, 45, 100, 50)));
    assert_eq!(contain(100, 200, dst), Some(Rect::new(35, 20, 50, 100)));
    assert_eq!(cover(200, 100, dst), Some(Rect::new(50, 0, 100, 100)));
    assert_eq!(cover(100, 200, dst), Some(Rect::new(0, 50, 100, 100)));
    assert_eq!(
        cover(3, 1, Rect::new(0, 0, 1, 100)),
        Some(Rect::new(1, 0, 1, 1))
    );
    for fit in [contain, cover] {
        assert_eq!(fit(0, 5, dst), None);
        assert_eq!(fit(1, 1, Rect::new(1, 2, 3, -1)), None);
    }
}
#[test]
fn font_runs_preserve_unicode_boundaries() {
    assert!(font_runs("").is_empty());
    let runs = font_runs("é—€界→abc");
    assert_eq!(runs, ["é—€", "界→", "abc"]);
    assert!(!needs_fallback(runs[0]));
    assert!(needs_fallback(runs[1]));
}
