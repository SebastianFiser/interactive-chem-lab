mod chemistry;
mod rendering;
use macroquad::prelude::*;
use chemistry::atom::Atom;
use chemistry::bond::Bond;
use chemistry::bond::BondOrder;
use rendering::molecule_view::draw_molecule;
use chemistry::molecule::Molecule;
use elements_rs::{Element as RsElement, Electronegativity as RsElectronegativity, AtomicNumber as RsAtomicNumber, ValenceElectrons as RsValenceElectrons, BondsNumber as RsBondsNumber};
use std::str::FromStr;

#[macroquad::main("Chemlab")]
async fn main() {
    
    let mut car_dioxide = Molecule {
        atoms: vec![
            Atom { element: RsElement::C, position: [0.0, 0.0, 0.0] },
            Atom { element: RsElement::O, position: [1.16, 0.0, 0.0] },
            Atom { element: RsElement::O, position: [-1.16, 0.0, 0.0] },    
        ],
        bonds: vec![
            Bond { atoms: [0, 1], bond_order: BondOrder::Double },
            Bond { atoms: [0, 2], bond_order: BondOrder::Double }
        ],
    };

    let validation = car_dioxide.validate();

    let layout_ok = if let Some(positions) = car_dioxide.layout() {
        for (atom, p) in car_dioxide.atoms.iter_mut().zip(positions) {
            atom.position = p.to_array();
        }
        true
    } else {
        false
    };


    loop {
        let mut r = 5.0;
        let mut speed = 0.5;
        let time = get_time();
        let angle = time as f32 * speed;
    
        let camera = Camera3D {
            position: vec3(r * angle.cos(), 3.0, r * angle.sin()),
            target: vec3(0.0, 0.0, 0.0),
            up: vec3(0.0, 1.0, 0.0),
            fovy: 45.0_f32.to_radians(),
            projection: Projection::Perspective,
            ..Default::default()
        };
        clear_background(LIGHTGRAY);

        set_camera(&camera);
        let time = get_time();
        
        draw_grid(10, 1.0, BLACK, GRAY);
        draw_molecule(&car_dioxide);
    
        set_default_camera();

        draw_text(&format!("{} FPS", get_fps()), 10.0, 120.0, 24.0, DARKGRAY);
        match &validation {
            Ok(_) => {
                draw_text("Molecule is valid", 10.0, 20.0, 20.0, GREEN);
            },
            Err(errors) => {
                draw_text("Molecule is invalid:", 10.0, 20.0, 20.0, RED);
                for (i, error) in errors.iter().enumerate() {
                    draw_text(error, 10.0, 40.0 + i as f32 * 20.0, 20.0, RED);
                }
            }
        }
        if !layout_ok {
            draw_text("Molecule layout failed", 10.0, 60.0, 20.0, RED);
        }

        next_frame().await
    }
}