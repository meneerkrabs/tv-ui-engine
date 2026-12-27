use tv_ui_engine::*;
fn main() {
    println!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 380">"#);
    for i in 0..8 {
        let r = tile(i, 620, 140, 170, 12).unwrap();
        println!(
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="12" fill="#213658" stroke="#24deb5" stroke-width="{}"/>"##,
            r.x + 10,
            r.y + 10,
            r.w,
            r.h,
            if i == 2 { ring_width(1.) } else { 0 }
        );
    }
    println!("</svg>");
}
