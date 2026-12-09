use elements_rs::BondsNumber;
use macroquad::prelude::Vec3;
use crate::chemistry::geometry::{electron_domains, lone_pairs, place_neighbors};
use elements_rs::ValenceElectrons;
use crate::chemistry::atom::covalent_radius;

use crate::chemistry::atom::Atom;
use crate::chemistry::bond::{Bond, BondOrder};

pub struct Molecule {
    pub atoms: Vec<Atom>,
    pub bonds: Vec<Bond>
}

impl Molecule {
    pub fn add_bond(&mut self, a: usize, b: usize, bond_order: BondOrder) -> Result<(), String> {
        if a >= self.atoms.len() || b >= self.atoms.len() {
            return Err("Atom index out of bounds".to_string());
        }
        if a == b {
            return Err("Cannot create a bond between the same atom".to_string());
        }
        self.bonds.push(Bond {
            atoms: [a, b],
            bond_order
        });
        Ok(())
    }
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut counts = vec![0u8; self.atoms.len()];

        for bond in &self.bonds {
            let value = bond.bond_order.value();
            counts[bond.atoms[0]] += value;
            counts[bond.atoms[1]] += value;
        }

        let mut errors: Vec<String> = Vec::new();
        for (i, atom) in self.atoms.iter().enumerate() {
            let (min, max) = atom.element.number_of_bonds();
            if counts[i] < min || counts[i] > max {
                errors.push(format!(
                    "Atom {} has {} bonds, but should have between {} and {} bonds",
                    atom.element.symbol(),
                    counts[i],
                    min,
                    max
                ));
            }
        }


        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
        
    } 
    fn central_atom(&self) -> Option<usize> {
        let mut counts = vec![0usize; self.atoms.len()];

        for bond in &self.bonds {
            counts[bond.atoms[0]] += 1;
            counts[bond.atoms[1]] += 1;
        }

        counts
            .iter()
            .enumerate()
            .max_by_key(|(_, c)| **c)
            .map(|(i, _)| i)

    }
    pub fn layout(&self) -> Option<Vec<Vec3>> {
        let center = self.central_atom()?;

        let neighbors: Vec<(usize, BondOrder)> = self
            .bonds
            .iter()
            .filter_map(|bond| {
                let [a, b] = bond.atoms;
                if a == center {
                    Some((b, bond.bond_order))
                } else if b == center {
                    Some((a, bond.bond_order))
                } else {
                    None
                }
            })
            .collect();

        let bond_order_sum: u8 = neighbors.iter().map(|(_, o)| o.value()).sum();

        let center_symbol = self.atoms[center].element.symbol();

        let lengths: Vec<f32> = neighbors
            .iter()
            .map(|(idx, _)| {
                let r_center = covalent_radius(center_symbol)?;
                let r_other = covalent_radius(self.atoms[*idx].element.symbol())?;
                Some(r_center + r_other)
            })
            .collect::<Option<Vec<f32>>>()?;

        let valence: u8 = self.atoms[center].element.valence_electrons();
        
        let lp = lone_pairs(valence, bond_order_sum);
        let domains = electron_domains(neighbors.len(), valence, bond_order_sum);
        let placed = place_neighbors(Vec3::ZERO, &lengths, domains, lp)?;

        let mut positions = vec![Vec3::ZERO; self.atoms.len()];
        for ((idx, _), pos) in neighbors.iter().zip(placed) {
            positions[*idx] = pos;
        }
        let a = (positions[1] - positions[0]).normalize();
        let b = (positions[2] - positions[0]).normalize();
        println!("{}", a.dot(b).acos().to_degrees()); 
        Some(positions)

    }
}