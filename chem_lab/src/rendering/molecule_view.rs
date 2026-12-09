use macroquad::prelude::*;
use elements_rs::{Element as RsElement, Electronegativity as RsElectronegativity, AtomicNumber as RsAtomicNumber, ValenceElectrons as RsValenceElectrons, BondsNumber as RsBondsNumber};
use crate::chemistry::molecule::Molecule;
use crate::chemistry::bond::BondOrder;

const molecule_downscale_coeff: f32 = 0.9;

pub fn draw_molecule(molecule: &Molecule) {
    for atom in &molecule.atoms {
            let p = atom.position;
            match atom.element {
                RsElement::H => draw_sphere(vec3(p[0], p[1], p[2]), 0.39 * molecule_downscale_coeff, None, GRAY),
                RsElement::O => draw_sphere(vec3(p[0], p[1], p[2]), 0.66 * molecule_downscale_coeff, None, RED),
                RsElement::C => draw_sphere(vec3(p[0], p[1], p[2]), 0.76 * molecule_downscale_coeff, None, BLACK),
                RsElement::N => draw_sphere(vec3(p[0], p[1], p[2]), 0.71 * molecule_downscale_coeff, None, BLUE),
                _ => draw_sphere(vec3(p[0], p[1], p[2]), 0.5 * molecule_downscale_coeff, None, GRAY)
            }
    }
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();

    for bond in &molecule.bonds {
        let a = &molecule.atoms[bond.atoms[0]];
        let b = &molecule.atoms[bond.atoms[1]];
        let p1 = vec3(a.position[0], a.position[1], a.position[2]);
        let p2 = vec3(b.position[0], b.position[1], b.position[2]);
        
        let dir = (p2 - p1).normalize();
        let helper = if dir.dot(Vec3::Y).abs() > 0.99 { Vec3::X } else { Vec3::Y };
        let perp = dir.cross(helper).normalize();
        let offsets: &[f32] = match bond.bond_order {
            BondOrder::Single => &[0.0],
            BondOrder::Double => &[-0.08, 0.08],
            BondOrder::Triple => &[-0.12, 0.0, 0.12],
        };
        for off in offsets {
            let shift = perp * *off;
            push_stick(&mut vertices, &mut indices, p1 + shift, p2 + shift, 0.05 * molecule_downscale_coeff, BLACK);
        }
    }
    if !indices.is_empty() {
        draw_mesh(&Mesh { vertices, indices, texture: None});
    }
        
}
    


fn push_stick(
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u16>,
    p1: Vec3,
    p2: Vec3,
    radius: f32,
    color: Color,
) {
    const SIDES: usize = 8;

    let dir = (p2 - p1).normalize();
    let helper = if dir.dot(Vec3::Y).abs() > 0.99 { Vec3::X } else { Vec3::Y };
    let u = dir.cross(helper).normalize();
    let v = dir.cross(u).normalize();

    let base = vertices.len() as u16;
    for i in 0..SIDES {
        let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
        let offset = (u * a.cos() + v * a.sin()) * radius;
        vertices.push(Vertex::new2(p1 + offset, vec2(0.0, 0.0), color));
        vertices.push(Vertex::new2(p2 + offset, vec2(0.0, 0.0), color));
    }
    for i in 0..SIDES {
        let i0 = base + (2 * i) as u16;
        let i1 = base + (2 * ((i + 1) % SIDES)) as u16;
        indices.extend_from_slice(&[i0, i0 + 1, i1 + 1, i0, i1 + 1, i1]);
    }
}