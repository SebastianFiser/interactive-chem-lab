use macroquad::prelude::*;
use macroquad::rand::gen_range;

use crate::chemistry::cube::CubeGrid;

const POINTS: usize = 400_000;
const SIZE: usize = 800;

#[derive(Clone, Copy)]
struct Orbital {
    name: &'static str,
    n: u32,
    radial: fn(f32) -> f32,
    angular: fn(Vec3) -> f32,
    angular_max: f32,
}

const ORBITALS: [(KeyCode, Orbital); 7] = [
    (KeyCode::Key1, Orbital { name: "1s", n: 1, radial: |r| (-r).exp(), angular: |_| 1.0, angular_max: 1.0 }),
    (KeyCode::Key2, Orbital { name: "2s", n: 2, radial: |r| (2.0 - r) * (-r / 2.0).exp(), angular: |_| 1.0, angular_max: 1.0 }),
    (KeyCode::Key3, Orbital { name: "2p_z", n: 2, radial: |r| r * (-r / 2.0).exp(), angular: |d| d.z, angular_max: 1.0 }),
    (KeyCode::Key4, Orbital { name: "3p_z", n: 3, radial: |r| r * (6.0 - r) * (-r / 3.0).exp(), angular: |d| d.z, angular_max: 1.0}),
    (KeyCode::Key5, Orbital { name: "3d_z2", n: 3, radial: |r| r * r * (-r / 3.0).exp(), angular: |d| 3.0 * d.z * d.z - 1.0, angular_max: 1.0}),
    (KeyCode::Key6, Orbital { name: "3d_x2-y2", n: 3, radial: |r| r * r * (-r / 3.0).exp(), angular: |d| d.x * d.x - d.y * d.y, angular_max: 1.0}),
    (KeyCode::Key7, Orbital { name: "4f_z3", n: 4, radial: |r| r * r * r * (-r / 4.0).exp(), angular: |d| d.z * (5.0 * d.z * d.z - 3.0), angular_max: 1.0}),
];

fn random() -> f32 {
    gen_range(0.0, 1.0)
}

fn cumulative(weights: impl Iterator <Item = f32>) -> Vec<f64> {
    let mut sum = 0.0;
    weights
        .map(|w| {
            sum += w as f64;
            sum
        })
        .collect()
}

// I wanna go to sleep so bad its not even possible to explain

fn pick(table: &[f64]) -> usize {
    let target = random() as f64 * table[table.len() - 1];
    table.partition_point(|&s| s < target).min(table.len() - 1)
}

fn orbital_points(o: Orbital) -> Vec<Vec3> {
    let r_max = (3 * o.n * o.n + 10) as f32;
    let bins = 4000;
    let dr = r_max / bins as f32;

    let table = cumulative((0..bins).map(|i| {
        let r = (i as f32 + 0.5) * dr;
        let value = r * (o.radial)(r);
        value * value
    }));

    let mut points = Vec::with_capacity(POINTS);
    while points.len() < POINTS {
        let z = 2.0 * random() - 1.0;
        let phi = random() * std::f32::consts::TAU;
        let s = (1.0 - z * z).sqrt();
        let dir = vec3(s * phi.cos(), s * phi.sin(), z);

        let a = (o.angular)(dir);
        if random() * o.angular_max > a * a {
            continue;
        }
        let r = (pick(&table) as f32 + random()) * dr;
        points.push(dir * r);
    }
    points
}

fn grid_points(grid: &CubeGrid) -> Vec<Vec3> {
    let table = cumulative(grid.values.iter().map(|v| v.abs()));
    if table.last().is_none_or(|&s| s <= 0.0) {
        return Vec::new();
    }
    let [_, ny, nz] = grid.size;
    let origin = Vec3::from(grid.origin);
    let [a, b, c] = grid.step.map(Vec3::from);

    (0..POINTS)
        .map(|_| {
            let i = pick(&table);
            let x = (i / (ny * nz)) as f32 + random() - 0.5;
            let y = (i / nz % ny) as f32 + random() - 0.5;
            let z = (i % nz) as f32 + random() - 0.5;
            origin + a * x + b * y + c * z
        })
        .collect()
}

fn pallete(t: f32) -> [u8; 4] {
    const STOPS: [[f32; 3]; 5] = [
        [0.0, 0.0, 0.0],
        [80.0, 10.0, 140.0],
        [200.0, 30.0, 160.0],
        [255.0, 200.0, 30.0],
        [255.0, 250.0, 220.0],
    ];
    let x = t.clamp(0.0, 1.0) * 4.0;
    let i = (x as usize).min(3);
    let f = x - i as f32;
    let mix = |k: usize| (STOPS[i][k] + (STOPS[i + 1][k] - STOPS[i][k]) * f) as u8;
    [mix(0), mix(1), mix(2), 255]
}

