use image::{Rgba, RgbaImage, ImageBuffer};
use super::helpers::*;

/// Generate the Captain Cane portrait (160x200 pixels)
pub fn generate_captain_cane_portrait() -> RgbaImage {
    let mut img: RgbaImage = ImageBuffer::new(160, 200);

    // 1. Background
    fill_rect(&mut img, 0, 0, 160, 200, hex_to_rgba(0x06080f));

    // 2. Holographic glow from below (radial gradient centered at 80, 220)
    for y in 0..200_u32 {
        for x in 0..160_u32 {
            let dx = x as f32 - 80.0;
            let dy = y as f32 - 220.0;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 180.0 {
                let t = 1.0 - dist / 180.0;
                let alpha = (t * 0.4 * 255.0) as u8;
                if alpha > 0 {
                    blend_pixel_safe(&mut img, x, y, Rgba([0, 100, 200, alpha]));
                }
            }
        }
    }

    // 3. Cape behind body
    // Main cape body
    for y in 120..200_u32 {
        let spread = (20.0 + (y as f32 - 120.0) * 1.3).min(90.0);
        let lx = (80.0 - spread).round() as u32;
        let w = (spread * 2.0).round() as u32;
        fill_rect(&mut img, lx, y, w, 1, hex_to_rgba(0x1a0808));
    }
    // Cape collar band
    fill_rect(&mut img, 50, 120, 60, 4, hex_to_rgba(0xcc1111));
    // Red diagonal streaks
    let streak = hex_to_rgba(0x991111);
    for i in 0..5_i32 {
        fill_rect(&mut img, (58 + i * 10) as u32, (130 + i * 4) as u32, 6, 2, streak);
        let sx = 95 - i * 8;
        if sx >= 0 {
            fill_rect(&mut img, sx as u32, (135 + i * 4) as u32, 4, 2, streak);
        }
    }
    // Trim bright accents at cape edges
    let trim = hex_to_rgba(0xff2200);
    for y in (125..175_u32).step_by(8) {
        let offset = (20.0 + (y as f32 - 120.0) * 1.3).round() as i32;
        let lx = 80 - offset;
        let rx = 80 + offset - 2;
        if lx >= 0 {
            fill_rect(&mut img, lx as u32, y, 2, 2, trim);
        }
        if rx >= 0 {
            fill_rect(&mut img, rx as u32, y, 2, 2, trim);
        }
    }
    // Ragged hem
    let hem_y = 190_u32;
    let hem_points: [u32; 12] = [0, 3, 1, 4, 0, 2, 3, 1, 4, 0, 2, 3];
    for (i, &hp) in hem_points.iter().enumerate() {
        let hx = 16 + (i as u32) * 11;
        fill_rect(&mut img, hx, hem_y - hp, 8, hp + 2, trim);
    }

    // 4. Dark suit jacket
    let jacket = hex_to_rgba(0x0d1010);
    for y in 130..200_u32 {
        let sw = (14.0 + (y as f32 - 130.0) * 0.6).min(52.0);
        let lx = (80.0 - sw).round() as u32;
        let w = (sw * 2.0).round() as u32;
        fill_rect(&mut img, lx, y, w, 1, jacket);
    }
    // Jacket collar/lapels (triangular fills via scanline)
    let lapel = hex_to_rgba(0x1a1010);
    fill_triangle(&mut img, 80, 128, 58, 145, 62, 165, lapel);
    fill_triangle(&mut img, 80, 128, 79, 150, 62, 165, lapel);
    fill_triangle(&mut img, 80, 128, 102, 145, 98, 165, lapel);
    fill_triangle(&mut img, 80, 128, 81, 150, 98, 165, lapel);
    // Lapel red trim
    let lapel_trim = hex_to_rgba(0xcc2222);
    fill_rect(&mut img, 60, 145, 2, 16, lapel_trim);
    fill_rect(&mut img, 98, 145, 2, 16, lapel_trim);
    // Rank pips (3 per side)
    fill_rect(&mut img, 22, 134, 3, 3, lapel_trim);
    fill_rect(&mut img, 28, 134, 3, 3, lapel_trim);
    fill_rect(&mut img, 34, 134, 3, 3, lapel_trim);
    fill_rect(&mut img, 110, 134, 3, 3, lapel_trim);
    fill_rect(&mut img, 116, 134, 3, 3, lapel_trim);
    fill_rect(&mut img, 122, 134, 3, 3, lapel_trim);

    // 5. Neck
    fill_rect(&mut img, 72, 118, 16, 14, hex_to_rgba(0xc8856a));

    // 6. Head
    let skin = hex_to_rgba(0xc8856a);
    for y in 70..=122_u32 {
        let (lx, rx) = if y < 78 {
            (50, 110)
        } else if y < 88 {
            (48, 112)
        } else if y < 104 {
            let t = (y as f32 - 88.0) / 16.0;
            ((48.0 + t * 8.0).round() as u32, (112.0 - t * 8.0).round() as u32)
        } else {
            let t = (y as f32 - 104.0) / 18.0;
            ((56.0 + t * 12.0).round() as u32, (104.0 - t * 12.0).round() as u32)
        };
        if rx > lx {
            fill_rect(&mut img, lx, y, rx - lx, 1, skin);
        }
    }

    // 7. Fedora hat
    // Wide brim
    let brim = hex_to_rgba(0x0d0d0d);
    for y in 62..76_u32 {
        let t = (y as f32 - 62.0) / 14.0;
        let lx = (38.0 + t * 8.0).round() as u32;
        let w = (84.0 - t * 16.0).round() as u32;
        fill_rect(&mut img, lx, y, w, 1, brim);
    }
    // Brim shadow on face (linear gradient top to bottom)
    for y in 68..82_u32 {
        let t = (y as f32 - 68.0) / 14.0;
        let alpha = ((1.0 - t) * 0.45 * 255.0) as u8;
        if alpha > 0 {
            for x in 48..112_u32 {
                blend_pixel_safe(&mut img, x, y, Rgba([0, 0, 0, alpha]));
            }
        }
    }
    // Hat crown
    let crown = hex_to_rgba(0x1a1a1a);
    for y in 28..68_u32 {
        let t = (y as f32 - 28.0) / 40.0;
        let hw = (18.0 + t * 14.0).round() as u32;
        if 80 >= hw {
            fill_rect(&mut img, 80 - hw, y, hw * 2, 1, crown);
        }
    }
    // Hat band (red stripe)
    fill_rect(&mut img, 46, 63, 68, 4, hex_to_rgba(0xcc1111));
    // Hat highlight/top face
    fill_rect(&mut img, 66, 28, 28, 3, hex_to_rgba(0x222222));
    // Brim front face
    fill_rect(&mut img, 38, 73, 84, 2, hex_to_rgba(0x333333));

    // 8. Hair (visible below brim sides)
    let hair = hex_to_rgba(0x120808);
    for y in 68..88_u32 {
        fill_rect(&mut img, 46, y, 6, 1, hair);
        fill_rect(&mut img, 108, y, 6, 1, hair);
    }

    // 9. Eyes — stern, narrowed
    // Eye socket shadow
    let socket = hex_to_rgba(0x1a1010);
    fill_rect(&mut img, 56, 82, 18, 10, socket);
    fill_rect(&mut img, 86, 82, 18, 10, socket);
    // Whites
    let white = hex_to_rgba(0xd8d0c8);
    fill_rect(&mut img, 58, 84, 14, 6, white);
    fill_rect(&mut img, 88, 84, 14, 6, white);
    // Iris (amber)
    let iris = hex_to_rgba(0xcc7700);
    fill_rect(&mut img, 63, 84, 6, 6, iris);
    fill_rect(&mut img, 93, 84, 6, 6, iris);
    // Pupils
    let pupil = hex_to_rgba(0x1a0a00);
    fill_rect(&mut img, 65, 85, 3, 4, pupil);
    fill_rect(&mut img, 95, 85, 3, 4, pupil);
    // Highlights
    let highlight = Rgba([255, 255, 255, 255]);
    fill_rect(&mut img, 66, 85, 1, 1, highlight);
    fill_rect(&mut img, 96, 85, 1, 1, highlight);
    // Narrowed upper lids
    fill_rect(&mut img, 58, 82, 14, 3, hex_to_rgba(0x100808));
    fill_rect(&mut img, 88, 82, 14, 3, hex_to_rgba(0x100808));
    // Brows
    fill_rect(&mut img, 56, 79, 20, 2, hex_to_rgba(0x180808));
    fill_rect(&mut img, 84, 79, 20, 2, hex_to_rgba(0x180808));

    // 10. Cheekbone highlights
    let cheek = hex_to_rgba(0xd08060);
    for i in 0..6_u32 {
        fill_rect(&mut img, 50 + i, 94 + i, 4, 1, cheek);
        fill_rect(&mut img, 102 - i, 94 + i, 4, 1, cheek);
    }

    // 11. Nose
    fill_rect(&mut img, 77, 90, 6, 14, hex_to_rgba(0xa86850));
    fill_rect(&mut img, 74, 101, 4, 3, hex_to_rgba(0x886040));
    fill_rect(&mut img, 82, 101, 4, 3, hex_to_rgba(0x886040));
    fill_rect(&mut img, 78, 96, 4, 3, hex_to_rgba(0xc08060));

    // 12. Lips — firm, neutral
    fill_rect(&mut img, 68, 108, 24, 4, hex_to_rgba(0xa06858));
    fill_rect(&mut img, 68, 108, 24, 2, hex_to_rgba(0x8a5844));
    fill_rect(&mut img, 68, 110, 24, 4, hex_to_rgba(0xb87868));
    fill_rect(&mut img, 68, 109, 24, 1, hex_to_rgba(0x6a4434));
    // Jaw definition
    fill_rect(&mut img, 54, 112, 8, 2, hex_to_rgba(0xa06050));
    fill_rect(&mut img, 98, 112, 8, 2, hex_to_rgba(0xa06050));
    // Strong square chin
    fill_rect(&mut img, 74, 118, 12, 4, hex_to_rgba(0xc87858));

    // 13. Scanline CRT overlay
    for y in (0..200).step_by(2) {
        for x in 0..160_u32 {
            blend_pixel_safe(&mut img, x, y, Rgba([0, 0, 0, 38])); // 0.15 * 255 ≈ 38
        }
    }

    // 14. Red rim light from left
    for y in 0..200_u32 {
        for x in 0..40_u32 {
            let t = 1.0 - x as f32 / 40.0;
            let alpha = (t * 0.25 * 255.0) as u8;
            if alpha > 0 {
                blend_pixel_safe(&mut img, x, y, Rgba([180, 30, 30, alpha]));
            }
        }
    }

    // 15. Terminal data lines at bottom
    let data_line = Rgba([0, 180, 255, 31]); // 0.12 * 255 ≈ 31
    for x in 0..160_u32 {
        for &y in &[182_u32, 183, 188, 189, 194, 195] {
            blend_pixel_safe(&mut img, x, y, data_line);
        }
    }

    img
}

