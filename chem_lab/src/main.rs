mod chemistry;
mod rendering;
mod ui;
mod editor;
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

fn draw_3d(molecule: &Molecule, r: f32) {
    let angle = get_time() as f32 * 0.5;
    let camera = Camera3D {
        position: vec3(r * angle.cos(),r * 0.6,r * angle.sin()),
        target: vec3(0.0, 0.0, 0.0),
        up: vec3(0.0, 1.0, 0.0),
        fovy: 45.0_f32.to_radians(),
        projection: Projection::Perspective,
        ..Default::default()
    };
    set_camera(&camera);
    draw_grid(10, 1.0, BLACK, GRAY);
    draw_molecule(molecule);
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
    let mut cam_r = 6.0_f32;
    loop {
        let p = pointer();
        clear_background(LIGHTGRAY);

        let (_, wheel) = mouse_wheel();
        if wheel != 0.0 && tab != Tab::Editor {
            cam_r = (cam_r * if wheel > 0.0 { 0.9 } else { 1.1 }).clamp(2.0, 60.0);
        }

        match tab {
            Tab::Library => draw_3d(&molecules[current].1, cam_r),
            Tab::Preview => {
                if let Some(m) = &preview {
                    draw_3d(m, cam_r);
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

        next_frame().await
    }
}