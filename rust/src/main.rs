use macroquad::prelude::*;

const WORLD_W: f32 = 9000.0;
const GROUND_Y: f32 = 640.0;

const GRAVITY: f32 = 0.9;
const MAX_FALL: f32 = 22.0;

const PLAYER_W: f32 = 34.0;
const PLAYER_H: f32 = 58.0;
const PLAYER_HP: f32 = 100.0;
const PLAYER_SPEED: f32 = 5.2;
const SPRINT_MULT: f32 = 2.1;
const JUMP_VEL: f32 = -16.5;
const MAX_JUMPS: i32 = 3;
const SLAM_VEL: f32 = 26.0;
const SLAM_RADIUS: f32 = 150.0;
const SLAM_DAMAGE: f32 = 45.0;
const TK_RANGE: f32 = 260.0;
const THROW_SPEED: f32 = 26.0;
const BLAST_COOLDOWN: i32 = 18;
const BLAST_DAMAGE: f32 = 22.0;
const BLAST_SPEED: f32 = 15.0;
const INVULN_FRAMES: i32 = 45;

const TROOPER_HP: f32 = 55.0;
const TROOPER_SPEED: f32 = 1.7;
const TROOPER_SHOOT_CD: i32 = 90;
const DRONE_HP: f32 = 30.0;
const DRONE_SPEED: f32 = 3.4;
const WARDEN_HP: f32 = 420.0;
const WARDEN_SPEED: f32 = 2.6;
const WARDEN_DASH_SPEED: f32 = 14.0;
const WARDEN_KILLS: i32 = 10;
const WARDENS_BEFORE_FINALE: i32 = 3;
const ZINYAK_HP: f32 = 1500.0;
const ZINYAK_DAMAGE: f32 = 16.0;

const CLUSTERS_PER_LEVEL: i32 = 50;
const LEVEL_HEAL: f32 = 25.0;

const CITY_SEED: u64 = 20130820;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

struct Pal {
    sky_top: Color,
    sky_bottom: Color,
    ground: Color,
    ground_line: Color,
    building: Color,
    building_dark: Color,
    window: Color,
    window_lit: Color,
    edge: Color,
    grid: Color,
    grid2: Color,
    skyline1: Color,
    skyline2: Color,
    snow_roof: Color,
    snow: bool,
}

fn winter_pal() -> Pal {
    Pal {
        sky_top: rgb(14, 22, 44),
        sky_bottom: rgb(72, 104, 148),
        ground: rgb(222, 232, 244),
        ground_line: rgb(150, 195, 235),
        building: rgb(52, 58, 82),
        building_dark: rgb(40, 44, 66),
        window: rgb(255, 214, 130),
        window_lit: rgb(130, 200, 255),
        edge: rgb(200, 225, 250),
        grid: rgb(110, 150, 200),
        grid2: rgb(90, 125, 175),
        skyline1: rgb(26, 34, 58),
        skyline2: rgb(38, 48, 76),
        snow_roof: rgb(240, 246, 255),
        snow: true,
    }
}

fn classic_pal() -> Pal {
    Pal {
        sky_top: rgb(24, 10, 48),
        sky_bottom: rgb(88, 24, 120),
        ground: rgb(30, 20, 55),
        ground_line: rgb(170, 90, 255),
        building: rgb(42, 28, 74),
        building_dark: rgb(30, 20, 55),
        window: rgb(255, 210, 120),
        window_lit: rgb(120, 220, 255),
        edge: rgb(200, 120, 255),
        grid: rgb(90, 40, 150),
        grid2: rgb(70, 30, 120),
        skyline1: rgb(20, 12, 42),
        skyline2: rgb(32, 20, 54),
        snow_roof: rgb(200, 120, 255),
        snow: false,
    }
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407))
    }
    fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn range_i(&mut self, a: i32, b: i32) -> i32 {
        a + (self.next_u32() as i32 % (b - a).max(1))
    }
    fn range_f(&mut self, a: f32, b: f32) -> f32 {
        a + (self.next_u32() as f32 / u32::MAX as f32) * (b - a)
    }
    fn chance(&mut self, p: f32) -> bool {
        (self.next_u32() as f32 / u32::MAX as f32) < p
    }
}

#[derive(Clone, Copy)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl R {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        R { x, y, w, h }
    }
    fn right(&self) -> f32 {
        self.x + self.w
    }
    fn bottom(&self) -> f32 {
        self.y + self.h
    }
    fn cx(&self) -> f32 {
        self.x + self.w * 0.5
    }
    fn cy(&self) -> f32 {
        self.y + self.h * 0.5
    }
    fn hits(&self, o: &R) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

struct Building {
    body: R,
    roof: R,
    color: Color,
    edge: Color,
    roof_color: Color,
    windows: Vec<(f32, f32, Color)>,
}

struct City {
    buildings: Vec<Building>,
    platforms: Vec<R>,
    world_w: f32,
    pal: Pal,
}

impl City {
    fn new(theme: u8) -> Self {
        let pal = if theme == 0 { winter_pal() } else { classic_pal() };
        let mut rng = Rng::new(CITY_SEED);
        let mut buildings = Vec::new();
        let mut platforms = vec![R::new(0.0, GROUND_Y, WORLD_W, 200.0)];
        let mut x = 300.0;
        while x < WORLD_W - 400.0 {
            let w = rng.range_i(180, 420) as f32;
            let body_h = rng.range_i(160, 420) as f32;
            let body = R::new(x, GROUND_Y - body_h, w, body_h);
            let roof = R::new(x - 6.0, GROUND_Y - body_h - 8.0, w + 12.0, 10.0);
            let color = if rng.chance(0.7) { pal.building } else { pal.building_dark };
            let mut windows = Vec::new();
            let mut wy = body.y + 24.0;
            while wy < GROUND_Y - 30.0 {
                let mut wx = body.x + 14.0;
                while wx < body.right() - 24.0 {
                    let r: f32 = rng.range_f(0.0, 1.0);
                    if r < 0.35 {
                        windows.push((wx, wy, pal.window));
                    } else if r < 0.5 {
                        windows.push((wx, wy, pal.window_lit));
                    }
                    wx += 34.0;
                }
                wy += 42.0;
            }
            buildings.push(Building {
                body,
                roof,
                color,
                edge: pal.edge,
                roof_color: pal.snow_roof,
                windows,
            });
            platforms.push(roof);
            x += w + (150 + rng.range_i(0, 160)) as f32;
        }
        City {
            world_w: x + 200.0,
            buildings,
            platforms,
            pal,
        }
    }

    fn draw_background(&self, cam: f32) {
        let h = screen_height();
        for y in 0..(h as i32) {
            let t = y as f32 / h;
            let c = Color::new(
                self.pal.sky_top.r + (self.pal.sky_bottom.r - self.pal.sky_top.r) * t,
                self.pal.sky_top.g + (self.pal.sky_bottom.g - self.pal.sky_top.g) * t,
                self.pal.sky_top.b + (self.pal.sky_bottom.b - self.pal.sky_top.b) * t,
                1.0,
            );
            draw_line(0.0, y as f32, screen_width(), y as f32, 1.0, c);
        }
        let parallax = |cam: f32, k: f32, color: Color, snow: bool| {
            let seed = 12345u64.wrapping_add((k * 1000.0) as u64);
            let mut rng = Rng::new(seed);
            let mut bx = -((cam * k) % 260.0) - 260.0;
            while bx < screen_width() + 220.0 {
                let w = 90.0 + (rng.next_u32() % 130) as f32;
                let hh = 80.0 + (rng.next_u32() % 300) as f32 * (1.0 - k * 0.3);
                let y = GROUND_Y - hh;
                draw_rectangle(bx, y, w, hh + 200.0, color);
                if snow {
                    draw_rectangle(bx, y, w, 5.0, winter_pal().snow_roof);
                }
                bx += w + 8.0 + (rng.next_u32() % 50) as f32;
            }
        };
        parallax(cam, 0.3, self.pal.skyline1, self.pal.snow);
        parallax(cam, 0.6, self.pal.skyline2, self.pal.snow);
        let grid_y = GROUND_Y + 40.0;
        let mut gx = -(cam % 60.0);
        while gx < screen_width() + 60.0 {
            draw_line(gx, grid_y, gx + 40.0, h, 1.0, self.pal.grid);
            gx += 60.0;
        }
        let mut gy = grid_y;
        while gy < h {
            draw_line(0.0, gy, screen_width(), gy, 1.0, self.pal.grid2);
            gy += 30.0;
        }
    }

