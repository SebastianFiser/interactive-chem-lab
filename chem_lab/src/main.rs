mod chemistry;
mod rendering;
mod ui;
mod editor;
mod hand;
mod filter;
use elements_rs::Element::Ta;
use macroquad::prelude::*;
use chemistry::molecule::{library, Molecule};
use rendering::molecule_view::draw_molecule;
use ui::{button, pointer};
use editor::{Editor, TOP};


#[derive(Clone, Copy, PartialEq)]
enum Tab { Library, Editor, Preview }

fn select(molecules: &mut [(&'static str, Molecule)], current: usize) {
    let mol = &mut molecules[current].1;
    mol.apply_layout(0);
    mol.center();
}

struct Orbit {
    yaw: f32,
    pitch: f32,
    r: f32,
    last: Option<Vec2>,
    auto: bool,
}

fn draw_3d(molecule: &Molecule, camera: &Camera3D) {
    set_camera(camera);
    draw_grid(10, 1.0, BLACK, GRAY);
    draw_molecule(molecule);
}

impl Orbit {
    fn new() -> Self {
        Self { yaw: 0.8, pitch: 0.4, r: 6.0, last: None, auto: true }
    }

    fn update(&mut self, p: &ui::Pointer, area: Rect) {
        if p.pressed && area.contains(p.pos) {
            self.last = Some(p.pos);
        }
        if p.down {
            if let Some(last) = self.last {
                let d = p.pos - last;
                self.yaw += d.x * 0.01;
                self.pitch = (self.pitch + d.y * 0.01).clamp(-1.5, 1.5);
                self.last = Some(p.pos);
            }
        } else {
            self.last = None;
        }

        let (_, wheel) = mouse_wheel();
        if wheel != 0.0 {
            self.r = (self.r * if wheel > 0.0 { 0.9 } else { 1.1 }).clamp(2.0, 60.0);
        }

        if is_key_pressed(KeyCode::R) {
            self.auto = !self.auto;
        }
        if self.auto && self.last.is_none() {
            self.yaw += get_frame_time() * 0.3;
        }
    }

    fn camera(&self) -> Camera3D {
        Camera3D {
            position: vec3(
                self.r * self.pitch.cos() * self.yaw.cos(),
                self.r * self.pitch.sin(),
                self.r * self.pitch.cos() * self.yaw.sin(),
            ),
            target: Vec3::ZERO,
            up: Vec3::Y,
            fovy: 45.0_f32.to_radians(),
            projection: Projection::Perspective,
            ..Default::default()
        }
    }
}

fn extent(m: &Molecule) -> f32 {
    m.atoms.iter()
        .map(|a| (a.position[0].powi(2) + a.position[1].powi(2) + a.position[2].powi(2)).sqrt())
        .fold(0.0, f32::max)
}

#[macroquad::main("Chemlab")]
async fn main() {
    let mut molecules = library::all();
    let mut current = 0usize;
    select(&mut molecules, current);
    let mut lib_validation = molecules[current].1.validate();

    let mut editor = Editor::new();
    let mut preview: Option<Molecule> = None;
    let mut preview_validation = None;
    let mut tab = Tab::Editor;
    let mut orbit = Orbit::new();
    let mut slice_view =
        rendering::slice::SliceView::load(std::path::Path::new("h2_test.cube"))
            .map_err(|e| eprintln!("Cube: {e}"))
            .ok();
    let mut show_slice = false;
    let mut cloud = rendering::cloud::CloudView::new(
        chemistry::cube::CubeGrid::load(std::path::Path::new("h2_test.cube"))
            .map_err(|e| eprintln!("Cube: {e}"))
            .ok()
    );
    let mut show_cloud = false;
    hand::init();
    loop {
        hand::update();
        let p = pointer();
        clear_background(LIGHTGRAY);

        if tab != Tab::Editor {
            let area = Rect::new(0.0, TOP, screen_width(), screen_height() - TOP - 76.0);
            orbit.update(&p, area);
        }

        match tab {
            Tab::Library => draw_3d(&molecules[current].1, &orbit.camera()),
            Tab::Preview => {
                if let Some(m) = &preview {
                    draw_3d(m, &orbit.camera());
                }
            }
            Tab::Editor => {}
        }
        set_default_camera();

        let (w, h) = (screen_width(), screen_height());
        match tab {
            Tab::Library => {
                let mut changed = false;
                if button(Rect::new(0.0, h - 76.0, w / 2.0, 76.0), "<", false, &p) {
                    current = (current + molecules.len() - 1) % molecules.len();
                    changed = true;
                }
                if button(Rect::new(w / 2.0, h - 76.0, w / 2.0, 76.0), ">", false, &p) {
                    current = (current + 1) % molecules.len();
                    changed = true;
                }
                if changed {
                    select(&mut molecules, current);
                    lib_validation = molecules[current].1.validate();
                }
                draw_text(molecules[current].0, 10.0, TOP + 70.0, 32.0, BLACK);
            }
            Tab::Editor => editor.frame(),
            Tab::Preview => {
                if preview.is_none() {
                    draw_text("Editor is empty", 10.0, TOP + 70.0, 28.0, DARKGRAY);
                }
            }
        }
        let shown = match tab {
            Tab::Library => Some(&lib_validation),
            Tab::Preview => preview_validation.as_ref(),
            Tab::Editor => None,
        };
        if let Some(v) = shown {
            match v {
                Ok(_) => {
                    draw_text("Molecule is valid", 10.0, TOP + 30.0, 20.0, GREEN);
                }
                Err(errors) => {
                    draw_text("Molecule is invalid:", 10.0, TOP + 30.0, 20.0, RED);
                    for (i, error) in errors.iter().enumerate() {
                        draw_text(error, 10.0, TOP + 50.0 + i as f32 * 20.0, 20.0, RED);
                    }
                }
            }
        }

        let stats = match tab {
            Tab::Library => Some(molecules[current].1.stats()),
            Tab::Preview => preview.as_ref().map(|m| m.stats()),
            Tab::Editor => None,
        };
        if let Some(s) = &stats {
            ui::draw_molecule_card(s, screen_width() - 280.0, TOP + 10.0);
        }

        let tw = w / 3.0;
        let tabs = [(Tab::Library, "Library"), (Tab::Editor, "Editor"), (Tab::Preview, "3D preview")];
        for (k, (t, label)) in tabs.iter().enumerate() {
            if button(Rect::new(k as f32 * tw, 0.0, tw, TOP), label, tab == *t, &p) && tab != *t {
                tab = *t;
                if tab == Tab::Preview {
                    preview = editor.to_molecule().map(|(mut m, _root)| {
                        m.apply_layout_auto();
                        m
                    });
                    preview_validation = preview.as_ref().map(|m| m.validate());
                }
            }
        }

        hand::draw_cursor();

        editor.handle_undo();
        if Tab::Editor == tab{
            editor.dialogs();
        }

        if is_key_pressed(KeyCode::F1) {
            show_slice = !show_slice;
        }
        if show_slice {
            if let Some(view) = slice_view.as_mut() {
                view.draw();
            }
        }
        if is_key_pressed(KeyCode::F2) {
            show_cloud = !show_cloud;
        }
        if show_cloud {
            cloud.draw();
        }
        next_frame().await
    }
}