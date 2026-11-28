#[derive(Debug, Clone, Copy)]
pub struct Bond {
    pub atoms: [usize; 2],
    pub bond_order: BondOrder
}

#[derive(Debug, Clone, Copy)]
pub enum BondOrder {
    Single,
    Double,
    Triple
}