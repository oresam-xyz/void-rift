pub mod helpers;
pub mod portrait;
pub mod ships;

use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::{ImageBuffer, Rgba, RgbaImage};

use self::helpers::*;

/// Holds all generated texture handles
#[derive(Resource, Default)]
pub struct TextureHandles {
    pub player_ship: Option<Handle<Image>>,
    pub player_ship_layout: Option<Handle<TextureAtlasLayout>>,
    pub enemy_scout: Option<Handle<Image>>,
    pub enemy_gunship: Option<Handle<Image>>,
    pub boss_dreadnought: Option<Handle<Image>>,
    pub boss_layout: Option<Handle<TextureAtlasLayout>>,
    pub bullet_player: Option<Handle<Image>>,
    pub bullet_enemy: Option<Handle<Image>>,
    pub bullet_boss: Option<Handle<Image>>,
    pub powerup_sheet: Option<Handle<Image>>,
    pub powerup_layout: Option<Handle<TextureAtlasLayout>>,
    pub star_small: Option<Handle<Image>>,
    pub star_medium: Option<Handle<Image>>,
    pub star_large: Option<Handle<Image>>,
    pub explosion_sheet: Option<Handle<Image>>,
    pub explosion_layout: Option<Handle<TextureAtlasLayout>>,
    pub sector_node_idle: Option<Handle<Image>>,
    pub sector_node_active: Option<Handle<Image>>,
    pub sector_node_complete: Option<Handle<Image>>,
    pub sector_node_boss: Option<Handle<Image>>,
    pub particle: Option<Handle<Image>>,
    pub captain_cane_portrait: Option<Handle<Image>>,
    pub ship_falcon: Option<Handle<Image>>,
    pub ship_falcon_layout: Option<Handle<TextureAtlasLayout>>,
    pub ship_raptor: Option<Handle<Image>>,
    pub ship_raptor_layout: Option<Handle<TextureAtlasLayout>>,
    pub ship_void_wraith: Option<Handle<Image>>,
    pub ship_void_wraith_layout: Option<Handle<TextureAtlasLayout>>,
    pub generated: bool,
}

