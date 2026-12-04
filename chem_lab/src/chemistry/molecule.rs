use elements_rs::BondsNumber;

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
            let value = match bond.bond_order {
                BondOrder::Single => 1,
                BondOrder::Double => 2,
                BondOrder::Triple => 3,
            };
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
}