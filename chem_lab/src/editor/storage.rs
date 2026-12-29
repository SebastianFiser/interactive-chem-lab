use std::error::Error;
use std::fs;
use std::path::Path;

use macroquad::prelude::vec2;
use serde::{Deserialize, Serialize};

use super::*;

#[derive(Serialize, Deserialize)]
struct SavedAtom {
    symbol: String,
    pos: [f32; 2],
}

#[derive(Serialize, Deserialize)]
struct SavedBond {
    a: usize,
    b: usize,
    order: BondOrder,
}

#[derive(Serialize, Deserialize)]
struct SavedMolecule {
    atoms: Vec<SavedAtom>,
    bonds: Vec<SavedBond>,
}

impl Editor {
    pub fn save(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        let data = SavedMolecule {
            atoms: self
                .atoms
                .iter()
                .map(|at| SavedAtom {
                    symbol: at.element.symbol().to_string(),
                    pos: [at.pos.x, at.pos.y],
                })
                .collect(),
            bonds: self
                .bonds
                .iter()
                .map(|bd| SavedBond { a: bd.a, b: bd.b, order: bd.order })
                .collect(),
        };
        fs::write(path, serde_json::to_string_pretty(&data)?)?;
        Ok(())
    }

    pub fn load(&mut self, path: &Path) -> Result<(), Box<dyn Error>> {
        let data: SavedMolecule = serde_json::from_str(&fs::read_to_string(path)?)?;

        // Nejdřív všechno ověřit, editor měnit až potom.
        let mut atoms = Vec::new();
        for at in data.atoms {
            let element = RsElement::try_from(at.symbol.as_str())
                .map_err(|_| format!("neznámý prvek: {}", at.symbol))?;
            atoms.push(DraftAtom { element, pos: vec2(at.pos[0], at.pos[1]) });
        }

        let n = atoms.len();
        if data.bonds.iter().any(|bd| bd.a >= n || bd.b >= n || bd.a == bd.b) {
            return Err("neplatná vazba v souboru".into());
        }

        self.atoms = atoms;
        self.bonds = data
            .bonds
            .into_iter()
            .map(|bd| DraftBond { a: bd.a, b: bd.b, order: bd.order })
            .collect();

        // Staré indexy už nemusí platit.
        self.dragging = None;
        self.bond_start = None;
        self.selected = None;
        self.hover = None;
        Ok(())
    }
}
