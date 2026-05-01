// Gretkina Hra — Alicorn Gemstone Hunt (2D GUI)
// Winged, horned horses hunt for emeralds and gemstones.

use macroquad::prelude::*;
use ::rand::Rng;

// ─── Layout ──────────────────────────────────────────────────────────────────

const MAP_W: usize = 32;
const MAP_H: usize = 20;
const TILE: f32 = 28.0;
const HUD_H: f32 = 80.0;

const NUM_EMERALDS: usize = 14;
const NUM_GEMS: usize = 20;
const NUM_WALLS: usize = 45;

fn window_conf() -> Conf {
    Conf {
        window_title: "Gretkina Hra — Alicorn Gemstone Hunt".to_string(),
        window_width: (MAP_W as f32 * TILE) as i32,
        window_height: (MAP_H as f32 * TILE + HUD_H) as i32,
        window_resizable: false,
        ..Default::default()
    }
}

// ─── Map ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Wall,
    Emerald,
    Gem,
}

fn build_map() -> ([[Cell; MAP_W]; MAP_H], usize, usize) {
    let mut map = [[Cell::Empty; MAP_W]; MAP_H];
    let mut rng = ::rand::thread_rng();

    for x in 0..MAP_W {
        map[0][x] = Cell::Wall;
        map[MAP_H - 1][x] = Cell::Wall;
    }
    for y in 0..MAP_H {
        map[y][0] = Cell::Wall;
        map[y][MAP_W - 1] = Cell::Wall;
    }

    let mut placed = 0;
    while placed < NUM_WALLS {
        let x = rng.gen_range(2..MAP_W - 2);
        let y = rng.gen_range(2..MAP_H - 2);
        if map[y][x] == Cell::Empty {
            map[y][x] = Cell::Wall;
            placed += 1;
        }
    }

    let (px, py) = (2usize, 2usize);
    map[py][px] = Cell::Empty;

    let mut placed = 0;
    while placed < NUM_EMERALDS {
        let x = rng.gen_range(1..MAP_W - 1);
        let y = rng.gen_range(1..MAP_H - 1);
        if map[y][x] == Cell::Empty && !(x == px && y == py) {
            map[y][x] = Cell::Emerald;
            placed += 1;
        }
    }

    let mut placed = 0;
    while placed < NUM_GEMS {
        let x = rng.gen_range(1..MAP_W - 1);
        let y = rng.gen_range(1..MAP_H - 1);
        if map[y][x] == Cell::Empty && !(x == px && y == py) {
            map[y][x] = Cell::Gem;
            placed += 1;
        }
    }

    (map, px, py)
}

fn count_treasure(map: &[[Cell; MAP_W]; MAP_H]) -> (usize, usize) {
    let mut e = 0;
    let mut g = 0;
    for row in map {
        for cell in row {
            match cell {
                Cell::Emerald => e += 1,
                Cell::Gem => g += 1,
                _ => {}
            }
        }
    }
    (e, g)
}

// ─── Alicorn ─────────────────────────────────────────────────────────────────

const TRAIL_LEN: usize = 10;

struct Alicorn {
    x: usize,
    y: usize,
    score: u32,
    emeralds: u32,
    gems: u32,
    steps: u32,
    anim_t: f32,
    trail: Vec<(usize, usize)>, // most recent last
}

impl Alicorn {
    fn new(x: usize, y: usize) -> Self {
        Alicorn { x, y, score: 0, emeralds: 0, gems: 0, steps: 0, anim_t: 0.0, trail: Vec::new() }
    }

    fn try_move(&mut self, dx: i32, dy: i32, map: &mut [[Cell; MAP_W]; MAP_H]) {
        let nx = self.x as i32 + dx;
        let ny = self.y as i32 + dy;
        if nx < 0 || ny < 0 || nx >= MAP_W as i32 || ny >= MAP_H as i32 {
            return;
        }
        let (nx, ny) = (nx as usize, ny as usize);
        if map[ny][nx] == Cell::Wall {
            return;
        }
        match map[ny][nx] {
            Cell::Emerald => {
                self.emeralds += 1;
                self.score += 50;
                map[ny][nx] = Cell::Empty;
            }
            Cell::Gem => {
                self.gems += 1;
                self.score += 20;
                map[ny][nx] = Cell::Empty;
            }
            _ => {}
        }
        self.trail.push((self.x, self.y));
        if self.trail.len() > TRAIL_LEN {
            self.trail.remove(0);
        }
        self.x = nx;
        self.y = ny;
        self.steps += 1;
    }
}

// ─── Drawing helpers ─────────────────────────────────────────────────────────

