use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct Bond {
    pub atoms: [usize; 2],
    pub bond_order: BondOrder
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub enum BondOrder {
    Single,
    Double,
    Triple
}

impl BondOrder {
    pub fn value(self) -> u8 {
        match self {
            BondOrder::Single => 1,
            BondOrder::Double => 2,
            BondOrder::Triple => 3
        }
    }
}