    fn draw(&self, cam: f32) {
        for b in &self.buildings {
            let x = b.body.x - cam;
            if x > screen_width() + 40.0 || x + b.body.w < -40.0 {
                continue;
            }
            draw_rectangle(x, b.body.y, b.body.w, b.body.h, b.color);
            draw_rectangle_lines(x, b.body.y, b.body.w, b.body.h, 2.0, b.edge);
            for (wx, wy, c) in &b.windows {
                let px = wx - cam;
                if -10.0 <= px && px <= screen_width() {
                    draw_rectangle(px, *wy, 16.0, 20.0, *c);
                }
            }
            let ex = b.roof.x - cam;
            draw_rectangle(ex, b.roof.y, b.roof.w, b.roof.h, b.edge);
            if self.pal.snow {
                draw_rectangle(ex, b.roof.y - 5.0, b.roof.w, 7.0, b.roof_color);
            }
        }
        let gy = GROUND_Y;
        draw_rectangle(-cam, gy, self.world_w, 200.0, self.pal.ground);
        draw_line(-cam, gy, self.world_w - cam, gy, 4.0, self.pal.ground_line);
        if self.pal.snow {
            let mut rng = Rng::new(99);
            let mut gx = -(cam % 90.0) - 90.0;
            while gx < screen_width() + 90.0 {
                let w = 30.0 + (rng.next_u32() % 40) as f32;
                let hh = 6.0 + (rng.next_u32() % 8) as f32;
                draw_ellipse(gx, gy - hh * 0.5, w * 0.5, hh * 0.5, 0.0, self.pal.snow_roof);
                gx += 90.0;
            }
        }
    }
}

struct Flake {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    ph: f32,
    depth: f32,
}

struct Snow {
    flakes: Vec<Flake>,
}

impl Snow {
    fn new() -> Self {
        let mut rng = Rng::new(777);
        let mut flakes = Vec::new();
        for _ in 0..140 {
            flakes.push(Flake {
                x: rng.range_f(0.0, screen_width()),
                y: rng.range_f(0.0, screen_height()),
                vx: rng.range_f(-0.4, 0.8),
                vy: rng.range_f(1.2, 3.2),
                r: rng.range_i(1, 3) as f32,
                ph: rng.range_f(0.0, 6.28),
                depth: rng.range_f(0.2, 1.0),
            });
        }
        Snow { flakes }
    }
    fn update(&mut self, cam_dx: f32) {
        for f in self.flakes.iter_mut() {
            f.ph += 0.03;
            f.x += f.vx + f.depth * 0.5 - cam_dx * f.depth * 0.12;
            f.y += f.vy * (0.4 + f.depth);
            if f.y > screen_height() {
                f.y = -4.0;
                f.x = rand::gen_range(0.0, screen_width());
            }
            if f.x < 0.0 {
                f.x += screen_width() + 8.0;
            }
            if f.x > screen_width() + 8.0 {
                f.x -= screen_width() + 8.0;
            }
        }
    }
    fn draw(&self) {
        for f in &self.flakes {
            let sway = f.ph.sin() * f.depth * 1.5;
            draw_circle(f.x + sway, f.y, f.r, rgb(235, 244, 255));
        }
    }
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    color: Color,
    life: i32,
    max_life: i32,
    size: f32,
    gravity: f32,
}

struct Particles {
    list: Vec<Particle>,
}

impl Particles {
    fn new() -> Self {
        Particles { list: Vec::new() }
    }
    fn burst(&mut self, x: f32, y: f32, count: i32, color: Color, speed: f32, life: i32) {
        for _ in 0..count {
            let a = rand::gen_range(0.0, std::f32::consts::TAU);
            let v = rand::gen_range(speed * 0.3, speed);
            self.list.push(Particle {
                x,
                y,
                vx: a.cos() * v,
                vy: a.sin() * v - 1.0,
                color,
                life: (life as f32 * rand::gen_range(0.6, 1.2)) as i32,
                max_life: life,
                size: 4.0,
                gravity: 0.15,
            });
        }
    }
    fn trail(&mut self, x: f32, y: f32, color: Color) {
        self.list.push(Particle {
            x,
            y,
            vx: rand::gen_range(-0.5, 0.5),
            vy: rand::gen_range(-0.5, 0.5),
            color,
            life: 18,
            max_life: 18,
            size: 5.0,
            gravity: 0.0,
        });
    }
    fn ring(&mut self, x: f32, y: f32, color: Color, count: i32, speed: f32) {
        for i in 0..count {
            let a = i as f32 / count as f32 * std::f32::consts::TAU;
            self.list.push(Particle {
                x,
                y,
                vx: a.cos() * speed,
                vy: a.sin() * speed * 0.6,
                color,
                life: 24,
                max_life: 24,
                size: 5.0,
                gravity: 0.05,
            });
        }
    }
    fn update(&mut self) {
        for p in self.list.iter_mut() {
            p.x += p.vx;
            p.y += p.vy;
            p.vy += p.gravity;
            p.life -= 1;
        }
        self.list.retain(|p| p.life > 0);
    }
    fn draw(&self, cam: f32) {
        for p in &self.list {
            let k = p.life as f32 / p.max_life as f32;
            draw_circle(p.x - cam, p.y, (p.size * k).max(1.0), p.color);
        }
    }
}

struct Shot {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    damage: f32,
    friendly: bool,
    life: i32,
    dead: bool,
}

impl Shot {
    fn rect(&self) -> R {
        R::new(self.x - 6.0, self.y - 6.0, 12.0, 12.0)
    }
    fn update(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
        self.life -= 1;
        if self.life <= 0 || self.y > GROUND_Y + 50.0 {
            self.dead = true;
        }
    }
    fn draw(&self, cam: f32) {
        let c = if self.friendly { rgb(140, 120, 255) } else { rgb(255, 90, 90) };
        draw_circle(self.x - cam, self.y, 6.0, c);
        draw_circle(self.x - cam, self.y, 3.0, rgb(255, 255, 255));
    }
}

struct Cluster {
    x: f32,
    y: f32,
    base_y: f32,
    t: f32,
    dead: bool,
}

impl Cluster {
    fn new(x: f32, y: f32) -> Self {
        Cluster {
            x,
            y,
            base_y: y,
            t: rand::gen_range(0.0, 6.28),
            dead: false,
        }
    }
    fn update(&mut self) {
        self.t += 0.08;
        self.y = self.base_y + self.t.sin() * 6.0;
    }
    fn draw(&self, cam: f32) {
        let (px, py) = (self.x - cam, self.y);
        draw_rectangle(px - 12.0, py - 12.0, 24.0, 24.0, rgb(60, 160, 190));
        draw_rectangle(px - 7.0, py - 7.0, 14.0, 14.0, rgb(120, 240, 255));
        draw_rectangle(px - 3.0, py - 3.0, 6.0, 6.0, rgb(255, 255, 255));
    }
}

struct Prop {
    r: R,
    vx: f32,
    vy: f32,
    color: Color,
    held: bool,
    thrown: bool,
    dead: bool,
    spin: f32,
}

impl Prop {
    fn update(&mut self, platforms: &[R]) {
        if self.held {
            return;
        }
        if self.thrown {
            self.r.x += self.vx;
            self.r.y += self.vy;
            self.vy += 0.5;
            self.spin += self.vx * 0.02;
            for p in platforms {
                if self.r.hits(p) && self.vy > 0.0 {
                    self.thrown = false;
                    self.r.y = p.y - self.r.h;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    self.dead = true;
                }
            }
            if self.r.y > GROUND_Y + 100.0 {
                self.dead = true;
            }
            if self.vx.abs() < 0.5 && self.vy.abs() < 0.5 {
                self.thrown = false;
            }
        }
    }
    fn draw(&self, cam: f32) {
        let x = self.r.x - cam;
        if self.held || self.thrown {
            draw_rectangle_ex(
                x + self.r.w * 0.5 - self.r.w * 0.5,
                self.r.cy() - self.r.h * 0.5,
                self.r.w,
                self.r.h,
                DrawRectangleParams {
                    offset: vec2(0.5, 0.5),
                    rotation: self.spin,
                    color: self.color,
                    ..Default::default()
                },
            );
            draw_circle(x + self.r.w * 0.5, self.r.cy(), self.r.w * 0.5 + 10.0, rgb(200, 120, 255));
        } else {
            draw_rectangle(x, self.r.y, self.r.w, self.r.h, self.color);
        }
    }
}

struct Player {
    r: R,
    vx: f32,
    vy: f32,
    on_ground: bool,
    facing: f32,
    hp: f32,
    jumps_left: i32,
    sprinting: bool,
    slamming: bool,
    slam_landed: bool,
    invuln: i32,
    blast_cd: i32,
    held: Option<usize>,
    anim: f32,
    dead: bool,
}

