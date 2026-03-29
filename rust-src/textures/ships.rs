use image::{ImageBuffer, Rgba, RgbaImage};
use super::helpers::*;

/// Generate Falcon ship (32x32 spritesheet, 4 frames)
/// Sleeker delta wings, cockpit visor, dual nacelle glow
pub fn generate_falcon() -> RgbaImage {
    let mut img: RgbaImage = ImageBuffer::new(128, 32);
    draw_falcon(&mut img, 0, 0, false);
    draw_falcon(&mut img, 32, -2, false);
    draw_falcon(&mut img, 64, 2, false);
    draw_falcon(&mut img, 96, 0, true);
    img
}

fn draw_falcon(img: &mut RgbaImage, ox: u32, tilt: i32, flash: bool) {
    let c = |hex: u32| -> Rgba<u8> {
        if flash { Rgba([255, 255, 255, 255]) } else { hex_to_rgba(hex) }
    };
    let engine_c = |hex: u32| -> Rgba<u8> { hex_to_rgba(hex) }; // engines always glow

    // Hull spine (darker blue-grey)
    fill_rect(img, ox + 13, 3, 6, 22, c(0x1a2a4a));
    fill_rect(img, ox + 12, 5, 8, 18, c(0x1a2a4a));

    // Main hull surface (brighter blue)
    fill_rect(img, ox + 14, 4, 4, 20, c(0x3366bb));
    fill_rect(img, ox + 13, 7, 6, 14, c(0x3366bb));

    // Nose (sharp, forward-swept)
    fill_rect_i(img, ox as i32 + 15 + tilt, 1, 2, 2, c(0x55aaff));
    fill_rect_i(img, ox as i32 + 14 + tilt, 3, 4, 2, c(0x4499ee));

    // Cockpit visor (wider, cyan stripe)
    fill_rect_i(img, ox as i32 + 13 + tilt, 7, 6, 4, c(0x00ddff));
    if !flash {
        fill_rect_i(img, ox as i32 + 14 + tilt, 7, 2, 2, Rgba([200, 255, 255, 255]));
    }

    // Left delta wing (wider than Sparrow)
    let lw: [(u32, u32); 10] = [
        (4, 9), (3, 9), (2, 9), (1, 10), (1, 9), (2, 8), (3, 7), (4, 5), (5, 4), (6, 3),
    ];
    for (i, &(x, w)) in lw.iter().enumerate() {
        fill_rect(img, ox + x, 10 + i as u32, w, 1, c(0x1a2a4a));
    }
    // Wing inner
    let li: [(u32, u32); 6] = [(6, 5), (5, 5), (4, 5), (3, 5), (3, 4), (4, 3)];
    for (i, &(x, w)) in li.iter().enumerate() {
        fill_rect(img, ox + x, 10 + i as u32, w, 1, c(0x3366bb));
    }

    // Right delta wing (mirror)
    let rw: [(u32, u32); 10] = [
        (19, 9), (20, 9), (21, 9), (21, 10), (22, 9), (22, 8), (22, 7), (23, 5), (23, 4), (23, 3),
    ];
    for (i, &(x, w)) in rw.iter().enumerate() {
        fill_rect(img, ox + x, 10 + i as u32, w, 1, c(0x1a2a4a));
    }
    let ri: [(u32, u32); 6] = [(21, 5), (22, 5), (23, 5), (24, 5), (25, 4), (25, 3)];
    for (i, &(x, w)) in ri.iter().enumerate() {
        fill_rect(img, ox + x, 10 + i as u32, w, 1, c(0x3366bb));
    }

    // Wing tips (cyan accent)
    fill_rect(img, ox + 0, 14, 3, 2, c(0x00ccff));
    fill_rect(img, ox + 29, 14, 3, 2, c(0x00ccff));

    // Dual nacelles (wider, brighter)
    fill_rect(img, ox + 9, 22, 6, 8, c(0x1a2a4a));
    fill_rect(img, ox + 17, 22, 6, 8, c(0x1a2a4a));
    fill_rect(img, ox + 10, 22, 4, 7, c(0x3366bb));
    fill_rect(img, ox + 18, 22, 4, 7, c(0x3366bb));

    // Engine glow (brighter cyan-white)
    fill_rect(img, ox + 10, 28, 4, 4, engine_c(0x00ccff));
    fill_rect(img, ox + 18, 28, 4, 4, engine_c(0x00ccff));
    fill_rect(img, ox + 11, 29, 2, 3, engine_c(0xaaeeff));
    fill_rect(img, ox + 19, 29, 2, 3, engine_c(0xaaeeff));

    // Panel lines
    fill_rect(img, ox + 11, 14, 10, 1, c(0x0f1e38));
    fill_rect(img, ox + 13, 8, 1, 12, c(0x0f1e38));
    fill_rect(img, ox + 18, 8, 1, 12, c(0x0f1e38));
}