fn image_to_bevy(img: &RgbaImage) -> Image {
    Image::new(
        Extent3d {
            width: img.width(),
            height: img.height(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        img.as_raw().clone(),
        TextureFormat::Rgba8UnormSrgb,
        default(),
    )
}

pub fn generate_all_textures(
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
    handles: &mut TextureHandles,
) {
    // Player ship (4 frames, 32x32 each)
    let player = generate_player_ship();
    handles.player_ship = Some(images.add(image_to_bevy(&player)));
    let mut layout = TextureAtlasLayout::new_empty(UVec2::new(128, 32));
    for i in 0..4 {
        layout.add_texture(URect::new(i * 32, 0, (i + 1) * 32, 32));
    }
    handles.player_ship_layout = Some(layouts.add(layout));

    // Enemy scout
    let scout = generate_enemy_scout();
    handles.enemy_scout = Some(images.add(image_to_bevy(&scout)));

    // Enemy gunship
    let gunship = generate_enemy_gunship();
    handles.enemy_gunship = Some(images.add(image_to_bevy(&gunship)));

    // Boss dreadnought (2 frames, 48x48 each)
    let boss = generate_boss_dreadnought();
    handles.boss_dreadnought = Some(images.add(image_to_bevy(&boss)));
    let mut boss_layout = TextureAtlasLayout::new_empty(UVec2::new(96, 48));
    for i in 0..2 {
        boss_layout.add_texture(URect::new(i * 48, 0, (i + 1) * 48, 48));
    }
    handles.boss_layout = Some(layouts.add(boss_layout));

    // Bullets
    let bp = generate_bullet_player();
    handles.bullet_player = Some(images.add(image_to_bevy(&bp)));
    let be = generate_bullet_enemy();
    handles.bullet_enemy = Some(images.add(image_to_bevy(&be)));
    let bb = generate_bullet_boss();
    handles.bullet_boss = Some(images.add(image_to_bevy(&bb)));

    // Powerups (4 frames, 12x12 each)
    let pu = generate_powerup_sheet();
    handles.powerup_sheet = Some(images.add(image_to_bevy(&pu)));
    let mut pu_layout = TextureAtlasLayout::new_empty(UVec2::new(48, 12));
    for i in 0..4 {
        pu_layout.add_texture(URect::new(i * 12, 0, (i + 1) * 12, 12));
    }
    handles.powerup_layout = Some(layouts.add(pu_layout));

    // Stars
    let ss = generate_star_small();
    handles.star_small = Some(images.add(image_to_bevy(&ss)));
    let sm = generate_star_medium();
    handles.star_medium = Some(images.add(image_to_bevy(&sm)));
    let sl = generate_star_large();
    handles.star_large = Some(images.add(image_to_bevy(&sl)));

    // Explosions (6 frames, 16x16 each)
    let ex = generate_explosion_sheet();
    handles.explosion_sheet = Some(images.add(image_to_bevy(&ex)));
    let mut ex_layout = TextureAtlasLayout::new_empty(UVec2::new(96, 16));
    for i in 0..6 {
        ex_layout.add_texture(URect::new(i * 16, 0, (i + 1) * 16, 16));
    }
    handles.explosion_layout = Some(layouts.add(ex_layout));

    // Sector nodes
    let sni = generate_sector_node(0x1a1a1a, 0x4a5568);
    handles.sector_node_idle = Some(images.add(image_to_bevy(&sni)));
    let sna = generate_sector_node(0x004466, 0x00ffff);
    handles.sector_node_active = Some(images.add(image_to_bevy(&sna)));
    let snc = generate_sector_node(0x003311, 0x39ff14);
    handles.sector_node_complete = Some(images.add(image_to_bevy(&snc)));
    let snb = generate_sector_node(0x220000, 0xff2d55);
    handles.sector_node_boss = Some(images.add(image_to_bevy(&snb)));

    // Particle
    let part = generate_particle();
    handles.particle = Some(images.add(image_to_bevy(&part)));

    // Captain Cane portrait
    let cane = portrait::generate_captain_cane_portrait();
    handles.captain_cane_portrait = Some(images.add(image_to_bevy(&cane)));

    // Ship variants (Sparrow uses player_ship texture)
    let ship_layout_fn = || {
        let mut layout = TextureAtlasLayout::new_empty(UVec2::new(128, 32));
        for i in 0..4 {
            layout.add_texture(URect::new(i * 32, 0, (i + 1) * 32, 32));
        }
        layout
    };

    let falcon = ships::generate_falcon();
    handles.ship_falcon = Some(images.add(image_to_bevy(&falcon)));
    handles.ship_falcon_layout = Some(layouts.add(ship_layout_fn()));

    let raptor = ships::generate_raptor();
    handles.ship_raptor = Some(images.add(image_to_bevy(&raptor)));
    handles.ship_raptor_layout = Some(layouts.add(ship_layout_fn()));

    let void_wraith = ships::generate_void_wraith();
    handles.ship_void_wraith = Some(images.add(image_to_bevy(&void_wraith)));
    handles.ship_void_wraith_layout = Some(layouts.add(ship_layout_fn()));

    handles.generated = true;
}

// ── Player Ship ──────────────────────────────────────────────────────────────

fn draw_player_ship(img: &mut RgbaImage, ox: u32, tilt_x: i32, flash_hit: bool) {
    let s = |color: u32| -> Rgba<u8> {
        if flash_hit {
            let r = ((color >> 16) & 0xff) as u8;
            let g = ((color >> 8) & 0xff) as u8;
            let b = (color & 0xff) as u8;
            if (r, g, b) == (0xff, 0x88, 0x00) || (r, g, b) == (0xff, 0xcc, 0x44) {
                hex_to_rgba(color)
            } else {
                Rgba([255, 255, 255, 255])
            }
        } else {
            hex_to_rgba(color)
        }
    };

    // Dark hull spine
    let c = s(0x1a2a4a);
    fill_rect(img, ox + 13, 2, 6, 24, c);
    fill_rect(img, ox + 12, 4, 8, 20, c);
    fill_rect(img, ox + 11, 10, 10, 12, c);

    // Mid-blue surface
    let c = s(0x2255aa);
    fill_rect(img, ox + 14, 3, 4, 22, c);
    fill_rect(img, ox + 13, 6, 6, 16, c);

    // Nose
    let c = s(0x4499ff);
    fill_rect_i(img, (ox as i32) + 15 + tilt_x, 1, 2, 3, c);
    fill_rect_i(img, (ox as i32) + 14 + tilt_x, 3, 4, 2, c);

    // Cockpit
    let c = s(0x00ffff);
    fill_rect_i(img, (ox as i32) + 14 + tilt_x, 7, 4, 5, c);
    if !flash_hit {
        fill_rect_i(img, (ox as i32) + 15 + tilt_x, 7, 1, 2, Rgba([255, 255, 255, 255]));
    }

    // Left delta wing
    let c = s(0x1a2a4a);
    let lw_edge: [(u32, u32); 11] = [
        (5, 8), (4, 8), (3, 8), (2, 8), (1, 9), (2, 8), (3, 7), (4, 6), (5, 4), (6, 3), (7, 2),
    ];
    for (i, &(x, w)) in lw_edge.iter().enumerate() {
        fill_rect(img, ox + x, 10 + i as u32, w, 1, c);
    }
    let c = s(0x2255aa);
    let lw_inner: [(u32, u32); 6] = [(7, 4), (6, 4), (5, 4), (4, 4), (4, 4), (4, 3)];
    for (i, &(x, w)) in lw_inner.iter().enumerate() {
        fill_rect(img, ox + x, 10 + i as u32, w, 1, c);
    }

    // Right delta wing
    let c = s(0x1a2a4a);
    let rw_edge: [(u32, u32); 11] = [
        (19, 8), (20, 8), (21, 8), (22, 8), (22, 9), (22, 8), (22, 7), (22, 6), (22, 4), (23, 3), (24, 2),
    ];
    for (i, &(x, w)) in rw_edge.iter().enumerate() {
        fill_rect(img, ox + x, 10 + i as u32, w, 1, c);
    }
    let c = s(0x2255aa);
    let rw_inner: [(u32, u32); 6] = [(21, 4), (22, 4), (23, 4), (24, 4), (24, 4), (24, 3)];
    for (i, &(x, w)) in rw_inner.iter().enumerate() {
        fill_rect(img, ox + x, 10 + i as u32, w, 1, c);
    }

    // Wing-tip accent lights
    let c = s(0x4499ff);
    fill_rect(img, ox + 1, 14, 2, 2, c);
    fill_rect(img, ox + 29, 14, 2, 2, c);

    // Dual nacelles
    let c = s(0x1a2a4a);
    fill_rect(img, ox + 10, 22, 5, 8, c);
    fill_rect(img, ox + 17, 22, 5, 8, c);
    let c = s(0x2255aa);
    fill_rect(img, ox + 11, 22, 3, 7, c);
    fill_rect(img, ox + 18, 22, 3, 7, c);

    // Engine glow
    fill_rect(img, ox + 11, 28, 3, 3, Rgba([255, 136, 0, 255]));
    fill_rect(img, ox + 18, 28, 3, 3, Rgba([255, 136, 0, 255]));
    fill_rect(img, ox + 12, 29, 1, 2, Rgba([255, 204, 68, 255]));
    fill_rect(img, ox + 19, 29, 1, 2, Rgba([255, 204, 68, 255]));

    // Panel lines
    let c = s(0x0f1e38);
    fill_rect(img, ox + 11, 14, 10, 1, c);
    fill_rect(img, ox + 13, 8, 1, 12, c);
    fill_rect(img, ox + 18, 8, 1, 12, c);
}

fn generate_player_ship() -> RgbaImage {
    let mut img = ImageBuffer::new(128, 32);
    draw_player_ship(&mut img, 0, 0, false);   // idle
    draw_player_ship(&mut img, 32, -2, false);  // bank left
    draw_player_ship(&mut img, 64, 2, false);   // bank right
    draw_player_ship(&mut img, 96, 0, true);    // hit flash
    img
}

// ── Enemy Scout ──────────────────────────────────────────────────────────────

fn generate_enemy_scout() -> RgbaImage {
    let mut img = ImageBuffer::new(24, 24);

    // Dark base body
    fill_rect(&mut img, 5, 2, 14, 10, hex_to_rgba(0x1a0a0a));
    let nose: [(u32, u32); 8] = [(7, 10), (8, 8), (9, 6), (10, 4), (10, 4), (11, 2), (11, 2), (11, 2)];
    for (i, &(x, w)) in nose.iter().enumerate() {
        fill_rect(&mut img, x, 12 + i as u32, w, 1, hex_to_rgba(0x1a0a0a));
    }

    // Hull surface
    fill_rect(&mut img, 6, 3, 12, 8, hex_to_rgba(0xcc3300));
    let hull: [(u32, u32); 4] = [(8, 8), (9, 6), (10, 4), (11, 2)];
    for (i, &(x, w)) in hull.iter().enumerate() {
        fill_rect(&mut img, x, 11 + i as u32, w, 1, hex_to_rgba(0xcc3300));
    }

    // Left wing
    let lw: [(u32, u32); 6] = [(0, 6), (1, 5), (2, 4), (3, 3), (4, 2), (4, 2)];
    for (i, &(x, w)) in lw.iter().enumerate() {
        fill_rect(&mut img, x, 2 + i as u32, w, 1, hex_to_rgba(0x1a0a0a));
    }
    let li: [(u32, u32); 3] = [(1, 3), (2, 3), (3, 2)];
    for (i, &(x, w)) in li.iter().enumerate() {
        fill_rect(&mut img, x, 2 + i as u32, w, 1, hex_to_rgba(0xcc3300));
    }

    // Right wing
    let rw: [(u32, u32); 6] = [(18, 6), (18, 5), (18, 4), (18, 3), (18, 2), (18, 2)];
    for (i, &(x, w)) in rw.iter().enumerate() {
        fill_rect(&mut img, x, 2 + i as u32, w, 1, hex_to_rgba(0x1a0a0a));
    }
    let ri: [(u32, u32); 3] = [(20, 3), (19, 3), (19, 2)];
    for (i, &(x, w)) in ri.iter().enumerate() {
        fill_rect(&mut img, x, 2 + i as u32, w, 1, hex_to_rgba(0xcc3300));
    }

    // Engine ports
    fill_rect(&mut img, 6, 1, 3, 2, hex_to_rgba(0xff8800));
    fill_rect(&mut img, 10, 0, 4, 2, hex_to_rgba(0xff8800));
    fill_rect(&mut img, 15, 1, 3, 2, hex_to_rgba(0xff8800));
    fill_rect(&mut img, 7, 1, 1, 1, hex_to_rgba(0xffcc44));
    fill_rect(&mut img, 11, 0, 2, 1, hex_to_rgba(0xffcc44));
    fill_rect(&mut img, 16, 1, 1, 1, hex_to_rgba(0xffcc44));

    // Eye sensor
    fill_rect(&mut img, 10, 5, 4, 4, hex_to_rgba(0xff8800));
    fill_rect(&mut img, 11, 6, 2, 2, hex_to_rgba(0xff2200));
    fill_rect(&mut img, 11, 6, 1, 1, Rgba([255, 255, 255, 255]));

    // Panel line
    fill_rect(&mut img, 7, 8, 10, 1, hex_to_rgba(0x0d0505));

    img
}

// ── Enemy Gunship ────────────────────────────────────────────────────────────

fn generate_enemy_gunship() -> RgbaImage {
    let mut img = ImageBuffer::new(32, 32);

    // Dark base
    let dark = hex_to_rgba(0x111111);
    fill_rect(&mut img, 9, 2, 14, 24, dark);
    fill_rect(&mut img, 5, 6, 22, 14, dark);
    fill_rect(&mut img, 7, 4, 18, 18, dark);

    // Gunmetal surface
    let gm1 = hex_to_rgba(0x334433);
    let gm2 = hex_to_rgba(0x445544);
    fill_rect(&mut img, 10, 3, 12, 22, gm1);
    fill_rect(&mut img, 7, 7, 18, 12, gm1);
    fill_rect(&mut img, 11, 5, 10, 6, gm2);
    fill_rect(&mut img, 8, 10, 6, 6, gm2);
    fill_rect(&mut img, 18, 10, 6, 6, gm2);

    // Armor panel lines
    fill_rect(&mut img, 7, 9, 18, 1, dark);
    fill_rect(&mut img, 7, 19, 18, 1, dark);
    fill_rect(&mut img, 13, 3, 1, 20, dark);
    fill_rect(&mut img, 18, 3, 1, 20, dark);

    // Nose
    let nose_rows: [(u32, u32); 6] = [(12, 8), (13, 6), (13, 6), (14, 4), (14, 4), (15, 2)];
    for (i, &(x, w)) in nose_rows.iter().enumerate() {
        fill_rect(&mut img, x, 25 + i as u32, w, 1, gm1);
    }

    // Left weapon pod
    fill_rect(&mut img, 2, 10, 6, 8, dark);
    fill_rect(&mut img, 3, 11, 4, 6, gm1);
    fill_rect(&mut img, 1, 15, 2, 2, dark);
    fill_rect(&mut img, 2, 15, 1, 2, hex_to_rgba(0x00aa44));

    // Right weapon pod
    fill_rect(&mut img, 24, 10, 6, 8, dark);
    fill_rect(&mut img, 25, 11, 4, 6, gm1);
    fill_rect(&mut img, 29, 15, 2, 2, dark);
    fill_rect(&mut img, 29, 15, 1, 2, hex_to_rgba(0x00aa44));

    // Cooling vents
    fill_rect(&mut img, 8, 5, 4, 1, dark);
    fill_rect(&mut img, 8, 7, 4, 1, dark);
    fill_rect(&mut img, 20, 5, 4, 1, dark);
    fill_rect(&mut img, 20, 7, 4, 1, dark);

    // Red danger stripe
    fill_rect(&mut img, 10, 12, 12, 2, hex_to_rgba(0xaa2200));
    fill_rect(&mut img, 11, 12, 10, 1, hex_to_rgba(0xcc3300));

    // Engine array
    fill_rect(&mut img, 9, 0, 14, 3, dark);
    fill_rect(&mut img, 10, 0, 12, 2, gm1);
    let eng = hex_to_rgba(0xaa2200);
    fill_rect(&mut img, 10, 0, 3, 2, eng);
    fill_rect(&mut img, 14, 0, 4, 2, eng);
    fill_rect(&mut img, 19, 0, 3, 2, eng);
    let eng_hot = hex_to_rgba(0xcc3300);
    fill_rect(&mut img, 11, 0, 1, 1, eng_hot);
    fill_rect(&mut img, 15, 0, 2, 1, eng_hot);
    fill_rect(&mut img, 20, 0, 1, 1, eng_hot);

    // Green weapon status
    fill_rect(&mut img, 14, 13, 4, 4, hex_to_rgba(0x00aa44));
    fill_rect(&mut img, 15, 14, 2, 2, hex_to_rgba(0x00ff66));

    img
}

// ── Boss Dreadnought ─────────────────────────────────────────────────────────

fn generate_boss_dreadnought() -> RgbaImage {
    let w: u32 = 48;
    let mut img = ImageBuffer::new(w * 2, w);

    struct Palette {
        deep: u32, hull1: u32, hull2: u32, hull3: u32,
        _accent: u32, ring: u32, eng1: u32, eng2: u32,
        win: u32, barrel: u32,
    }

    let palettes = [
        Palette {
            deep: 0x0a0c14, hull1: 0x1c2038, hull2: 0x2a3050, hull3: 0x3a4468,
            _accent: 0x4466aa, ring: 0x2288cc, eng1: 0x334488, eng2: 0x4466aa,
            win: 0x4466aa, barrel: 0x2288cc,
        },
        Palette {
            deep: 0x140a0a, hull1: 0x381c1c, hull2: 0x502030, hull3: 0x683040,
            _accent: 0xaa2244, ring: 0xcc2244, eng1: 0xff4400, eng2: 0xff8800,
            win: 0xff6644, barrel: 0xff2244,
        },
    ];

    for (phase, p) in palettes.iter().enumerate() {
        let ox = (phase as u32) * w;

        // Massive body
        fill_rect(&mut img, ox + 10, 4, 28, 36, hex_to_rgba(p.deep));
        fill_rect(&mut img, ox + 4, 14, 40, 16, hex_to_rgba(p.deep));
        fill_rect(&mut img, ox + 7, 8, 34, 28, hex_to_rgba(p.deep));

        fill_rect(&mut img, ox + 11, 5, 26, 34, hex_to_rgba(p.hull1));
        fill_rect(&mut img, ox + 6, 15, 36, 14, hex_to_rgba(p.hull1));

        fill_rect(&mut img, ox + 13, 7, 22, 30, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 8, 17, 32, 10, hex_to_rgba(p.hull2));

        fill_rect(&mut img, ox + 16, 10, 16, 20, hex_to_rgba(p.hull3));
        fill_rect(&mut img, ox + 10, 19, 28, 6, hex_to_rgba(p.hull3));

        // Bridge tower
        fill_rect(&mut img, ox + 18, 4, 12, 12, hex_to_rgba(p.hull1));
        fill_rect(&mut img, ox + 19, 5, 10, 10, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 20, 6, 8, 8, hex_to_rgba(p.hull3));
        fill_rect(&mut img, ox + 21, 8, 2, 3, hex_to_rgba(p.win));
        fill_rect(&mut img, ox + 25, 8, 2, 3, hex_to_rgba(p.win));
        fill_rect(&mut img, ox + 21, 8, 1, 1, Rgba([255, 255, 255, 255]));
        fill_rect(&mut img, ox + 25, 8, 1, 1, Rgba([255, 255, 255, 255]));

        // Left weapon hardpoints
        fill_rect(&mut img, ox + 2, 13, 8, 6, hex_to_rgba(p.deep));
        fill_rect(&mut img, ox + 2, 22, 6, 4, hex_to_rgba(p.deep));
        fill_rect(&mut img, ox + 3, 14, 6, 4, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 3, 23, 4, 2, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 1, 16, 3, 1, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 1, 23, 2, 1, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 1, 16, 1, 1, hex_to_rgba(p.barrel));
        fill_rect(&mut img, ox + 1, 23, 1, 1, hex_to_rgba(p.barrel));

        // Right weapon hardpoints
        fill_rect(&mut img, ox + 38, 13, 8, 6, hex_to_rgba(p.deep));
        fill_rect(&mut img, ox + 40, 22, 6, 4, hex_to_rgba(p.deep));
        fill_rect(&mut img, ox + 39, 14, 6, 4, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 41, 23, 4, 2, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 44, 16, 3, 1, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 45, 23, 2, 1, hex_to_rgba(p.hull2));
        fill_rect(&mut img, ox + 45, 16, 1, 1, hex_to_rgba(p.barrel));
        fill_rect(&mut img, ox + 45, 23, 1, 1, hex_to_rgba(p.barrel));

        // Shield generator ring
        let ring = hex_to_rgba(p.ring);
        fill_rect(&mut img, ox + 12, 10, 4, 1, ring);
        fill_rect(&mut img, ox + 11, 11, 2, 1, ring);
        fill_rect(&mut img, ox + 10, 12, 1, 9, ring);
        fill_rect(&mut img, ox + 11, 21, 2, 1, ring);
        fill_rect(&mut img, ox + 12, 22, 4, 1, ring);
        fill_rect(&mut img, ox + 32, 10, 4, 1, ring);
        fill_rect(&mut img, ox + 35, 11, 2, 1, ring);
        fill_rect(&mut img, ox + 37, 12, 1, 9, ring);
        fill_rect(&mut img, ox + 35, 21, 2, 1, ring);
        fill_rect(&mut img, ox + 32, 22, 4, 1, ring);

        // Panel lines
        let deep = hex_to_rgba(p.deep);
        fill_rect(&mut img, ox + 4, 14, 40, 1, deep);
        fill_rect(&mut img, ox + 4, 30, 40, 1, deep);
        fill_rect(&mut img, ox + 10, 22, 28, 1, deep);
        fill_rect(&mut img, ox + 23, 4, 2, 36, deep);
        fill_rect(&mut img, ox + 10, 12, 5, 1, deep);
        fill_rect(&mut img, ox + 33, 12, 5, 1, deep);

        // Engine array
        fill_rect(&mut img, ox + 10, 0, 28, 6, deep);
        fill_rect(&mut img, ox + 11, 0, 26, 5, hex_to_rgba(p.hull1));
        let e1 = hex_to_rgba(p.eng1);
        fill_rect(&mut img, ox + 11, 0, 5, 4, e1);
        fill_rect(&mut img, ox + 18, 0, 5, 4, e1);
        fill_rect(&mut img, ox + 25, 0, 5, 4, e1);
        fill_rect(&mut img, ox + 32, 0, 5, 4, e1);
        let e2 = hex_to_rgba(p.eng2);
        fill_rect(&mut img, ox + 12, 0, 3, 3, e2);
        fill_rect(&mut img, ox + 19, 0, 3, 3, e2);
        fill_rect(&mut img, ox + 26, 0, 3, 3, e2);
        fill_rect(&mut img, ox + 33, 0, 3, 3, e2);

        // Nose
        let nose_rows: [(u32, u32); 7] = [(17, 14), (18, 12), (19, 10), (20, 8), (21, 6), (22, 4), (23, 2)];
        for (i, &(x, nw)) in nose_rows.iter().enumerate() {
            fill_rect(&mut img, ox + x, 38 + i as u32, nw, 1, hex_to_rgba(p.hull2));
        }
    }

    img
}

// ── Bullets ──────────────────────────────────────────────────────────────────

fn generate_bullet_player() -> RgbaImage {
    let mut img = ImageBuffer::new(4, 10);
    fill_rect(&mut img, 1, 0, 2, 10, hex_to_rgba(0x00ffff));
    fill_rect(&mut img, 1, 0, 2, 3, Rgba([255, 255, 255, 255]));
    img
}

fn generate_bullet_enemy() -> RgbaImage {
    let mut img = ImageBuffer::new(4, 10);
    fill_rect(&mut img, 1, 0, 2, 10, hex_to_rgba(0xff4400));
    fill_rect(&mut img, 1, 7, 2, 3, hex_to_rgba(0xffaa00));
    img
}

fn generate_bullet_boss() -> RgbaImage {
    let mut img = ImageBuffer::new(8, 12);
    // Diamond shape
    let c = hex_to_rgba(0xff00ff);
    for y in 0..12_i32 {
        for x in 0..8_i32 {
            // Diamond: |x-4| / 4 + |y-6| / 6 <= 1
            let dx = (x as f32 - 4.0).abs() / 4.0;
            let dy = (y as f32 - 6.0).abs() / 6.0;
            if dx + dy <= 1.0 {
                img.put_pixel(x as u32, y as u32, c);
            }
        }
    }
    // Center highlight
    fill_rect(&mut img, 3, 4, 2, 4, Rgba([255, 255, 255, 255]));
    img
}

// ── Powerups ─────────────────────────────────────────────────────────────────

fn generate_powerup_sheet() -> RgbaImage {
    let mut img = ImageBuffer::new(48, 12);
    let colors: [u32; 4] = [0xffdd00, 0x00ffff, 0x9b30ff, 0xff8800];

    for (i, &color) in colors.iter().enumerate() {
        let ox = (i as u32) * 12;
        let c = hex_to_rgba(color);
        fill_circle(&mut img, ox + 6, 6, 5, c);
        // Letter in center (simplified as a small dark pixel block)
        let dark = Rgba([0, 0, 0, 255]);
        fill_rect(&mut img, ox + 5, 4, 3, 3, dark);
    }

    img
}

// ── Stars ────────────────────────────────────────────────────────────────────

fn generate_star_small() -> RgbaImage {
    let mut img = ImageBuffer::new(2, 2);
    let c = Rgba([255, 255, 255, 153]); // 0.6 alpha
    fill_rect(&mut img, 0, 0, 2, 2, c);
    img
}

fn generate_star_medium() -> RgbaImage {
    let mut img = ImageBuffer::new(3, 3);
    let c = Rgba([200, 220, 255, 204]); // 0.8 alpha
    fill_rect(&mut img, 0, 0, 3, 3, c);
    img
}

fn generate_star_large() -> RgbaImage {
    let mut img = ImageBuffer::new(4, 4);
    fill_rect(&mut img, 0, 0, 4, 4, Rgba([255, 255, 255, 255]));
    let c = Rgba([200, 240, 255, 128]); // 0.5 alpha
    fill_rect(&mut img, 1, 0, 2, 4, c);
    fill_rect(&mut img, 0, 1, 4, 2, c);
    img
}

// ── Explosions ───────────────────────────────────────────────────────────────

fn generate_explosion_sheet() -> RgbaImage {
    let mut img = ImageBuffer::new(96, 16);
    let radii: [u32; 6] = [2, 4, 6, 7, 5, 3];
    let colors: [u32; 6] = [0xffffff, 0xffff00, 0xff8800, 0xff4400, 0xaa2200, 0x440000];
    let alphas: [u8; 6] = [255, 230, 204, 153, 102, 51];

    for (i, (&r, (&color, &alpha))) in radii.iter().zip(colors.iter().zip(alphas.iter())).enumerate() {
        let cx = (i as u32) * 16 + 8;
        let mut c = hex_to_rgba(color);
        c.0[3] = alpha;
        fill_circle(&mut img, cx, 8, r, c);
    }

    img
}

// ── Sector Nodes ─────────────────────────────────────────────────────────────

fn generate_sector_node(fill_color: u32, rim_color: u32) -> RgbaImage {
    let mut img = ImageBuffer::new(22, 22);
    let rim_r = ((rim_color >> 16) & 0xff) as u8;
    let rim_g = ((rim_color >> 8) & 0xff) as u8;
    let rim_b = (rim_color & 0xff) as u8;

    // Outer glow (radial gradient)
    for y in 0..22_u32 {
        for x in 0..22_u32 {
            let dx = x as f32 - 11.0;
            let dy = y as f32 - 11.0;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist >= 4.0 && dist <= 11.0 {
                let t = 1.0 - (dist - 4.0) / 7.0;
                let alpha = (t * 0.25 * 255.0) as u8;
                if alpha > 0 {
                    img.put_pixel(x, y, Rgba([rim_r, rim_g, rim_b, alpha]));
                }
            }
        }
    }

    // Fill circle
    fill_circle(&mut img, 11, 11, 9, hex_to_rgba(fill_color));

    // Rim stroke
    draw_circle_stroke(&mut img, 11, 11, 9, Rgba([rim_r, rim_g, rim_b, 255]));

    // Inner highlight
    fill_circle(&mut img, 9, 8, 3, Rgba([rim_r, rim_g, rim_b, 102]));

    img
}

// ── Particle ─────────────────────────────────────────────────────────────────

fn generate_particle() -> RgbaImage {
    let mut img = ImageBuffer::new(4, 4);
    fill_rect(&mut img, 0, 0, 4, 4, Rgba([255, 255, 255, 255]));
    img
}