pub struct CloudView {
    points: Vec<Vec3>,
    data: Option<CubeGrid>,
    title: &'static str,
    radius: f32,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    brightness: f32,
    cut: bool,
    spin: bool,
    last_mouse: Vec2,
    counts: Vec<u32>,
    image: Image,
    texture: Texture2D
}

impl CloudView {
    pub fn new(data: Option<CubeGrid>) -> Self {
        let image = Image::gen_image_color(SIZE as u16, SIZE as u16, BLACK);
        let texture = Texture2D::from_image(&image);
        let mut view = Self {
            points: Vec::new(),
            data,
            title: "",
            radius: 1.0,
            yaw: 0.6,
            pitch: 0.3,
            zoom: 1.0,
            brightness: 1.0,
            cut: false,
            spin: true,
            last_mouse: Vec2::ZERO,
            counts: vec![0; SIZE * SIZE],
            image,
            texture
        };
        view.show(ORBITALS[2].1.name, orbital_points(ORBITALS[2].1));
        view
    }

    fn show(&mut self, title: &'static str, points: Vec<Vec3>) {
        let mut distances: Vec<f32> = points.iter().step_by(100).map(|p| p.length()).collect();
        distances.sort_by(f32::total_cmp);
        self.radius = distances
            .get(distances.len() * 99 / 100)
            .copied()
            .unwrap_or(1.0)
            .max(0.1);
        self.points = points;
        self.title = title;
    }

    fn input(&mut self) {
        while let Some(c) = get_char_pressed() {
            let index = match c {
                '1' | '+' => 0,
                '2' | 'ě' => 1,
                '3' | 'š' => 2,
                '4' | 'č' => 3,
                '5' | 'ř' => 4,
                '6' | 'ž' => 5,
                '7' | 'ý' => 6,
                '0' | 'é' => {
                    if let Some(points) = self.data.as_ref().map(grid_points) {
                        self.show("Cube", points);
                    }
                    continue;
                }
                _ => continue,
            };
            let orbital = ORBITALS[index].1;
            self.show(orbital.name, orbital_points(orbital));
        }
        if is_key_pressed(KeyCode::C) {
            self.cut = !self.cut;
        }
        if is_key_pressed(KeyCode::Space) {
            self.spin = !self.spin;
        }
        if is_key_down(KeyCode::Up) {
            self.brightness *= 1.3;
        }
        if is_key_pressed(KeyCode::Down) {
            self.brightness /= 1.3;
        }

        let mouse: Vec2 = mouse_position().into();
        if is_mouse_button_down(MouseButton::Left) && !is_mouse_button_pressed(MouseButton::Left) {
            let delta = mouse - self.last_mouse;
            self.yaw += delta.x * 0.008;
            self.pitch = (self.pitch + delta.y * 0.008).clamp(-1.55, 1.55);
        } else if self.spin {
            self.yaw += get_frame_time() * 0.3;
        }
        self.last_mouse = mouse;

        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            self.zoom = (self.zoom * 1.1_f32.powf(wheel.signum())).clamp(0.2, 8.0);
        }
    }

    pub fn draw(&mut self) {
        self.input();
        self.counts.fill(0);
        let (sin_y, cos_y) = self.yaw.sin_cos();
        let (sin_p, cos_p) = self.pitch.sin_cos();
        let half = SIZE as f32 / 2.0;
        let scale = half * 0.9 / self.radius * self.zoom;

        for p in &self.points {
            let x = p.x * cos_y - p.y * sin_y;
            let y = p.x * sin_y + p.y * cos_y;
            let up = p.z * cos_p + p.z * sin_p;
            let depth = y * cos_p + p.z * sin_p;
            if self.cut && depth < 0.0 {
                continue;
            }
            let px = half + x * scale;
            let py = half - up * scale;
            if px >= 0.0 && py >= 0.0 && px < SIZE as f32 && py < SIZE as f32 {
                self.counts[py as usize * SIZE + px as usize] += 1;
            }
        }

        let max = self.counts.iter().copied().max().unwrap_or(1).max(1) as f32;
        let exposure = 4.0 * self.brightness / max;
        for (pixel, &count) in self.image.bytes.chunks_exact_mut(4).zip(&self.counts) {
            let t = 1.0 - (-(count as f32) * exposure).exp();
            pixel.copy_from_slice(&pallete(t));
        }
        self.texture.update(&self.image);

        clear_background(BLACK);
        let side = screen_width().min(screen_height());
        draw_texture_ex(
            &self.texture,
            (screen_width() - side) / 2.0,
            (screen_height() - side) / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(side, side)),
                ..Default::default()
            },
        );

        draw_text(self.title, 20.0, 32.0, 32.0, WHITE);
        draw_text(
            "1-7 orbitals, 0 data, C cut, space apin, arrows brightness",
            20.0,
            screen_height() - 15.0,
            20.0,
            GRAY,
        );
    }
}