impl Player {
    fn new(x: f32, y: f32) -> Self {
        Player {
            r: R::new(x, y, PLAYER_W, PLAYER_H),
            vx: 0.0,
            vy: 0.0,
            on_ground: false,
            facing: 1.0,
            hp: PLAYER_HP,
            jumps_left: MAX_JUMPS,
            sprinting: false,
            slamming: false,
            slam_landed: false,
            invuln: 0,
            blast_cd: 0,
            held: None,
            anim: 0.0,
            dead: false,
        }
    }
    fn take_damage(&mut self, amount: f32, particles: &mut Particles) {
        if self.invuln > 0 || self.dead {
            return;
        }
        self.hp -= amount;
        self.invuln = INVULN_FRAMES;
        particles.burst(self.r.cx(), self.r.cy(), 12, rgb(255, 80, 80), 4.0, 24);
        if self.hp <= 0.0 {
            self.hp = 0.0;
            self.dead = true;
        }
    }
    fn move_and_collide(&mut self, platforms: &[R], world_w: f32) {
        self.r.x += self.vx;
        for p in platforms {
            if self.r.hits(p) {
                if self.vx > 0.0 {
                    self.r.x = p.x - self.r.w;
                } else if self.vx < 0.0 {
                    self.r.x = p.right();
                }
                self.vx = 0.0;
            }
        }
        self.r.y += self.vy;
        self.on_ground = false;
        for p in platforms {
            if self.r.hits(p) {
                if self.vy > 0.0 {
                    self.r.y = p.y - self.r.h;
                    if self.slamming {
                        self.slamming = false;
                        self.slam_landed = true;
                    }
                    self.on_ground = true;
                    self.vy = 0.0;
                } else if self.vy < 0.0 {
                    self.r.y = p.bottom();
                    self.vy = 0.0;
                }
            }
        }
        if self.r.x < 0.0 {
            self.r.x = 0.0;
            self.vx = 0.0;
        }
        if self.r.right() > world_w {
            self.r.x = world_w - self.r.w;
            self.vx = 0.0;
        }
    }
    fn draw(&self, cam: f32) {
        if self.invuln > 0 && (self.invuln / 4) % 2 == 0 {
            return;
        }
        let x = self.r.x - cam;
        let y = self.r.y;
        let w = self.r.w;
        let cx = x + w * 0.5;
        if self.sprinting {
            draw_ellipse(cx, self.r.cy(), w + 13.0, self.r.h * 0.65 + 13.0, 0.0, rgb(120, 60, 180));
        }
        draw_rectangle(cx - 1.0, y - 4.0, 18.0, 12.0, rgb(20, 15, 25));
        draw_rectangle(cx - 9.0, y + 2.0, 18.0, 18.0, rgb(240, 190, 150));
        draw_rectangle(cx - 11.0, y + 20.0, 22.0, 22.0, rgb(160, 40, 200));
        draw_rectangle_lines(cx - 11.0, y + 20.0, 22.0, 22.0, 2.0, rgb(90, 20, 130));
        let legs = if self.on_ground { (self.anim * 6.0).sin() * 6.0 } else { 0.0 };
        for i in 0..2 {
            let lx = cx - 8.0 + i as f32 * 12.0;
            let swing = if self.on_ground {
                if i == 0 {
                    legs
                } else {
                    -legs
                }
            } else {
                4.0
            };
            draw_rectangle(lx, y + 42.0, 8.0, (14.0 + swing).max(4.0), rgb(50, 40, 70));
            draw_rectangle(lx - 1.0, y + 54.0, 10.0, 4.0, rgb(200, 200, 210));
        }
        let ax = cx + self.facing * 14.0;
        draw_rectangle(ax - 3.0, y + 24.0, 8.0, 16.0, rgb(240, 190, 150));
        if self.held.is_some() {
            draw_circle(ax, y + 20.0, 10.0, rgb(200, 120, 255));
        }
        draw_circle(cx + self.facing * 5.0, y + 9.0, 2.0, rgb(30, 20, 40));
    }
}

struct Trooper {
    r: R,
    dir: f32,
    home: Option<usize>,
    shoot_cd: i32,
    anim: f32,
    flash: i32,
    hp: f32,
    max_hp: f32,
    vy: f32,
    hit_cd: i32,
    damage: f32,
}

struct Drone {
    r: R,
    base_y: f32,
    t: f32,
    diving: bool,
    dive_vx: f32,
    dive_vy: f32,
    flash: i32,
    hp: f32,
    max_hp: f32,
    hit_cd: i32,
    damage: f32,
}

struct Warden {
    r: R,
    state: i32,
    state_t: i32,
    anim: f32,
    shoot_cd: i32,
    dir: f32,
    flash: i32,
    hp: f32,
    max_hp: f32,
    vy: f32,
    dash_vx: f32,
    hit_cd: i32,
}

struct Zinyak {
    r: R,
    state: i32,
    state_t: i32,
    anim: f32,
    shoot_cd: i32,
    dir: f32,
    flash: i32,
    hp: f32,
    max_hp: f32,
    hit_cd: i32,
    invulnerable: bool,
    spawned_drones: bool,
}