fn tc(x: usize, y: usize) -> (f32, f32) {
    (x as f32 * TILE + TILE * 0.5, y as f32 * TILE + TILE * 0.5)
}

fn draw_wall(x: usize, y: usize) {
    let tx = x as f32 * TILE;
    let ty = y as f32 * TILE;
    draw_rectangle(tx, ty, TILE, TILE, Color::from_rgba(55, 55, 75, 255));
    draw_rectangle(tx + 1.0, ty + 1.0, TILE - 2.0, 3.0, Color::from_rgba(100, 100, 130, 255));
    draw_rectangle(tx + 1.0, ty + 1.0, 3.0, TILE - 2.0, Color::from_rgba(90, 90, 120, 255));
}

fn draw_emerald(x: usize, y: usize, t: f32) {
    let (cx, cy) = tc(x, y);
    let pulse = 1.0 + 0.08 * (t * 2.5 + (x + y * 7) as f32).sin();
    let r = TILE * 0.34 * pulse;
    draw_poly(cx, cy, 4, r, std::f32::consts::FRAC_PI_4, Color::from_rgba(0, 210, 80, 255));
    draw_poly(cx - 1.5, cy - 1.5, 4, r * 0.45, std::f32::consts::FRAC_PI_4, Color::from_rgba(150, 255, 180, 200));
    draw_circle(cx, cy, r * 1.3, Color::from_rgba(0, 180, 80, 30));
}

fn draw_gem(x: usize, y: usize, t: f32) {
    let (cx, cy) = tc(x, y);
    let pulse = 1.0 + 0.07 * (t * 2.0 + (x * 3 + y) as f32).cos();
    let r = TILE * 0.30 * pulse;
    draw_poly(cx, cy, 6, r, 0.0, Color::from_rgba(220, 170, 0, 255));
    draw_poly(cx - 1.0, cy - 1.0, 6, r * 0.5, 0.0, Color::from_rgba(255, 235, 120, 220));
    draw_circle(cx, cy, r * 1.35, Color::from_rgba(200, 150, 0, 30));
}

fn draw_alicorn(x: usize, y: usize, t: f32) {
    let (cx, mut cy) = tc(x, y);
    cy += 2.0 * (t * 3.5).sin();

    // Large glow aura (scaled up with wing size)
    draw_circle(cx, cy, 28.0, Color::from_rgba(120, 180, 255, 18));
    draw_circle(cx, cy, 20.0, Color::from_rgba(160, 140, 255, 22));

    let flap = (t * 4.0).sin();

    // ── Left wing (big, 3 layers) ─────────────────────────────────────────
    // Outer primary feather sweep
    draw_triangle(
        Vec2::new(cx - 36.0, cy - 10.0 - flap * 6.0),
        Vec2::new(cx - 5.0,  cy + 5.0),
        Vec2::new(cx - 4.0,  cy - 10.0),
        Color::from_rgba(140, 100, 240, 200),
    );
    // Mid feather
    draw_triangle(
        Vec2::new(cx - 28.0, cy + 4.0 - flap * 4.0),
        Vec2::new(cx - 5.0,  cy + 5.0),
        Vec2::new(cx - 4.0,  cy - 10.0),
        Color::from_rgba(170, 130, 255, 180),
    );
    // Inner highlight feather
    draw_triangle(
        Vec2::new(cx - 20.0, cy - 2.0 - flap * 2.0),
        Vec2::new(cx - 5.0,  cy + 5.0),
        Vec2::new(cx - 4.0,  cy - 10.0),
        Color::from_rgba(210, 180, 255, 150),
    );
    // Wing edge shimmer
    draw_triangle(
        Vec2::new(cx - 36.0, cy - 10.0 - flap * 6.0),
        Vec2::new(cx - 28.0, cy + 4.0  - flap * 4.0),
        Vec2::new(cx - 5.0,  cy + 5.0),
        Color::from_rgba(230, 210, 255, 80),
    );

    // ── Right wing (big, 3 layers) ────────────────────────────────────────
    draw_triangle(
        Vec2::new(cx + 36.0, cy - 10.0 - flap * 6.0),
        Vec2::new(cx + 5.0,  cy + 5.0),
        Vec2::new(cx + 4.0,  cy - 10.0),
        Color::from_rgba(140, 100, 240, 200),
    );
    draw_triangle(
        Vec2::new(cx + 28.0, cy + 4.0 - flap * 4.0),
        Vec2::new(cx + 5.0,  cy + 5.0),
        Vec2::new(cx + 4.0,  cy - 10.0),
        Color::from_rgba(170, 130, 255, 180),
    );
    draw_triangle(
        Vec2::new(cx + 20.0, cy - 2.0 - flap * 2.0),
        Vec2::new(cx + 5.0,  cy + 5.0),
        Vec2::new(cx + 4.0,  cy - 10.0),
        Color::from_rgba(210, 180, 255, 150),
    );
    draw_triangle(
        Vec2::new(cx + 36.0, cy - 10.0 - flap * 6.0),
        Vec2::new(cx + 28.0, cy + 4.0  - flap * 4.0),
        Vec2::new(cx + 5.0,  cy + 5.0),
        Color::from_rgba(230, 210, 255, 80),
    );

    // Body
    draw_ellipse(cx - 1.0, cy + 2.0, 8.0, 6.0, 0.0, Color::from_rgba(210, 235, 255, 255));
    // Head
    draw_circle(cx + 5.0, cy - 3.0, 5.5, Color::from_rgba(225, 240, 255, 255));
    // Horn (bigger)
    draw_triangle(
        Vec2::new(cx + 5.0, cy - 22.0),
        Vec2::new(cx + 1.0, cy - 7.5),
        Vec2::new(cx + 9.0, cy - 7.5),
        Color::from_rgba(255, 215, 50, 255),
    );
    // horn mid sheen
    draw_triangle(
        Vec2::new(cx + 5.0, cy - 21.5),
        Vec2::new(cx + 3.5, cy - 9.0),
        Vec2::new(cx + 6.5, cy - 9.0),
        Color::from_rgba(255, 245, 180, 210),
    );
    // horn tip sparkle
    draw_circle(cx + 5.0, cy - 22.0, 1.8, Color::from_rgba(255, 255, 220, 200));
    // Eye
    draw_circle(cx + 7.0, cy - 4.5, 1.2, Color::from_rgba(60, 80, 160, 255));
    // Legs
    draw_line(cx - 3.0, cy + 6.0, cx - 3.5, cy + 11.5, 2.0, Color::from_rgba(200, 225, 255, 255));
    draw_line(cx + 1.0, cy + 6.0, cx + 0.5, cy + 11.5, 2.0, Color::from_rgba(200, 225, 255, 255));
}

