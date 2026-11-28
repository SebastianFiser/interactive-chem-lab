use elements_rs::{Element as RsElement, Electronegativity as RsElectronegativity, AtomicNumber as RsAtomicNumber, ValenceElectrons as RsValenceElectrons, BondsNumber as RsBondsNumber};

pub struct Atom {
    pub element: RsElement,
    pub position: [f32; 3]
}