impl Zinyak {
    fn new(x: f32) -> Self {
        Zinyak {
            r: R::new(x, GROUND_Y - 460.0, 90.0, 120.0),
            state: 0,
            state_t: 240,
            anim: 0.0,
            shoot_cd: 70,
            dir: 1.0,
            flash: 0,
            hp: ZINYAK_HP,
            max_hp: ZINYAK_HP,
            hit_cd: 0,
            invulnerable: false,
            spawned_drones: false,
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
enum State {
    Menu,
    Playing,
    Paused,
    GameOver,
    Victory,
}

struct Game {
    state: State,
    theme: u8,
    city: City,
    snow: Option<Snow>,
    player: Player,
    troopers: Vec<Trooper>,
    drones: Vec<Drone>,
    warden: Option<Warden>,
    zinyak: Option<Zinyak>,
    wardens_defeated: i32,
    props: Vec<Prop>,
    clusters: Vec<Cluster>,
    shots: Vec<Shot>,
    particles: Particles,
    cluster_count: i32,
    level: i32,
    kills: i32,
    time_frames: u64,
    next_warden: i32,
    announce: String,
    announce_t: i32,
    prev_cam_x: f32,
    cam: f32,
}

impl Game {
    fn new(theme: u8) -> Self {
        let mut g = Game {
            state: State::Menu,
            theme,
            city: City::new(theme),
            snow: None,
            player: Player::new(150.0, GROUND_Y - PLAYER_H - 4.0),
            troopers: Vec::new(),
            drones: Vec::new(),
            warden: None,
            zinyak: None,
            wardens_defeated: 0,
            props: Vec::new(),
            clusters: Vec::new(),
            shots: Vec::new(),
            particles: Particles::new(),
            cluster_count: 0,
            level: 1,
            kills: 0,
            time_frames: 0,
            next_warden: WARDEN_KILLS,
            announce: String::new(),
            announce_t: 0,
            prev_cam_x: 0.0,
            cam: 0.0,
        };
        g.reset_world();
        g
    }

    fn reset_world(&mut self) {
        self.city = City::new(self.theme);
        self.snow = if self.theme == 0 { Some(Snow::new()) } else { None };
        self.player = Player::new(150.0, GROUND_Y - PLAYER_H - 4.0);
        self.troopers.clear();
        self.drones.clear();
        self.warden = None;
        self.zinyak = None;
        self.wardens_defeated = 0;
        self.props.clear();
        self.clusters.clear();
        self.shots.clear();
        self.particles = Particles::new();
        self.cluster_count = 0;
        self.level = 1;
        self.kills = 0;
        self.time_frames = 0;
        self.next_warden = WARDEN_KILLS;
        self.announce_t = 0;
        self.cam = 0.0;
        self.prev_cam_x = 0.0;

        let mut rng = Rng::new(7);
        for b in &self.city.buildings {
            if rng.chance(0.5) {
                let px = b.body.x + 30.0 + rng.range_i(0, ((b.body.w - 90.0).max(0.0)) as i32) as f32;
                self.props.push(Prop {
                    r: R::new(px, b.body.y - 34.0, 34.0, 34.0),
                    vx: 0.0,
                    vy: 0.0,
                    color: rgb(150, 120, 80),
                    held: false,
                    thrown: false,
                    dead: false,
                    spin: 0.0,
                });
            }
        }
        for i in 0..14 {
            let x = 400.0 + i as f32 * 620.0 + rng.range_i(0, 120) as f32;
            self.props.push(Prop {
                r: R::new(x, GROUND_Y - 46.0, 74.0, 40.0),
                vx: 0.0,
                vy: 0.0,
                color: rgb(190, 60, 60),
                held: false,
                thrown: false,
                dead: false,
                spin: 0.0,
            });
        }

        let mut rng = Rng::new(13);
        for b in &self.city.buildings {
            let cx = b.body.cx();
            let cy = b.body.y - 60.0;
            self.clusters.push(Cluster::new(cx, cy));
            if rng.chance(0.4) {
                self.clusters.push(Cluster::new(cx + rng.range_i(-60, 60) as f32, cy - 50.0));
            }
        }
        for _ in 0..30 {
            let x = rng.range_i(200, (self.city.world_w - 200.0) as i32) as f32;
            self.clusters.push(Cluster::new(x, GROUND_Y - rng.range_i(60, 260) as f32));
        }

        self.spawn_wave();
        self.announce = "ЗАЧИСТИ СИМУЛЯЦИЮ!".to_string();
        self.announce_t = 120;
    }

    fn spawn_wave(&mut self) {
        let mut rng = Rng::new((self.time_frames as u64).wrapping_mul(2654435761).wrapping_add(1));
        let px = self.player.r.x;
        for b in &self.city.buildings {
            if rng.chance(0.35) {
                let x = b.body.x + 40.0 + rng.range_i(0, ((b.body.w - 80.0).max(1.0)) as i32) as f32;
                if (x - px).abs() > 500.0 {
                    let hp = TROOPER_HP + (self.level - 1) as f32 * 8.0;
                    self.troopers.push(Trooper {
                        r: R::new(x, b.body.y - 52.0, 30.0, 52.0),
                        dir: if rng.chance(0.5) { 1.0 } else { -1.0 },
                        home: None,
                        shoot_cd: rng.range_i(0, TROOPER_SHOOT_CD),
                        anim: rng.range_f(0.0, 6.0),
                        flash: 0,
                        hp,
                        max_hp: hp,
                        vy: 0.0,
                        hit_cd: 0,
                        damage: 10.0 + (self.level - 1) as f32,
                    });
                }
            }
        }
        let count = 4 + self.kills / 8;
        for _ in 0..count {
            let x = rand::gen_range(
                (px - 900.0).max(0.0),
                (px + 900.0).min(self.city.world_w - 100.0),
            );
            let hp = DRONE_HP + (self.level - 1) as f32 * 4.0;
            let y = rand::gen_range(150.0, 420.0);
            self.drones.push(Drone {
                r: R::new(x, y, 36.0, 24.0),
                base_y: y,
                t: rand::gen_range(0.0, 6.0),
                diving: false,
                dive_vx: 0.0,
                dive_vy: 0.0,
                flash: 0,
                hp,
                max_hp: hp,
                hit_cd: 0,
                damage: 14.0 + (self.level - 1) as f32,
            });
        }
    }

    fn set_announce(&mut self, text: &str, t: i32) {
        self.announce = text.to_string();
        self.announce_t = t;
    }

    fn update_playing(&mut self) {
        self.time_frames += 1;
        let cam_dx = self.cam - self.prev_cam_x;
        self.prev_cam_x = self.cam;

        if self.announce_t > 0 {
            self.announce_t -= 1;
        }
        if self.player.invuln > 0 {
            self.player.invuln -= 1;
        }
        if self.player.blast_cd > 0 {
            self.player.blast_cd -= 1;
        }

        let p = &mut self.player;
        p.slam_landed = false;
        p.sprinting = (is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift)) && p.on_ground;
        let speed = PLAYER_SPEED * if p.sprinting { SPRINT_MULT } else { 1.0 };
        p.vx = 0.0;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            p.vx = -speed;
            p.facing = -1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            p.vx = speed;
            p.facing = 1.0;
        }
        if (is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Up))
            && p.jumps_left > 0
        {
            p.vy = JUMP_VEL * if p.jumps_left < MAX_JUMPS { 0.85 } else { 1.0 };
            p.jumps_left -= 1;
            p.on_ground = false;
            if p.jumps_left < MAX_JUMPS {
                self.particles.ring(p.r.cx(), p.r.bottom(), rgb(200, 120, 255), 14, 5.0);
            }
        }
        if (is_key_down(KeyCode::S) || is_key_down(KeyCode::Down)) && !p.on_ground && !p.slamming {
            p.slamming = true;
            p.vy = SLAM_VEL;
        }
        if p.slamming {
            p.vy = SLAM_VEL;
            p.vx = 0.0;
        }
        p.vy = (p.vy + GRAVITY).min(MAX_FALL);
        if p.on_ground {
            p.jumps_left = MAX_JUMPS;
        }
        p.move_and_collide(&self.city.platforms, self.city.world_w);
        p.anim += if p.on_ground && p.vx != 0.0 { 0.25 } else { 0.05 };
        if p.sprinting && p.vx != 0.0 {
            self.particles
                .trail(p.r.cx() - p.facing * 12.0, p.r.cy() + 10.0, rgb(200, 120, 255));
        }

        self.cam = (p.r.cx() - screen_width() * 0.5)
            .max(0.0)
            .min((self.city.world_w - screen_width()).max(0.0));

        if let Some(held_idx) = p.held {
            let (mx, my) = mouse_position();
            let wx = mx + self.cam;
            let wy = my;
            let pr = &mut self.props[held_idx];
            pr.r.x += ((wx - pr.r.cx()) * 0.3).clamp(-14.0, 14.0);
            pr.r.y += ((wy - pr.r.cy()) * 0.3).clamp(-14.0, 14.0);
        }
        if let Some(idx) = p.held {
            if self.props[idx].dead {
                p.held = None;
            }
        }

        let sprint_hits = p.sprinting && p.vx != 0.0;
        if sprint_hits {
            let pr2 = p.r;
            for t in self.troopers.iter_mut() {
                if pr2.hits(&t.r) {
                    t.hp -= 2.0;
                    t.flash = 8;
                }
            }
            for d in self.drones.iter_mut() {
                if pr2.hits(&d.r) {
                    d.hp -= 2.0;
                    d.flash = 8;
                }
            }
        }

        if p.slam_landed {
            let (cx, cy) = (p.r.cx(), p.r.bottom());
            self.particles.ring(cx, cy, rgb(255, 200, 80), 34, 10.0);
            self.particles.burst(cx, cy, 20, rgb(255, 160, 60), 7.0, 30);
            for t in self.troopers.iter_mut() {
                if ((t.r.cx() - cx).powi(2) + (t.r.cy() - cy).powi(2)).sqrt() < SLAM_RADIUS {
                    t.hp -= SLAM_DAMAGE;
                    t.flash = 8;
                }
            }
            for d in self.drones.iter_mut() {
                if ((d.r.cx() - cx).powi(2) + (d.r.cy() - cy).powi(2)).sqrt() < SLAM_RADIUS {
                    d.hp -= SLAM_DAMAGE;
                    d.flash = 8;
                }
            }
            if let Some(w) = &mut self.warden {
                if ((w.r.cx() - cx).powi(2) + (w.r.cy() - cy).powi(2)).sqrt() < SLAM_RADIUS {
                    w.hp -= SLAM_DAMAGE;
                    w.flash = 8;
                }
            }
            if let Some(z) = &mut self.zinyak {
                if ((z.r.cx() - cx).powi(2) + (z.r.cy() - cy).powi(2)).sqrt() < SLAM_RADIUS && !z.invulnerable {
                    z.hp -= SLAM_DAMAGE;
                    z.flash = 8;
                }
            }
            for s in self.shots.iter_mut() {
                if ((s.x - cx).powi(2) + (s.y - cy).powi(2)).sqrt() < SLAM_RADIUS {
                    s.dead = true;
                }
            }
        }

        let pcx = self.player.r.cx();
        let pcy = self.player.r.cy();
        let pr = self.player.r;

        for i in 0..self.troopers.len() {
            let t = &mut self.troopers[i];
            if t.flash > 0 {
                t.flash -= 1;
            }
            if t.hit_cd > 0 {
                t.hit_cd -= 1;
            }
            t.anim += 0.15;
            t.vy += GRAVITY;
            t.r.y += t.vy;
            for (pi, plat) in self.city.platforms.iter().enumerate() {
                if t.r.hits(plat) && t.vy > 0.0 {
                    t.r.y = plat.y - t.r.h;
                    t.vy = 0.0;
                    if t.home.is_none() {
                        t.home = Some(pi);
                    }
                }
            }
            if let Some(hi) = t.home {
                let plat = self.city.platforms[hi];
                t.r.x += t.dir * TROOPER_SPEED;
                if t.r.right() > plat.right() - 4.0 {
                    t.r.x = plat.right() - 4.0 - t.r.w;
                    t.dir = -1.0;
                }
                if t.r.x < plat.x + 4.0 {
                    t.r.x = plat.x + 4.0;
                    t.dir = 1.0;
                }
            }
            let dist = ((pcx - t.r.cx()).powi(2) + (pcy - t.r.cy()).powi(2)).sqrt();
            t.shoot_cd -= 1;
            if dist < 560.0 && t.shoot_cd <= 0 && !self.player.dead {
                t.shoot_cd = TROOPER_SHOOT_CD + rand::gen_range(-20, 30);
                let (sx, sy) = (t.r.cx(), t.r.cy() - 6.0);
                let (dx, dy) = (pcx - sx, pcy - sy);
                let d = (dx * dx + dy * dy).sqrt().max(1.0);
                let sp = 7.5;
                self.shots.push(Shot {
                    x: sx,
                    y: sy,
                    vx: dx / d * sp,
                    vy: dy / d * sp,
                    damage: t.damage,
                    friendly: false,
                    life: 140,
                    dead: false,
                });
            }
        }

        for d in self.drones.iter_mut() {
            if d.flash > 0 {
                d.flash -= 1;
            }
            if d.hit_cd > 0 {
                d.hit_cd -= 1;
            }
            d.t += 0.06;
            if !d.diving {
                let target_x = pcx + if d.r.cx() < pcx { 60.0 } else { -60.0 };
                d.r.x += ((target_x - d.r.cx()) * 0.04).clamp(-DRONE_SPEED, DRONE_SPEED);
                d.r.y = d.base_y + d.t.sin() * 14.0;
                let dist = ((pcx - d.r.cx()).powi(2) + (pcy - d.r.cy()).powi(2)).sqrt();
                if dist < 240.0 && (pcy - d.r.cy()).abs() < 200.0 {
                    d.diving = true;
                    let dd = dist.max(1.0);
                    d.dive_vx = (pcx - d.r.cx()) / dd * DRONE_SPEED * 2.2;
                    d.dive_vy = (pcy - d.r.cy()) / dd * DRONE_SPEED * 2.2;
                }
            } else {
                d.r.x += d.dive_vx;
                d.r.y += d.dive_vy;
                d.dive_vy += 0.15;
                if d.r.y > GROUND_Y - 10.0 || d.r.y < 0.0 {
                    d.hp = 0.0;
                }
            }
        }

        if let Some(w) = &mut self.warden {
            if w.flash > 0 {
                w.flash -= 1;
            }
            if w.hit_cd > 0 {
                w.hit_cd -= 1;
            }
            w.anim += 0.1;
            w.vy += GRAVITY;
            w.r.y += w.vy;
            for plat in &self.city.platforms {
                if w.r.hits(plat) && w.vy > 0.0 {
                    w.r.y = plat.y - w.r.h;
                    w.vy = 0.0;
                }
            }
            w.state_t -= 1;
            w.dir = if pcx > w.r.cx() { 1.0 } else { -1.0 };
            match w.state {
                0 => {
                    w.r.x += w.dir * WARDEN_SPEED;
                    w.shoot_cd -= 1;
                    if w.shoot_cd <= 0 {
                        w.shoot_cd = 70;
                        let (sx, sy) = (w.r.cx(), w.r.cy() - 10.0);
                        let base = (pcy - sy).atan2(pcx - sx);
                        for off in [-0.25f32, 0.0, 0.25] {
                            let sp = 8.5;
                            self.shots.push(Shot {
                                x: sx,
                                y: sy,
                                vx: (base + off).cos() * sp,
                                vy: (base + off).sin() * sp,
                                damage: 18.0,
                                friendly: false,
                                life: 140,
                                dead: false,
                            });
                        }
                    }
                    if w.state_t <= 0 && (pcx - w.r.cx()).abs() < 620.0 {
                        w.state = 1;
                        w.state_t = 45;
                    }
                }
                1 => {
                    if w.state_t <= 0 {
                        w.state = 2;
                        w.state_t = 40;
                        w.dash_vx = w.dir * WARDEN_DASH_SPEED;
                    }
                }
                _ => {
                    w.r.x += w.dash_vx;
                    if w.state_t <= 0 {
                        w.state = 0;
                        w.state_t = 90;
                    }
                }
            }
            w.r.x = w.r.x.max(0.0).min(self.city.world_w - w.r.w);
        }

        if let Some(z) = &mut self.zinyak {
            if z.flash > 0 {
                z.flash -= 1;
            }
            if z.hit_cd > 0 {
                z.hit_cd -= 1;
            }
            z.anim += 0.06;
            z.state_t -= 1;
            z.dir = if pcx > z.r.cx() { 1.0 } else { -1.0 };
            match z.state {
                0 => {
                    z.invulnerable = false;
                    z.r.x += z.dir * 2.0;
                    z.r.y = GROUND_Y - 460.0 + z.anim.sin() * 40.0;
                    z.shoot_cd -= 1;
                    if z.shoot_cd <= 0 {
                        z.shoot_cd = 60;
                        let (sx, sy) = (z.r.cx(), z.r.cy());
                        for i in 0..14 {
                            let a = i as f32 / 14.0 * std::f32::consts::TAU + z.anim;
                            self.shots.push(Shot {
                                x: sx,
                                y: sy,
                                vx: a.cos() * 6.0,
                                vy: a.sin() * 6.0,
                                damage: 14.0,
                                friendly: false,
                                life: 160,
                                dead: false,
                            });
                        }
                    }
                    if z.state_t <= 0 {
                        z.state = 1;
                        z.state_t = 180;
                        z.invulnerable = true;
                        z.spawned_drones = false;
                    }
                }
                _ => {
                    z.invulnerable = true;
                    z.r.x += z.dir * 3.0;
                    z.r.y = GROUND_Y - 400.0 + (z.anim * 2.0).sin() * 25.0;
                    z.shoot_cd -= 1;
                    if z.shoot_cd <= 0 {
                        z.shoot_cd = 30;
                        let (sx, sy) = (z.r.cx(), z.r.bottom());
                        let base = (pcy - sy).atan2(pcx - sx);
                        for off in [-0.35f32, 0.0, 0.35] {
                            let sp = 9.0;
                            self.shots.push(Shot {
                                x: sx,
                                y: sy,
                                vx: (base + off).cos() * sp,
                                vy: (base + off).sin() * sp,
                                damage: 14.0,
                                friendly: false,
                                life: 160,
                                dead: false,
                            });
                        }
                    }
                    if z.state_t <= 0 {
                        z.state = 0;
                        z.state_t = 240;
                    }
                }
            }
            z.r.x = z.r.x.max(0.0).min(self.city.world_w - z.r.w);
        }

        for s in self.shots.iter_mut() {
            s.update();
        }

        let platforms = self.city.platforms.clone();
        for prop in self.props.iter_mut() {
            prop.update(&platforms);
        }

        for c in self.clusters.iter_mut() {
            c.update();
        }
        self.particles.update();

        if let Some(snow) = &mut self.snow {
            snow.update(cam_dx);
        }

        for s in self.shots.iter_mut() {
            if !s.friendly && !self.player.dead && s.rect().hits(&pr) {
                self.player.take_damage(s.damage, &mut self.particles);
                s.dead = true;
            }
        }
        for s in self.shots.iter_mut() {
            if s.friendly {
                for t in self.troopers.iter_mut() {
                    if !s.dead && s.rect().hits(&t.r) {
                        t.hp -= s.damage;
                        t.flash = 8;
                        self.particles.burst(t.r.cx(), t.r.cy(), 8, rgb(255, 220, 120), 4.0, 20);
                        s.dead = true;
                    }
                }
                for d in self.drones.iter_mut() {
                    if !s.dead && s.rect().hits(&d.r) {
                        d.hp -= s.damage;
                        d.flash = 8;
                        self.particles.burst(d.r.cx(), d.r.cy(), 8, rgb(255, 220, 120), 4.0, 20);
                        s.dead = true;
                    }
                }
                if !s.dead {
                    if let Some(w) = &mut self.warden {
                        if s.rect().hits(&w.r) {
                            w.hp -= s.damage;
                            w.flash = 8;
                            s.dead = true;
                        }
                    }
                }
                if !s.dead {
                    if let Some(z) = &mut self.zinyak {
                        if s.rect().hits(&z.r) {
                            if !z.invulnerable {
                                z.hp -= s.damage;
                                z.flash = 8;
                            }
                            s.dead = true;
                        }
                    }
                }
            }
        }

        for t in self.troopers.iter_mut() {
            if t.hit_cd == 0 && !self.player.dead && t.r.hits(&pr) {
                t.hit_cd = 40;
                self.player.take_damage(t.damage, &mut self.particles);
            }
        }
        for d in self.drones.iter_mut() {
            if d.hit_cd == 0 && !self.player.dead && d.r.hits(&pr) {
                d.hit_cd = 40;
                let dmg = d.damage;
                let (cx, cy) = (d.r.cx(), d.r.cy());
                d.hp = 0.0;
                self.particles.burst(cx, cy, 18, rgb(110, 200, 230), 6.0, 28);
                self.player.take_damage(dmg, &mut self.particles);
            }
        }
        if let Some(w) = &mut self.warden {
            if w.hit_cd == 0 && !self.player.dead && w.r.hits(&pr) {
                w.hit_cd = 40;
                self.player.take_damage(18.0, &mut self.particles);
            }
        }
        if let Some(z) = &mut self.zinyak {
            if z.hit_cd == 0 && !self.player.dead && z.r.hits(&pr) {
                z.hit_cd = 40;
                self.player.take_damage(ZINYAK_DAMAGE, &mut self.particles);
            }
        }

        for prop in self.props.iter_mut() {
            if prop.thrown && (prop.vx.abs() + prop.vy.abs()) > 6.0 {
                for t in self.troopers.iter_mut() {
                    if prop.r.hits(&t.r) {
                        t.hp -= 60.0;
                        t.flash = 8;
                        prop.thrown = false;
                        prop.dead = true;
                        self.particles.burst(t.r.cx(), t.r.cy(), 10, rgb(255, 220, 120), 5.0, 24);
                    }
                }
                if prop.thrown {
                    if let Some(w) = &mut self.warden {
                        if prop.r.hits(&w.r) {
                            w.hp -= 45.0;
                            w.flash = 8;
                            prop.thrown = false;
                            prop.dead = true;
                        }
                    }
                }
                if prop.thrown {
                    if let Some(z) = &mut self.zinyak {
                        if prop.r.hits(&z.r) {
                            if !z.invulnerable {
                                z.hp -= 45.0;
                                z.flash = 8;
                            }
                            prop.thrown = false;
                            prop.dead = true;
                        }
                    }
                }
            }
        }

        let mut level_up = false;
        for c in self.clusters.iter_mut() {
            if !c.dead
                && c.x - 9.0 < pr.right()
                && pr.x < c.x + 9.0
                && c.y - 9.0 < pr.bottom()
                && pr.y < c.y + 9.0
            {
                c.dead = true;
                self.cluster_count += 1;
                if self.cluster_count % CLUSTERS_PER_LEVEL == 0 {
                    level_up = true;
                }
            }
        }
        if level_up {
            self.level += 1;
            self.player.hp = (self.player.hp + LEVEL_HEAL).min(PLAYER_HP);
            self.set_announce(&format!("УРОВЕНЬ {}!", self.level), 90);
        }

        self.troopers.retain(|t| t.hp > 0.0 && t.r.y < GROUND_Y + 200.0);
        self.drones.retain(|d| d.hp > 0.0 && d.r.y < GROUND_Y + 100.0);
        self.shots.retain(|s| !s.dead);
        self.props.retain(|p| !p.dead);
        self.clusters.retain(|c| !c.dead);

        if let Some(w) = &self.warden {
            if w.hp <= 0.0 {
                self.warden = None;
                self.kills += 1;
                self.wardens_defeated += 1;
                if self.wardens_defeated >= WARDENS_BEFORE_FINALE {
                    self.player.hp = (self.player.hp + 60.0).min(PLAYER_HP);
                    self.set_announce("ЗИНЬЯК — ФИНАЛЬНЫЙ БОСС!", 180);
                    let zx = (self.player.r.x + 600.0).clamp(50.0, self.city.world_w - 120.0);
                    self.zinyak = Some(Zinyak::new(zx));
                } else {
                    self.player.hp = (self.player.hp + 40.0).min(PLAYER_HP);
                    self.set_announce("ВОРДЕН ПОВЕРЖЕН!", 120);
                    for _ in 0..12 {
                        self.clusters.push(Cluster::new(
                            self.player.r.x + rand::gen_range(-300.0, 300.0),
                            GROUND_Y - rand::gen_range(40.0, 240.0),
                        ));
                    }
                }
            }
        }

        let mut shield_drones = false;
        if let Some(z) = &self.zinyak {
            if z.hp > 0.0 && z.state == 1 && !z.spawned_drones {
                shield_drones = true;
            }
        }
        if shield_drones {
            if let Some(z) = &mut self.zinyak {
                z.spawned_drones = true;
                let (zx, zy) = (z.r.x, z.r.y);
                for i in 0..2 {
                    self.drones.push(Drone {
                        r: R::new((zx - 150.0 + i as f32 * 300.0).max(0.0), zy + 60.0, 36.0, 24.0),
                        base_y: zy + 60.0,
                        t: 0.0,
                        diving: false,
                        dive_vx: 0.0,
                        dive_vy: 0.0,
                        flash: 0,
                        hp: DRONE_HP,
                        max_hp: DRONE_HP,
                        hit_cd: 0,
                        damage: 14.0,
                    });
                }
            }
        }

        if let Some(z) = &self.zinyak {
            if z.hp <= 0.0 {
                self.zinyak = None;
                self.kills += 1;
                self.state = State::Victory;
            }
        }

        if self.zinyak.is_none()
            && self.warden.is_none()
            && self.wardens_defeated < WARDENS_BEFORE_FINALE
            && self.kills >= self.next_warden
        {
            self.set_announce("ВОРДЕН ПРИБЫВАЕТ!", 90);
            let wx = (self.player.r.x + if rand::gen_range(0.0, 1.0) < 0.5 { -700.0 } else { 700.0 })
                .clamp(50.0, self.city.world_w - 120.0);
            self.warden = Some(Warden {
                r: R::new(wx, GROUND_Y - 96.0, 56.0, 96.0),
                state: 0,
                state_t: 90,
                anim: 0.0,
                shoot_cd: 60,
                dir: 1.0,
                flash: 0,
                hp: WARDEN_HP,
                max_hp: WARDEN_HP,
                vy: 0.0,
                dash_vx: 0.0,
                hit_cd: 0,
            });
            self.next_warden += WARDEN_KILLS;
        }

        if self.player.dead {
            self.state = State::GameOver;
        }
    }

