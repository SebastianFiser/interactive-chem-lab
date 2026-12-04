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
    let hyd_r = 0.96;
    let half_ang = 104.5_f32.to_radians() / 2.0;
    let hyd_y = hyd_r * half_ang.cos();
    let hyd_x = hyd_r * half_ang.sin();

    let mut water = Molecule {
        atoms: vec![
            Atom {
                element: RsElement::O,
                position: [0.0, 0.0, 0.0]
            },
            Atom {
                element: RsElement::H,
                position: [hyd_x, hyd_y, 0.0]
            },
            Atom {
                element: RsElement::H,
                position: [-hyd_x, hyd_y, 0.0]
            }
        ],
        bonds: vec![
            Bond {
                atoms: [0, 1],
                bond_order: chemistry::bond::BondOrder::Single
            },
            Bond {
                atoms: [0, 2],
                bond_order: chemistry::bond::BondOrder::Single
            }
        ]

    };

    match water.validate() {
        Ok(_) => println!("Water molecule is valid"),
        Err(errors) => {
            for error in errors {
                println!("Error: {}", error);
            }
        }
    }
    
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
        draw_molecule(&water);

        set_default_camera();

        next_frame().await
    }
}