/// Generate Raptor ship (32x32 spritesheet, 4 frames)
/// Aggressive swept wings, triple engines, armor chevrons, weapon pods
pub fn generate_raptor() -> RgbaImage {
    let mut img: RgbaImage = ImageBuffer::new(128, 32);
    draw_raptor(&mut img, 0, 0, false);
    draw_raptor(&mut img, 32, -2, false);
    draw_raptor(&mut img, 64, 2, false);
    draw_raptor(&mut img, 96, 0, true);
    img
}

fn draw_raptor(img: &mut RgbaImage, ox: u32, tilt: i32, flash: bool) {
    let c = |hex: u32| -> Rgba<u8> {
        if flash { Rgba([255, 255, 255, 255]) } else { hex_to_rgba(hex) }
    };

    // Heavy hull (wider body)
    fill_rect(img, ox + 11, 3, 10, 24, c(0x2a2a3a));
    fill_rect(img, ox + 10, 6, 12, 18, c(0x2a2a3a));

    // Armor surface
    fill_rect(img, ox + 12, 4, 8, 22, c(0x445566));
    fill_rect(img, ox + 11, 8, 10, 14, c(0x445566));

    // Nose (armored wedge)
    fill_rect_i(img, ox as i32 + 14 + tilt, 1, 4, 2, c(0x667788));
    fill_rect_i(img, ox as i32 + 13 + tilt, 3, 6, 2, c(0x556677));

    // Cockpit (narrow slit visor — military)
    fill_rect_i(img, ox as i32 + 14 + tilt, 7, 4, 3, c(0xff6600));
    if !flash {
        fill_rect_i(img, ox as i32 + 15 + tilt, 7, 1, 1, Rgba([255, 255, 200, 255]));
    }

    // Armor chevrons on hull
    fill_rect(img, ox + 12, 12, 8, 1, c(0xff6600));
    fill_rect(img, ox + 13, 16, 6, 1, c(0xff6600));

    // Left swept wing (thick, armored)
    for i in 0..12_u32 {
        let x = if i < 6 { 5 - i } else { i - 6 };
        let w = if i < 6 { 8 + i } else { 14 - i };
        fill_rect(img, ox + x, 8 + i, w.max(1), 1, c(0x2a2a3a));
    }
    for i in 0..6_u32 {
        fill_rect(img, ox + 6 - i.min(5), 9 + i, 4 + i, 1, c(0x445566));
    }

    // Right swept wing (mirror)
    for i in 0..12_u32 {
        let x = if i < 6 { 19 } else { 19 + i - 6 };
        let w = if i < 6 { 8 + i } else { 14 - i };
        fill_rect(img, ox + x, 8 + i, w.max(1), 1, c(0x2a2a3a));
    }
    for i in 0..6_u32 {
        fill_rect(img, ox + 22, 9 + i, 4 + i, 1, c(0x445566));
    }

    // Weapon pods on wings
    fill_rect(img, ox + 2, 12, 4, 6, c(0x2a2a3a));
    fill_rect(img, ox + 3, 13, 2, 4, c(0xff4400));
    fill_rect(img, ox + 26, 12, 4, 6, c(0x2a2a3a));
    fill_rect(img, ox + 27, 13, 2, 4, c(0xff4400));

    // Triple engines
    fill_rect(img, ox + 8, 24, 5, 8, c(0x2a2a3a));
    fill_rect(img, ox + 14, 23, 4, 9, c(0x2a2a3a));
    fill_rect(img, ox + 19, 24, 5, 8, c(0x2a2a3a));
    fill_rect(img, ox + 9, 24, 3, 7, c(0x445566));
    fill_rect(img, ox + 15, 23, 2, 8, c(0x445566));
    fill_rect(img, ox + 20, 24, 3, 7, c(0x445566));

    // Engine glow (orange-red)
    fill_rect(img, ox + 9, 29, 3, 3, hex_to_rgba(0xff6600));
    fill_rect(img, ox + 15, 29, 2, 3, hex_to_rgba(0xff6600));
    fill_rect(img, ox + 20, 29, 3, 3, hex_to_rgba(0xff6600));
    fill_rect(img, ox + 10, 30, 1, 2, hex_to_rgba(0xffcc44));
    fill_rect(img, ox + 15, 30, 1, 2, hex_to_rgba(0xffcc44));
    fill_rect(img, ox + 21, 30, 1, 2, hex_to_rgba(0xffcc44));
}

/// Generate Void Wraith ship (32x32 spritesheet, 4 frames)
/// Exotic geometry, phase-shifted panels, rift energy core, asymmetric fins
pub fn generate_void_wraith() -> RgbaImage {
    let mut img: RgbaImage = ImageBuffer::new(128, 32);
    draw_void_wraith(&mut img, 0, 0, false);
    draw_void_wraith(&mut img, 32, -2, false);
    draw_void_wraith(&mut img, 64, 2, false);
    draw_void_wraith(&mut img, 96, 0, true);
    img
}