    fn draw_playing(&self, font: &Font) {
        self.city.draw_background(self.cam);
        for c in &self.clusters {
            c.draw(self.cam);
        }
        for p in &self.props {
            p.draw(self.cam);
        }
        for t in &self.troopers {
            let x = t.r.x - self.cam;
            let flash = t.flash > 0;
            let body_c = if flash { rgb(255, 255, 255) } else { rgb(70, 160, 90) };
            let torso_c = if flash { rgb(255, 255, 255) } else { rgb(40, 100, 60) };
            draw_rectangle(x + t.r.w * 0.5 - 8.0, t.r.y, 16.0, 14.0, body_c);
            draw_rectangle(x + t.r.w * 0.5 - 5.0, t.r.y + 4.0, 10.0, 5.0, rgb(20, 40, 30));
            draw_rectangle(x + t.r.w * 0.5 - 10.0, t.r.y + 14.0, 20.0, 20.0, torso_c);
            let legs = (t.anim * 6.0).sin() * 4.0;
            for i in 0..2 {
                let lx = x + t.r.w * 0.5 - 7.0 + i as f32 * 9.0;
                let swing = if i == 0 { legs } else { -legs };
                draw_rectangle(lx, t.r.y + 34.0, 7.0, (14.0 + swing).max(4.0), body_c);
            }
            draw_rectangle(x + t.r.w * 0.5 + t.dir * 14.0 - 3.0, t.r.y + 18.0, 12.0, 5.0, rgb(60, 60, 70));
            draw_rectangle(x - 4.0, t.r.y - 12.0, 30.0, 4.0, rgb(60, 20, 20));
            draw_rectangle(x - 4.0, t.r.y - 12.0, 30.0 * (t.hp / t.max_hp).max(0.0), 4.0, rgb(230, 60, 60));
        }
        for d in &self.drones {
            let x = d.r.x - self.cam;
            let body_c = if d.flash > 0 { rgb(255, 255, 255) } else { rgb(110, 200, 230) };
            draw_ellipse(x + d.r.w * 0.5, d.r.cy(), d.r.w * 0.5, d.r.h * 0.5, 0.0, body_c);
            draw_circle(x + d.r.w * 0.5, d.r.cy(), 5.0, rgb(255, 60, 60));
            let rw = 14.0 + (d.t * 6.0).sin() * 6.0;
            draw_line(
                x + d.r.w * 0.5 - rw,
                d.r.y - 3.0,
                x + d.r.w * 0.5 + rw,
                d.r.y - 3.0,
                2.0,
                rgb(180, 220, 240),
            );
            draw_rectangle(x, d.r.y - 10.0, 36.0, 3.0, rgb(60, 20, 20));
            draw_rectangle(x, d.r.y - 10.0, 36.0 * (d.hp / d.max_hp).max(0.0), 3.0, rgb(230, 60, 60));
        }
        if let Some(w) = &self.warden {
            let x = w.r.x - self.cam;
            let body_c = if w.flash > 0 { rgb(255, 255, 255) } else { rgb(200, 40, 60) };
            let dark_c = if w.flash > 0 { rgb(255, 255, 255) } else { rgb(120, 20, 40) };
            if w.state == 1 {
                draw_rectangle_lines(x - 12.0, w.r.y - 12.0, w.r.w + 24.0, w.r.h + 24.0, 3.0, rgb(255, 120, 60));
            }
            draw_rectangle(x + w.r.w * 0.5 - 12.0, w.r.y, 24.0, 22.0, body_c);
            draw_rectangle(x + w.r.w * 0.5 - 8.0, w.r.y + 8.0, 16.0, 5.0, rgb(255, 240, 120));
            draw_rectangle(x + w.r.w * 0.5 - 18.0, w.r.y + 22.0, 36.0, 40.0, dark_c);
            draw_rectangle_lines(x + w.r.w * 0.5 - 18.0, w.r.y + 22.0, 36.0, 40.0, 3.0, body_c);
            let legs = (w.anim * 6.0).sin() * 6.0;
            for i in 0..2 {
                let lx = x + w.r.w * 0.5 - 14.0 + i as f32 * 18.0;
                let swing = if i == 0 { legs } else { -legs };
                draw_rectangle(lx, w.r.y + 62.0, 12.0, (30.0 + swing).max(10.0), body_c);
            }
            draw_rectangle(x + w.r.w * 0.5 + w.dir * 20.0 - 5.0, w.r.y + 26.0, 34.0, 8.0, rgb(60, 60, 75));
            let bw = 300.0;
            let bx = (screen_width() - bw) * 0.5;
            draw_rectangle(bx, 84.0, bw, 14.0, rgb(60, 20, 20));
            draw_rectangle(bx, 84.0, bw * (w.hp / w.max_hp).max(0.0), 14.0, rgb(230, 50, 70));
            draw_rectangle_lines(bx, 84.0, bw, 14.0, 2.0, rgb(255, 200, 200));
            text_c(font, "ВОРДЕН", screen_width() * 0.5, 70.0, 30.0, rgb(255, 120, 120));
        }
        if let Some(z) = &self.zinyak {
            let x = z.r.x - self.cam;
            let body_c = if z.flash > 0 { rgb(255, 255, 255) } else { rgb(150, 60, 220) };
            let dark_c = if z.flash > 0 { rgb(255, 255, 255) } else { rgb(90, 30, 140) };
            if z.invulnerable {
                draw_circle_lines(x + z.r.w * 0.5, z.r.cy(), z.r.w * 0.95, 4.0, rgb(120, 200, 255));
            }
            draw_rectangle(x + z.r.w * 0.5 - 20.0, z.r.y, 40.0, 30.0, dark_c);
            draw_rectangle(x + z.r.w * 0.5 - 14.0, z.r.y + 10.0, 28.0, 8.0, rgb(255, 220, 100));
            draw_rectangle(x + z.r.w * 0.5 - 34.0, z.r.y + 30.0, 68.0, 60.0, body_c);
            draw_rectangle_lines(x + z.r.w * 0.5 - 34.0, z.r.y + 30.0, 68.0, 60.0, 4.0, dark_c);
            let pulse = 2.0 + (z.anim * 2.0).sin().abs() * 3.0;
            draw_circle(x + z.r.w * 0.5, z.r.y + 62.0, 12.0 + pulse, rgb(255, 160, 60));
            for i in 0..2 {
                let ax = x + z.r.w * 0.5 - 46.0 + i as f32 * 80.0;
                draw_rectangle(ax, z.r.y + 34.0, 24.0, 56.0, dark_c);
            }
            draw_rectangle(x + z.r.w * 0.5 + z.dir * 30.0 - 10.0, z.r.y + 90.0, 20.0, 34.0, rgb(70, 70, 90));
            for i in 0..2 {
                let lx = x + z.r.w * 0.5 - 28.0 + i as f32 * 36.0;
                draw_rectangle(lx, z.r.y + 90.0, 22.0, 30.0, dark_c);
            }
            let bw = 420.0;
            let bx = (screen_width() - bw) * 0.5;
            draw_rectangle(bx, 104.0, bw, 16.0, rgb(60, 20, 20));
            draw_rectangle(bx, 104.0, bw * (z.hp / z.max_hp).max(0.0), 16.0, rgb(190, 90, 255));
            draw_rectangle_lines(bx, 104.0, bw, 16.0, 2.0, rgb(255, 220, 120));
        }
        self.city.draw(self.cam);
        self.player.draw(self.cam);
        for s in &self.shots {
            s.draw(self.cam);
        }
        self.particles.draw(self.cam);
        if let Some(snow) = &self.snow {
            snow.draw();
        }
        draw_hud(self, font);
    }
}

