use macroquad::prelude::*;
use elements_rs::{Element as RsElement, Electronegativity as RsElectronegativity, AtomicNumber as RsAtomicNumber, ValenceElectrons as RsValenceElectrons, BondsNumber as RsBondsNumber};
use crate::chemistry::molecule::Molecule;

pub fn draw_molecule(molecule: &Molecule) {
    for atom in &molecule.atoms {
            let p = atom.position;
            match atom.element {
                RsElement::H => draw_sphere(vec3(p[0], p[1], p[2]), 0.31, None, GRAY),
                RsElement::O => draw_sphere(vec3(p[0], p[1], p[2]), 0.66, None, RED),
                _ => draw_sphere(vec3(p[0], p[1], p[2]), 0.5, None, GRAY)
            }
        }
        for bond in &molecule.bonds {
            for range in 0..20 {
                let a = &molecule.atoms[bond.atoms[0]];
                let b = &molecule.atoms[bond.atoms[1]];
                let p1 = vec3(a.position[0], a.position[1], a.position[2]);
                let p2 = vec3(b.position[0], b.position[1], b.position[2]);
                let t = range as f32 / 20.0;
                let p = p1.lerp(p2, t);
                draw_sphere(p, 0.05, None, BLACK);
            }
        }
    
}