fn draw_void_wraith(img: &mut RgbaImage, ox: u32, tilt: i32, flash: bool) {
    let c = |hex: u32| -> Rgba<u8> {
        if flash { Rgba([255, 255, 255, 255]) } else { hex_to_rgba(hex) }
    };

    // Core hull (dark purple-black)
    fill_rect(img, ox + 12, 2, 8, 26, c(0x120820));
    fill_rect(img, ox + 11, 5, 10, 20, c(0x120820));
    fill_rect(img, ox + 10, 8, 12, 14, c(0x120820));

    // Phase-shifted panels (layered purple)
    fill_rect(img, ox + 13, 3, 6, 24, c(0x2a1044));
    fill_rect(img, ox + 12, 7, 8, 16, c(0x2a1044));
    // Inner glow panels
    fill_rect(img, ox + 14, 5, 4, 20, c(0x4a1866));
    fill_rect(img, ox + 13, 10, 6, 10, c(0x4a1866));

    // Rift energy core (bright center)
    fill_rect_i(img, ox as i32 + 14 + tilt, 11, 4, 6, c(0x9b30ff));
    if !flash {
        fill_rect_i(img, ox as i32 + 15 + tilt, 12, 2, 4, Rgba([200, 150, 255, 255]));
        fill_rect_i(img, ox as i32 + 15 + tilt, 13, 1, 2, Rgba([255, 255, 255, 255]));
    }

    // Nose (crystalline point)
    fill_rect_i(img, ox as i32 + 15 + tilt, 0, 2, 1, c(0xcc66ff));
    fill_rect_i(img, ox as i32 + 14 + tilt, 1, 4, 2, c(0x9b30ff));
    fill_rect_i(img, ox as i32 + 13 + tilt, 3, 6, 2, c(0x6a1899));

    // Cockpit (void eye)
    fill_rect_i(img, ox as i32 + 14 + tilt, 6, 4, 4, c(0xcc00ff));
    if !flash {
        fill_rect_i(img, ox as i32 + 15 + tilt, 7, 2, 2, Rgba([255, 200, 255, 255]));
    }

    // Left asymmetric fin (longer, angular)
    let lf: [(i32, u32); 12] = [
        (6, 6), (4, 7), (3, 7), (2, 7), (1, 8), (0, 8), (1, 7), (2, 6), (3, 5), (4, 4), (5, 3), (6, 2),
    ];
    for (i, &(x, w)) in lf.iter().enumerate() {
        if ox as i32 + x >= 0 {
            fill_rect(img, (ox as i32 + x) as u32, 8 + i as u32, w, 1, c(0x2a1044));
        }
    }
    // Inner glow
    for i in 0..6_u32 {
        fill_rect(img, ox + 5 - i.min(4), 9 + i, 3 + i.min(3), 1, c(0x4a1866));
    }

    // Right asymmetric fin (shorter, different shape)
    let rf: [(u32, u32); 10] = [
        (20, 6), (21, 6), (22, 6), (23, 7), (24, 7), (24, 6), (24, 5), (25, 4), (25, 3), (26, 2),
    ];
    for (i, &(x, w)) in rf.iter().enumerate() {
        fill_rect(img, ox + x, 9 + i as u32, w, 1, c(0x2a1044));
    }
    for i in 0..5_u32 {
        fill_rect(img, ox + 22 + i.min(3), 10 + i, 3, 1, c(0x4a1866));
    }

    // Rift energy trails (purple glow accents)
    fill_rect(img, ox + 1, 13, 2, 2, c(0x9b30ff));
    fill_rect(img, ox + 29, 12, 2, 2, c(0x9b30ff));
    // Phase flicker dots
    fill_rect(img, ox + 3, 10, 1, 1, c(0xcc66ff));
    fill_rect(img, ox + 27, 11, 1, 1, c(0xcc66ff));
    fill_rect(img, ox + 5, 17, 1, 1, c(0xcc66ff));
    fill_rect(img, ox + 25, 16, 1, 1, c(0xcc66ff));

    // Twin void engines (asymmetric widths)
    fill_rect(img, ox + 9, 24, 6, 8, c(0x120820));
    fill_rect(img, ox + 17, 23, 7, 9, c(0x120820));
    fill_rect(img, ox + 10, 24, 4, 7, c(0x2a1044));
    fill_rect(img, ox + 18, 23, 5, 8, c(0x2a1044));

    // Engine glow (purple-white)
    fill_rect(img, ox + 10, 29, 4, 3, hex_to_rgba(0x9b30ff));
    fill_rect(img, ox + 18, 29, 5, 3, hex_to_rgba(0x9b30ff));
    fill_rect(img, ox + 11, 30, 2, 2, hex_to_rgba(0xdd88ff));
    fill_rect(img, ox + 19, 30, 3, 2, hex_to_rgba(0xdd88ff));
    fill_rect(img, ox + 12, 31, 1, 1, Rgba([255, 255, 255, 255]));
    fill_rect(img, ox + 20, 31, 1, 1, Rgba([255, 255, 255, 255]));

    // Hull panel lines
    fill_rect(img, ox + 11, 14, 10, 1, c(0x0a0510));
    fill_rect(img, ox + 13, 7, 1, 14, c(0x0a0510));
    fill_rect(img, ox + 18, 7, 1, 14, c(0x0a0510));
}
