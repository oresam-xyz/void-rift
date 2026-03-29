use image::{Rgba, RgbaImage};

pub fn hex_to_rgba(hex: u32) -> Rgba<u8> {
    let r = ((hex >> 16) & 0xff) as u8;
    let g = ((hex >> 8) & 0xff) as u8;
    let b = (hex & 0xff) as u8;
    Rgba([r, g, b, 255])
}

pub fn fill_rect(img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, color: Rgba<u8>) {
    let (iw, ih) = img.dimensions();
    for py in y..y.saturating_add(h).min(ih) {
        for px in x..x.saturating_add(w).min(iw) {
            blend_pixel(img, px, py, color);
        }
    }
}

/// fill_rect with signed x coordinate (for tilt offsets)
pub fn fill_rect_i(img: &mut RgbaImage, x: i32, y: u32, w: u32, h: u32, color: Rgba<u8>) {
    if x < 0 {
        let skip = (-x) as u32;
        if skip >= w {
            return;
        }
        fill_rect(img, 0, y, w - skip, h, color);
    } else {
        fill_rect(img, x as u32, y, w, h, color);
    }
}

pub fn fill_circle(img: &mut RgbaImage, cx: u32, cy: u32, r: u32, color: Rgba<u8>) {
    let (iw, ih) = img.dimensions();
    let r2 = (r * r) as i32;
    let cx = cx as i32;
    let cy = cy as i32;
    for py in 0..ih {
        for px in 0..iw {
            let dx = px as i32 - cx;
            let dy = py as i32 - cy;
            if dx * dx + dy * dy <= r2 {
                blend_pixel(img, px, py, color);
            }
        }
    }
}

pub fn draw_circle_stroke(img: &mut RgbaImage, cx: u32, cy: u32, r: u32, color: Rgba<u8>) {
    let (iw, ih) = img.dimensions();
    let cx = cx as i32;
    let cy = cy as i32;
    let r = r as i32;
    let r_outer = (r as f32 + 0.75) * (r as f32 + 0.75);
    let r_inner = (r as f32 - 0.75) * (r as f32 - 0.75);
    for py in 0..ih {
        for px in 0..iw {
            let dx = px as i32 - cx;
            let dy = py as i32 - cy;
            let d2 = (dx * dx + dy * dy) as f32;
            if d2 >= r_inner && d2 <= r_outer {
                blend_pixel(img, px, py, color);
            }
        }
    }
}

fn blend_pixel(img: &mut RgbaImage, x: u32, y: u32, color: Rgba<u8>) {
    if color.0[3] == 255 {
        img.put_pixel(x, y, color);
    } else if color.0[3] > 0 {
        let dst = img.get_pixel(x, y);
        let sa = color.0[3] as f32 / 255.0;
        let da = dst.0[3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a > 0.0 {
            let r = (color.0[0] as f32 * sa + dst.0[0] as f32 * da * (1.0 - sa)) / out_a;
            let g = (color.0[1] as f32 * sa + dst.0[1] as f32 * da * (1.0 - sa)) / out_a;
            let b = (color.0[2] as f32 * sa + dst.0[2] as f32 * da * (1.0 - sa)) / out_a;
            img.put_pixel(x, y, Rgba([r as u8, g as u8, b as u8, (out_a * 255.0) as u8]));
        }
    }
}