fn text_c(font: &Font, txt: &str, cx: f32, y: f32, size: f32, color: Color) {
    let dims = measure_text(txt, Some(font), size as u16, 1.0);
    draw_text_ex(
        txt,
        cx - dims.width * 0.5 + 2.0,
        y + 2.0,
        TextParams {
            font: Some(font),
            font_size: size as u16,
            color: rgb(10, 5, 20),
            ..Default::default()
        },
    );
    draw_text_ex(
        txt,
        cx - dims.width * 0.5,
        y,
        TextParams {
            font: Some(font),
            font_size: size as u16,
            color,
            ..Default::default()
        },
    );
}

fn draw_hud(g: &Game, font: &Font) {
    draw_rectangle(12.0, 12.0, 340.0, 92.0, rgb(15, 8, 35));
    draw_rectangle_lines(12.0, 12.0, 340.0, 92.0, 2.0, rgb(200, 120, 255));
    draw_text_ex(
        "ЗДОРОВЬЕ",
        28.0,
        40.0,
        TextParams {
            font: Some(font),
            font_size: 20,
            color: rgb(230, 60, 60),
            ..Default::default()
        },
    );
    draw_rectangle(130.0, 26.0, 200.0, 14.0, rgb(60, 20, 20));
    draw_rectangle(130.0, 26.0, 200.0 * (g.player.hp / PLAYER_HP).max(0.0), 14.0, rgb(230, 60, 60));
    draw_rectangle_lines(130.0, 26.0, 200.0, 14.0, 2.0, rgb(240, 240, 255));
    draw_text_ex(
        "КЛАСТЕРЫ",
        28.0,
        66.0,
        TextParams {
            font: Some(font),
            font_size: 20,
            color: rgb(120, 240, 255),
            ..Default::default()
        },
    );
    let frac = (g.cluster_count % CLUSTERS_PER_LEVEL) as f32 / CLUSTERS_PER_LEVEL as f32;
    draw_rectangle(130.0, 52.0, 200.0, 14.0, rgb(60, 20, 20));
    draw_rectangle(130.0, 52.0, 200.0 * frac, 14.0, rgb(120, 240, 255));
    draw_rectangle_lines(130.0, 52.0, 200.0, 14.0, 2.0, rgb(240, 240, 255));
    let info = format!("Уровень {}   Кластеры: {}   Убито: {}", g.level, g.cluster_count, g.kills);
    draw_text_ex(
        &info,
        28.0,
        92.0,
        TextParams {
            font: Some(font),
            font_size: 16,
            color: rgb(200, 120, 255),
            ..Default::default()
        },
    );

    let seconds = g.time_frames / 60;
    let clock = format!("{}:{:02}", seconds / 60, seconds % 60);
    draw_rectangle(screen_width() - 172.0, 12.0, 160.0, 40.0, rgb(15, 8, 35));
    draw_rectangle_lines(screen_width() - 172.0, 12.0, 160.0, 40.0, 2.0, rgb(200, 120, 255));
    text_c(font, &clock, screen_width() - 92.0, 40.0, 30.0, rgb(120, 240, 255));

    if g.announce_t > 0 {
        text_c(font, &g.announce, screen_width() * 0.5, 150.0, 52.0, rgb(200, 120, 255));
    }
    text_c(
        font,
        "WASD — бег и прыжки   Shift — супербег   S в воздухе — удар о землю",
        screen_width() * 0.5,
        screen_height() - 44.0,
        16.0,
        rgb(200, 180, 230),
    );
    text_c(
        font,
        "ЛКМ — бласт   E — телекинез   ESC — пауза",
        screen_width() * 0.5,
        screen_height() - 24.0,
        16.0,
        rgb(200, 180, 230),
    );
}