/// Fill a triangle using scanline rasterization
fn fill_triangle(img: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, x2: i32, y2: i32, color: Rgba<u8>) {
    let min_y = y0.min(y1).min(y2).max(0);
    let max_y = y0.max(y1).max(y2).min(img.height() as i32 - 1);

    for y in min_y..=max_y {
        let mut intersections = Vec::new();

        let edges = [(x0, y0, x1, y1), (x1, y1, x2, y2), (x2, y2, x0, y0)];
        for &(ax, ay, bx, by) in &edges {
            if (ay <= y && by > y) || (by <= y && ay > y) {
                let t = (y - ay) as f32 / (by - ay) as f32;
                let ix = ax as f32 + t * (bx - ax) as f32;
                intersections.push(ix);
            }
        }

        intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mut i = 0;
        while i + 1 < intersections.len() {
            let start = (intersections[i].round() as u32).min(img.width() - 1);
            let end = (intersections[i + 1].round() as u32).min(img.width() - 1);
            for x in start..=end {
                fill_rect(img, x, y as u32, 1, 1, color);
            }
            i += 2;
        }
    }
}

/// Blend a pixel with alpha compositing (bounds-checked)
fn blend_pixel_safe(img: &mut RgbaImage, x: u32, y: u32, color: Rgba<u8>) {
    if x < img.width() && y < img.height() {
        if color.0[3] == 255 {
            img.put_pixel(x, y, color);
        } else if color.0[3] > 0 {
            let dst = *img.get_pixel(x, y);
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
}
