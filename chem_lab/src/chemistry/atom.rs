use elements_rs::{Element as RsElement, Electronegativity as RsElectronegativity, AtomicNumber as RsAtomicNumber, ValenceElectrons as RsValenceElectrons, BondsNumber as RsBondsNumber};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Atom {
    pub element: RsElement,
    pub position: [f32; 3]
}

pub fn covalent_radius(symbol: &str) -> Option<f32> {
    match symbol {
        "H" => Some(0.31),
        "C" => Some(0.76),
        "N" => Some(0.71),
        "O" => Some(0.66),
        "F" => Some(0.57),
        "P" => Some(1.07),
        "S" => Some(1.05),
        "Cl" => Some(1.02),
        _ => None,
    }
}