// ─── Rainbow trail ─────────────────────────────────────────────────────────────

const RAINBOW: [(u8, u8, u8); 7] = [
    (255, 60,  60),   // red
    (255, 160, 30),   // orange
    (255, 240, 30),   // yellow
    (60,  220, 60),   // green
    (40,  160, 255),  // blue
    (120, 60,  255),  // indigo
    (220, 80,  255),  // violet
];

fn draw_trail(trail: &[(usize, usize)]) {
    let n = trail.len();
    for (i, &(tx, ty)) in trail.iter().enumerate() {
        // oldest = index 0, newest = index n-1
        let age = n - 1 - i;               // 0 = newest, n-1 = oldest
        let alpha = (1.0 - age as f32 / TRAIL_LEN as f32) * 180.0;
        let (cx, cy) = tc(tx, ty);
        let color_idx = (i + age) % RAINBOW.len();
        let (r, g, b) = RAINBOW[color_idx];
        let radius = 5.0 + 4.0 * (1.0 - age as f32 / TRAIL_LEN as f32);
        draw_circle(cx, cy, radius, Color::from_rgba(r, g, b, alpha as u8));
        // inner bright core
        draw_circle(cx, cy, radius * 0.4, Color::from_rgba(255, 255, 255, (alpha * 0.6) as u8));
    }
}

// ─── HUD ─────────────────────────────────────────────────────────────────────

fn draw_hud(alicorn: &Alicorn, total_e: usize, total_g: usize, won: bool) {
    let hy = MAP_H as f32 * TILE;
    let hw = MAP_W as f32 * TILE;
    draw_rectangle(0.0, hy, hw, HUD_H, Color::from_rgba(18, 18, 38, 255));
    draw_line(0.0, hy, hw, hy, 2.0, Color::from_rgba(90, 90, 150, 255));

    if won {
        draw_text("** VICTORY!  ALL GEMS COLLECTED! **", 14.0, hy + 30.0, 24.0, Color::from_rgba(255, 220, 50, 255));
        draw_text(
            &format!("Final Score: {}   Steps: {}", alicorn.score, alicorn.steps),
            14.0, hy + 58.0, 20.0, Color::from_rgba(200, 200, 255, 255),
        );
    } else {
        draw_poly(30.0, hy + 22.0, 4, 8.0, std::f32::consts::FRAC_PI_4, Color::from_rgba(0, 210, 80, 255));
        draw_text(&format!("{}/{total_e}", alicorn.emeralds), 44.0, hy + 28.0, 22.0, Color::from_rgba(0, 230, 90, 255));
        draw_poly(130.0, hy + 22.0, 6, 8.0, 0.0, Color::from_rgba(220, 170, 0, 255));
        draw_text(&format!("{}/{total_g}", alicorn.gems), 144.0, hy + 28.0, 22.0, Color::from_rgba(255, 220, 50, 255));
        draw_text(&format!("Score: {}", alicorn.score), 240.0, hy + 28.0, 22.0, Color::from_rgba(180, 140, 255, 255));
        draw_text(&format!("Steps: {}", alicorn.steps), 420.0, hy + 28.0, 22.0, Color::from_rgba(160, 200, 255, 255));
        draw_text("WASD / Arrow keys to move  |  ESC to quit", 12.0, hy + 62.0, 17.0, Color::from_rgba(100, 100, 150, 255));
    }
}

