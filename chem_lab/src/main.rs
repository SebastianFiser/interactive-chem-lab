mod chemistry;
use macroquad::prelude::*;
use chemistry::atom::Atom;
use chemistry::bond::Bond;
use chemistry::bond::BondOrder;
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

    (&mut water).add_bond(0, 1, chemistry::bond::BondOrder::Single).unwrap();
    (&mut water).add_bond(0, 2, chemistry::bond::BondOrder::Single).unwrap();
    
    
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

        for atom in &water.atoms {
            let p = atom.position;
            match atom.element {
                RsElement::H => draw_sphere(vec3(p[0], p[1], p[2]), 0.186, None, GRAY),
                RsElement::O => draw_sphere(vec3(p[0], p[1], p[2]), 0.396, None, RED),
                _ => draw_sphere(vec3(p[0], p[1], p[2]), 0.5, None, GRAY)
            }
        }
        for bond in &water.bonds {
            for range in 0..20 {
                let a = &water.atoms[bond.atoms[0]];
                let b = &water.atoms[bond.atoms[1]];
                let p1 = vec3(a.position[0], a.position[1], a.position[2]);
                let p2 = vec3(b.position[0], b.position[1], b.position[2]);
                let t = range as f32 / 20.0;
                let p = p1.lerp(p2, t);
                draw_sphere(p, 0.05, None, BLACK);
            }
        }
        draw_grid(10, 1.0, BLACK, GRAY);

        set_default_camera();

        next_frame().await
    }
}