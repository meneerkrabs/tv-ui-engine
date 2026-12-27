//! Logical image geometry and a two-face font heuristic, independent of font files.
use crate::event::Rect;

/// Whether one character needs the broad fallback font (CJK and other
/// scripts the primary face does not cover).
pub fn char_needs_fallback(ch: char) -> bool {
    let code = ch as u32;
    code >= 0x0590 && !(0x2000..=0x206F).contains(&code) && !(0x20A0..=0x20CF).contains(&code)
}

/// Whether `text` needs the broad fallback font.
pub fn needs_fallback(text: &str) -> bool {
    text.chars().any(char_needs_fallback)
}

/// Split `text` into runs that each render in a single font, so an arrow
/// or a CJK title inside a Latin sentence does not move the whole string
/// into the fallback font.
pub fn font_runs(text: &str) -> Vec<&str> {
    let mut runs = Vec::new();
    let mut start = 0usize;
    let mut current = false;
    for (index, ch) in text.char_indices() {
        let need = char_needs_fallback(ch);
        if index == 0 {
            current = need;
        } else if need != current {
            runs.push(&text[start..index]);
            start = index;
            current = need;
        }
    }
    if start < text.len() {
        runs.push(&text[start..]);
    }
    runs
}

/// Destination for an uncropped image, using truncation to whole pixels.
pub fn contain(width: i32, height: i32, dst: Rect) -> Option<Rect> {
    if width <= 0 || height <= 0 || dst.w <= 0 || dst.h <= 0 {
        return None;
    }
    // Keep the aspect ratio inside dst, centred. (A plain comparison, not
    // f32::min: that maps to fminimum_numf, which the TV's libm lacks.)
    let scale_x = dst.w as f32 / width as f32;
    let scale_y = dst.h as f32 / height as f32;
    let scale = if scale_x < scale_y { scale_x } else { scale_y };
    let w = (width as f32 * scale) as i32;
    let h = (height as f32 * scale) as i32;
    Some(Rect::new(
        dst.x.checked_add((dst.w - w) / 2)?,
        dst.y.checked_add((dst.h - h) / 2)?,
        w,
        h,
    ))
}

/// Centre crop in source coordinates; sample at least one pixel per axis.
pub fn cover(width: i32, height: i32, dst: Rect) -> Option<Rect> {
    if width <= 0 || height <= 0 || dst.w <= 0 || dst.h <= 0 {
        return None;
    }
    let dst_aspect = dst.w as f32 / dst.h as f32;
    let src_aspect = width as f32 / height as f32;
    let (src_w, src_h) = if src_aspect > dst_aspect {
        ((height as f32 * dst_aspect) as i32, height)
    } else {
        (width, (width as f32 / dst_aspect) as i32)
    };
    Some(Rect {
        x: (width - src_w) / 2,
        y: (height - src_h) / 2,
        w: src_w.max(1),
        h: src_h.max(1),
    })
}