fn window_conf() -> Conf {
    Conf {
        window_title: "SAINTS ROW IV: 2D SIMULATION v1.6 — Rust Engine".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let font_bytes = include_bytes!("../assets/DejaVuSans.ttf");
    let mut chars: Vec<char> = (32u8..127).map(|i| i as char).collect();
    chars.extend('А'..='я');
    chars.push('Ё');
    chars.push('ё');
    chars.push('—');
    chars.push('«');
    chars.push('»');
    chars.push('×');
    let font = macroquad::text::load_ttf_font_from_bytes(font_bytes.as_slice()).unwrap();
    font.populate_font_cache(&chars, 20);

    rand::srand(CITY_SEED);
    let mut game = Game::new(0);

    loop {
        clear_background(rgb(14, 22, 44));
        match game.state {
            State::Menu => {
                game.city.draw_background(game.cam);
                game.city.draw(game.cam);
                if let Some(snow) = &mut game.snow {
                    snow.update(0.0);
                    snow.draw();
                }
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::from_rgba(10, 15, 30, 180));
                text_c(&font, "SAINTS ROW IV", screen_width() * 0.5, 190.0, 52.0, rgb(160, 40, 200));
                let (sub, sub_c) = if game.theme == 0 {
                    ("ЗИМНИЙ СТИЛПОРТ", rgb(160, 210, 255))
                } else {
                    ("2D СИМУЛЯЦИЯ СТИЛПОРТА", rgb(200, 120, 255))
                };
                text_c(&font, sub, screen_width() * 0.5, 245.0, 30.0, sub_c);
                let sel_w = if game.theme == 0 { "> ЗИМА <" } else { "  ЗИМА  " };
                let sel_c = if game.theme == 1 { "> КЛАССИКА <" } else { "  КЛАССИКА  " };
                text_c(
                    &font,
                    &format!("1) {}    2) {}", sel_w, sel_c),
                    screen_width() * 0.5,
                    310.0,
                    20.0,
                    rgb(220, 220, 240),
                );
                text_c(&font, "ENTER — начать   ESC — выход", screen_width() * 0.5, 365.0, 20.0, rgb(240, 230, 255));
                let lines = [
                    "Суперсилы: Shift — супербег, W×3 — тройной прыжок,",
                    "S в воздухе — удар о землю, ЛКМ — бласт, E — телекинез.",
                    "Собирай кластеры данных и зачищай город от зинов.",
                    "Каждые 10 убийств приходит Ворден.",
                    "Победи 3 Ворденов — и явится сам Зиньяк.",
                ];
                for (i, l) in lines.iter().enumerate() {
                    text_c(&font, l, screen_width() * 0.5, 445.0 + i as f32 * 30.0, 16.0, rgb(200, 185, 235));
                }
                text_c(
                    &font,
                    "Rust Engine · v1.6",
                    screen_width() - 100.0,
                    screen_height() - 20.0,
                    16.0,
                    rgb(150, 140, 180),
                );

                if is_key_pressed(KeyCode::Key1) || is_key_pressed(KeyCode::Kp1) {
                    game = Game::new(0);
                }
                if is_key_pressed(KeyCode::Key2) || is_key_pressed(KeyCode::Kp2) {
                    game = Game::new(1);
                }
                if is_key_pressed(KeyCode::Enter) {
                    game = Game::new(game.theme);
                    game.state = State::Playing;
                }
                if is_key_pressed(KeyCode::Escape) {
                    break;
                }
            }
            State::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    game.state = State::Paused;
                } else if is_key_pressed(KeyCode::E) {
                    if let Some(idx) = game.player.held {
                        game.props[idx].held = false;
                        game.props[idx].thrown = false;
                        game.player.held = None;
                    } else {
                        let (pcx, pcy) = (game.player.r.cx(), game.player.r.cy());
                        let mut best: Option<usize> = None;
                        let mut best_d = TK_RANGE;
                        for (i, p) in game.props.iter().enumerate() {
                            if p.held || p.dead {
                                continue;
                            }
                            let d = ((p.r.cx() - pcx).powi(2) + (p.r.cy() - pcy).powi(2)).sqrt();
                            if d < best_d {
                                best_d = d;
                                best = Some(i);
                            }
                        }
                        if let Some(i) = best {
                            game.props[i].held = true;
                            game.player.held = Some(i);
                            game.set_announce("ТЕЛЕКИНЕЗ!", 40);
                        }
                    }
                } else if is_mouse_button_pressed(MouseButton::Left) {
                    if let Some(idx) = game.player.held {
                        game.props[idx].held = false;
                        game.props[idx].thrown = true;
                        game.props[idx].vx = game.player.facing * THROW_SPEED;
                        game.props[idx].vy = -4.0;
                        game.player.held = None;
                    } else if game.player.blast_cd == 0 {
                        game.player.blast_cd = BLAST_COOLDOWN;
                        let (sx, sy) = (
                            game.player.r.cx() + game.player.facing * 20.0,
                            game.player.r.cy() - 6.0,
                        );
                        let (mx, my) = mouse_position();
                        let (wx, wy) = (mx + game.cam, my);
                        let (dx, dy) = (wx - sx, wy - sy);
                        let d = (dx * dx + dy * dy).sqrt().max(1.0);
                        game.shots.push(Shot {
                            x: sx,
                            y: sy,
                            vx: dx / d * BLAST_SPEED,
                            vy: dy / d * BLAST_SPEED,
                            damage: BLAST_DAMAGE,
                            friendly: true,
                            life: 120,
                            dead: false,
                        });
                    }
                } else if is_key_pressed(KeyCode::R) {
                    game.reset_world();
                }
                if game.state == State::Playing {
                    game.update_playing();
                    game.draw_playing(&font);
                }
            }
            State::Paused => {
                game.draw_playing(&font);
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::from_rgba(10, 5, 25, 160));
                text_c(&font, "ПАУЗА", screen_width() * 0.5, 320.0, 52.0, rgb(200, 120, 255));
                text_c(&font, "ESC — продолжить   R — заново", screen_width() * 0.5, 390.0, 20.0, rgb(240, 230, 255));
                if is_key_pressed(KeyCode::Escape) {
                    game.state = State::Playing;
                }
                if is_key_pressed(KeyCode::R) {
                    game.reset_world();
                    game.state = State::Playing;
                }
            }
            State::GameOver => {
                game.draw_playing(&font);
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::from_rgba(30, 5, 15, 200));
                text_c(&font, "СИМУЛЯЦИЯ ПРОВАЛЕНА", screen_width() * 0.5, 270.0, 52.0, rgb(255, 90, 90));
                let seconds = game.time_frames / 60;
                let t = format!("Время в симуляции: {}:{:02}", seconds / 60, seconds % 60);
                text_c(&font, &t, screen_width() * 0.5, 330.0, 20.0, rgb(120, 240, 255));
                let stats = format!("Кластеры: {}   Убито врагов: {}", game.cluster_count, game.kills);
                text_c(&font, &stats, screen_width() * 0.5, 370.0, 20.0, rgb(240, 230, 255));
                text_c(&font, "ENTER — заново   ESC — меню", screen_width() * 0.5, 430.0, 20.0, rgb(200, 120, 255));
                if is_key_pressed(KeyCode::Enter) {
                    let theme = game.theme;
                    game = Game::new(theme);
                    game.state = State::Playing;
                }
                if is_key_pressed(KeyCode::Escape) {
                    let theme = game.theme;
                    game = Game::new(theme);
                    game.state = State::Menu;
                }
            }
            State::Victory => {
                game.draw_playing(&font);
                draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::from_rgba(25, 5, 45, 200));
                text_c(&font, "ЗИНЬЯК ПОВЕРЖЕН!", screen_width() * 0.5, 190.0, 52.0, rgb(150, 60, 220));
                let lines = [
                    "Босс в силовой броне сокрушил Зиньяка",
                    "и стал новым императором Зинов.",
                    "Хорошая концовка: технология времени Зинов",
                    "вернет Землю из разрушения.",
                ];
                for (i, l) in lines.iter().enumerate() {
                    text_c(&font, l, screen_width() * 0.5, 260.0 + i as f32 * 34.0, 20.0, rgb(225, 205, 255));
                }
                text_c(&font, "SAINTS ROW IV — ПРОЙДЕНО!", screen_width() * 0.5, 450.0, 30.0, rgb(255, 220, 120));
                let seconds = game.time_frames / 60;
                let stats = format!(
                    "Время: {}:{:02}   Кластеры: {}   Убито: {}",
                    seconds / 60,
                    seconds % 60,
                    game.cluster_count,
                    game.kills
                );
                text_c(&font, &stats, screen_width() * 0.5, 505.0, 20.0, rgb(120, 240, 255));
                text_c(&font, "ENTER — новая симуляция   ESC — меню", screen_width() * 0.5, 560.0, 20.0, rgb(200, 120, 255));
                if is_key_pressed(KeyCode::Enter) {
                    let theme = game.theme;
                    game = Game::new(theme);
                    game.state = State::Playing;
                }
                if is_key_pressed(KeyCode::Escape) {
                    let theme = game.theme;
                    game = Game::new(theme);
                    game.state = State::Menu;
                }
            }
        }
        next_frame().await
    }
}