// ─── Victory overlay ─────────────────────────────────────────────────────────

fn draw_victory_overlay(alicorn: &Alicorn, t: f32) {
    let w = screen_width();
    let h = screen_height();
    draw_rectangle(0.0, 0.0, w, h, Color::from_rgba(0, 0, 20, 200));

    // Sparkles (deterministic pseudo-random positions)
    let mut seed = 1u32;
    for i in 0..30u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let sx = (seed % 1000) as f32 / 1000.0 * w;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let sy = (seed % 1000) as f32 / 1000.0 * h;
        let phase = i as f32 * 0.7;
        let r = 3.0 + 2.0 * (t * 3.0 + phase).sin();
        draw_poly(sx, sy, 4, r, (t + phase) % std::f32::consts::TAU, Color::from_rgba(255, 220, 80, 180));
    }

    let pw = 460.0f32;
    let ph = 180.0f32;
    let px = (w - pw) / 2.0;
    let py = (h - ph) / 2.0;
    draw_rectangle(px, py, pw, ph, Color::from_rgba(20, 20, 50, 240));
    draw_rectangle_lines(px, py, pw, ph, 3.0, Color::from_rgba(180, 140, 255, 255));
    draw_text("THE ALICORN TRIUMPHS!", px + 30.0, py + 46.0, 28.0, Color::from_rgba(255, 220, 50, 255));
    draw_text("All emeralds and gems collected!", px + 30.0, py + 82.0, 20.0, Color::from_rgba(0, 220, 90, 255));
    draw_text(
        &format!("Final Score: {}     Steps: {}", alicorn.score, alicorn.steps),
        px + 30.0, py + 114.0, 20.0, Color::from_rgba(200, 200, 255, 255),
    );
    draw_text("Press ESC to exit", px + 30.0, py + 152.0, 18.0, Color::from_rgba(130, 130, 180, 255));
}

// ─── Main ────────────────────────────────────────────────────────────────────

#[macroquad::main(window_conf)]
async fn main() {
    let (mut map, px, py) = build_map();
    let (total_e, total_g) = count_treasure(&map);
    let mut alicorn = Alicorn::new(px, py);
    let mut won = false;
    let mut move_timer = 0.0f32;
    const MOVE_DELAY: f32 = 0.13;

    loop {
        let dt = get_frame_time();
        alicorn.anim_t += dt;
        move_timer = (move_timer - dt).max(0.0);

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if !won && move_timer == 0.0 {
            let mut moved = false;
            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
                alicorn.try_move(0, -1, &mut map);
                moved = true;
            } else if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
                alicorn.try_move(0, 1, &mut map);
                moved = true;
            } else if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
                alicorn.try_move(-1, 0, &mut map);
                moved = true;
            } else if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
                alicorn.try_move(1, 0, &mut map);
                moved = true;
            }
            if moved {
                move_timer = MOVE_DELAY;
            }
            if alicorn.emeralds as usize == total_e && alicorn.gems as usize == total_g {
                won = true;
            }
        }

        // ── Render ──────────────────────────────────────────────────────────
        clear_background(Color::from_rgba(14, 14, 28, 255));

        // Grid dots
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let (cx, cy) = tc(x, y);
                draw_circle(cx, cy, 0.8, Color::from_rgba(35, 35, 55, 255));
            }
        }

        // Map
        let t = alicorn.anim_t;
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                match map[y][x] {
                    Cell::Wall    => draw_wall(x, y),
                    Cell::Emerald => draw_emerald(x, y, t),
                    Cell::Gem     => draw_gem(x, y, t),
                    Cell::Empty   => {}
                }
            }
        }

        draw_trail(&alicorn.trail);
        draw_alicorn(alicorn.x, alicorn.y, t);
        draw_hud(&alicorn, total_e, total_g, won);

        if won {
            draw_victory_overlay(&alicorn, t);
        }

        next_frame().await;
    }
}
