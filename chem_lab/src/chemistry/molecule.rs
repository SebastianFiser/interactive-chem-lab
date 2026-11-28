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
}