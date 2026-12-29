use elements_rs::BondsNumber;
use macroquad::prelude::Vec3;
use crate::chemistry::geometry::domain_directions;
use crate::chemistry::geometry::{electron_domains, lone_pairs, place_neighbors};
use elements_rs::ValenceElectrons;
use crate::chemistry::atom::covalent_radius;

use crate::chemistry::atom::Atom;
use crate::chemistry::bond::{Bond, BondOrder};

use std::collections::VecDeque;
use super::vec3::*;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Molecule {
    pub atoms: Vec<Atom>,
    pub bonds: Vec<Bond>
}

#[derive(Serialize, Deserialize)]
pub struct MoleculeStats {
    pub formula: String,
    pub mass: f64,
    pub atoms: usize,
    pub bonds: usize,
}

impl Molecule {

    pub fn stats(&self) -> MoleculeStats {
        use std::collections::BTreeMap;

        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut mass = 0.0;
        for a in &self.atoms {
            *counts.entry(a.element.symbol().to_string()).or_insert(0) += 1;
            mass += a.element.standard_atomic_weight();
        }

        let mut parts: Vec<String> = Vec::new();
        let mut push = |sym: &str, n: usize| {
            parts.push(if n == 1 { sym.to_string() } else { format!("{sym}{n}") });
        };

        if counts.contains_key("C") {
            for first in ["C", "H"] {
                if let Some(&n) = counts.get(first) {
                    push(first, n);
                }
            }
            for (sym, &n) in &counts {
                if sym != "C" && sym != "H" {
                    push(sym, n);
                }
            }
        } else {
            for (sym, &n) in &counts {
                push(sym, n);
            }
        }

        MoleculeStats {
            formula: parts.concat(),
            mass,
            atoms: self.atoms.len(),
            bonds: self.bonds.len(),
        }
    }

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

    pub fn neighbors_of(&self, index: usize) -> Vec<usize> {
        self.bonds
            .iter()
            .filter_map(|bond| {
                let [a, b] = bond.atoms;
                if a == index {
                    Some(b)
                } else if b == index {
                    Some(a)
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn layout_bfs(&self, root: usize) -> Vec<Option<V3>> {
        let n = self.atoms.len();
        let mut positions: Vec<Option<V3>> = vec![None; n];
        let mut parent: Vec<Option<usize>> = vec![None; n];
        let mut queue = VecDeque::new();

        positions[root] = Some([0.0, 0.0, 0.0]);
        queue.push_back(root);

        while let Some(cur) = queue.pop_front() {
            let cur_pos = positions[cur].unwrap();

            let all_neighbors = self.neighbors_of(cur);
            let children: Vec<usize> = all_neighbors
                .iter()
                .copied()
                .filter(|&i| positions[i].is_none())
                .collect();

            if children.is_empty() {
                continue;
            }

            let domains = electron_domains(
                all_neighbors.len(),
                self.atoms[cur].element.valence_electrons(),
                self.bond_order_sum_of(cur),
            );

            let Some(dirs) = domain_directions(domains) else { continue };
            let mut dirs: Vec<V3> = dirs.into_iter().map(|d| [d.x, d.y, d.z]).collect();

            squeeze_lone_pairs(&mut dirs, all_neighbors.len(), domains);

            if let Some(p) = parent[cur] {
                let to_parent = sub(positions[p].unwrap(), cur_pos);
                let (axis, angle) = rotation_aligning(dirs[0], to_parent);
                for d in dirs.iter_mut() {
                    *d = rotate_around(*d, axis, angle);
                }
            }

            let skip = if parent[cur].is_some() { 1 } else { 0 };

            for (&child, &dir) in children.iter().zip(dirs.iter().skip(skip)) {
                let len = covalent_radius(self.atoms[cur].element.symbol()).unwrap_or(0.0)
                    + covalent_radius(self.atoms[child].element.symbol()).unwrap_or(0.0);

                positions[child] = Some(add(cur_pos, scale(normalize(dir), len)));
                parent[child] = Some(cur);
                queue.push_back(child);
            }
        }
        positions
    }

    pub fn bond_order_sum_of(&self, index: usize) -> u8 {
        self.bonds
            .iter()
            .filter(|b| b.atoms.contains(&index))
            .map(|b| match b.bond_order {
                BondOrder::Single => 1,
                BondOrder::Double => 2,
                BondOrder::Triple => 3,
            })
            .sum()
    }

    pub fn apply_layout(&mut self, root: usize) {
        let positions = self.layout_bfs(root);
        for (atom, pos) in self.atoms.iter_mut().zip(positions) {
            if let Some(p) = pos {
                atom.position = p;
            }
        }
        self.relax(300);
    }

    pub fn apply_layout_auto(&mut self) {
        let n = self.atoms.len();
        let mut comp = vec![usize::MAX; n];
        let mut comps: Vec<Vec<usize>> = Vec::new();

        for start in 0..n {
            if comp[start] != usize::MAX {
                continue;
            }
            let id = comps.len();
            let mut members = vec![start];
            comp[start] = id;
            let mut k = 0;
            while k < members.len() {
                for nb in self.neighbors_of(members[k]) {
                    if comp[nb] == usize::MAX {
                        comp[nb] = id;
                        members.push(nb);
                    }
                }
                k += 1;
            }
            comps.push(members);
        }
        let mut cursor = 0.0f32;
        for members in &comps {
            let root = *members
                .iter()
                .max_by_key(|&&i| self.neighbors_of(i).len())
                .unwrap();
            let positions = self.layout_bfs(root);
        
            let pts: Vec<V3> = members.iter().filter_map(|&i| positions[i]).collect();
            let mut c = [0.0f32; 3];
            for p in &pts {
                c = add(c, *p);
            }
            let c = scale(c, 1.0/pts.len().max(1) as f32);
            let radius = pts.iter().map(|p| length(sub(*p, c))).fold(0.0, f32::max);

            let shift = [cursor + radius, 0.0, 0.0];
            for &i in members {
                if let Some(p) = positions[i] {
                    self.atoms[i].position = add(sub(p, c), shift);
                }
            }
            cursor += 2.0 * radius + 3.0;
        }

        self.relax(300);
        self.center();
    }

    pub fn center(&mut self) {
        let n = self.atoms.len() as f32;
        let mut c = [0.0f32; 3];
        for a in &self.atoms {
            for i in 0..3 { c[i] += a.position[i] / n; }
        }
        for a in &mut self.atoms {
            for i in 0..3 { a.position[i] -= c[i]; }
        }
    }

    pub fn relax(&mut self, iterations: usize) {
        let n = self.atoms.len();
        let mut pos: Vec<V3> = self.atoms.iter().map(|a| a.position).collect();

        for (i, p)in pos.iter_mut().enumerate() {
            for k in 0..3 {
                p[k] += 0.02 * (((i * 31 + k * 17) % 8) as f32 - 3.0);
            }
        }

        let radius = |i: usize| covalent_radius(self.atoms[i].element.symbol()).unwrap_or(0.7);
        let mut constrains: Vec<(usize, usize, f32)> = Vec::new();
        let mut skip_pair = vec![vec![false; n]; n];

        for b in &self.bonds {
            let [i, j] = b.atoms;
            constrains.push((i, j, radius(i) + radius(j)));
            skip_pair[i][j] = true;
            skip_pair[j][i] = true;
        }

        for c in 0..n {
            let nb = self.neighbors_of(c);
            let domains = electron_domains(
                nb.len(),
                self.atoms[c].element.valence_electrons(),
                self.bond_order_sum_of(c),
            );
            let Some(deg) = ideal_angle_deg(nb.len(), domains) else { continue };
            let cos = deg.to_radians().cos();
            let rc = radius(c);
            for x in 0..nb.len() {
                for y in (x + 1)..nb.len() {
                    let (i, j) = (nb[x], nb[y]);
                    if skip_pair[i][j] {
                        continue;
                    }
                    let (a, b) = (rc + radius(i), rc + radius(j));
                    constrains.push((i, j, (a * a + b * b -2.0 * a * b * cos).sqrt()));
                    skip_pair[i][j] = true;
                    skip_pair[j][i] = true;
                }
            }
        }

        const MIN_DEST: f32 = 1.8;
        for _ in 0..iterations {
            for &(i, j, d0) in &constrains {
                let delta = sub(pos[j], pos[i]);
                let d = length(delta);
                if d < 1e-6 {
                    continue;
                }
                let corr = scale(delta, 0.5 * (d - d0) / d);
                pos[i] = add(pos[i], corr);
                pos[j] = sub(pos[j], corr);
            }
            for i in 0..n {
                for j in (i + 1)..n {
                    if skip_pair[i][j] {
                        continue;
                    }
                    let delta = sub(pos[j], pos[i]);
                    let d = length(delta);
                    if d < MIN_DEST && d > 1e-6 {
                        let corr = scale(delta, 0.5 * (d - MIN_DEST) / d);
                        pos[i] = add(pos[i], corr);
                        pos[j] = sub(pos[j], corr);
                    }
                }
            }
        }

        for (a, p) in self.atoms.iter_mut().zip(pos) {
            a.position = p;
        }
    }



    
}

fn squeeze_lone_pairs(dirs: &mut [V3], bonded: usize, domains: usize) {
    if domains != 4 {
        return;
    }
    let lone = domains - bonded;
    let target_deg = match (bonded, lone) {
        (2, 2) => 104.5_f32,
        (3, 1) => 107.0_f32,
        _ => return,
    };
    let target = target_deg.to_radians();

    let sum = dirs[..bonded].iter().fold([0.0; 3], |acc, &d| add(acc, d));
    let axis = normalize(sum);

    let phi = if bonded == 2 {
        target / 2.0
    } else {
        ((target.cos() + 0.5) / 1.5).sqrt().acos()
    };

    for d in dirs[..bonded].iter_mut() {
        let along = dot(*d, axis);
        let perp = normalize(sub(*d, scale(axis, along)));
        *d = add(scale(axis, phi.cos()), scale(perp, phi.sin()));
    }
}

fn ideal_angle_deg(neighbors: usize, domains: usize) -> Option<f32> {
    match (domains, neighbors) {
        (2, _) => Some(180.0),
        (3, _) => Some(120.0),
        (4, 2) => Some(104.5),
        (4, 3) => Some(107.0),
        (4, _) => Some(109.5),
        _ => None,
    }
}

#[cfg(test)]
mod bfs_tests {
    use super::*;
    use crate::chemistry::vec3::*;
    use elements_rs::Element;

    fn angle_deg(a: V3, center: V3, b: V3) -> f32 {
        let u = normalize(sub(a, center));
        let v = normalize(sub(b, center));
        dot(u, v).clamp(-1.0, 1.0).acos().to_degrees()
    }

    fn ethane() -> Molecule {
        let c = || Atom { element: Element::C, position: [0.0; 3] };
        let h = || Atom { element: Element::H, position: [0.0; 3] };
        
        let mut m = Molecule { atoms: vec![c(), c(), h(), h(), h(), h(), h(), h()], bonds: vec![] };
    
        m.add_bond(0, 1, BondOrder::Single).unwrap();
        for hh in [2, 3, 4] { m.add_bond(0, hh, BondOrder::Single).unwrap(); }
        for hh in [5, 6, 7] { m.add_bond(1, hh, BondOrder::Single).unwrap(); }
        m
    }

    #[test]
    fn ethane_all_atoms_placed() {
        let m = ethane();
        let pos = m.layout_bfs(0);
        assert!(pos.iter().all(|p| p.is_some()));
        assert!(pos.iter().flatten().all(|p| p.iter().all(|x| x.is_finite())));
    }

    #[test]
    fn ethane_tetrahedral_at_second_carbon() {
        let m = ethane();
        let pos: Vec<V3> = m.layout_bfs(0).into_iter().map(|p| p.unwrap()).collect();

        for hh in [5, 6, 7] {
            let angle = angle_deg(pos[5], pos[1], pos[6]);
            assert!((angle - 109.5).abs() < 1.0);
        }

        let a = angle_deg(pos[5], pos[1], pos[6]);
        assert!((a - 109.5).abs() < 0.5, "H-C-H: {a}");
    }

    #[test]
    fn water_angle() {
        let m = {
            let o = || Atom { element: Element::O, position: [0.0; 3] };
            let h = || Atom { element: Element::H, position: [0.0; 3] };
            let mut m = Molecule { atoms: vec![o(), h(), h()], bonds: vec![] };
            m.add_bond(0, 1, BondOrder::Single).unwrap();
            m.add_bond(0, 2, BondOrder::Single).unwrap();
            m
        };
        let pos: Vec<V3> = m.layout_bfs(0).into_iter().map(|p| p.unwrap()).collect();
        let a = angle_deg(pos[1], pos[0], pos[2]);
        assert!((a - 104.5).abs() < 0.5, "H-O-H: {a}");
    }

    #[test]
    fn ammonia_angle() {
        let m = {
            let n = || Atom { element: Element::N, position: [0.0; 3] };
            let h = || Atom { element: Element::H, position: [0.0; 3] };
            let mut m = Molecule { atoms: vec![n(), h(), h(), h()], bonds: vec![] };
            m.add_bond(0, 1, BondOrder::Single).unwrap();
            m.add_bond(0, 2, BondOrder::Single).unwrap();
            m.add_bond(0, 3, BondOrder::Single).unwrap();
            m
        };
        let pos: Vec<V3> = m.layout_bfs(0).into_iter().map(|p| p.unwrap()).collect();
        let a = angle_deg(pos[1], pos[0], pos[2]);
        assert!((a - 107.0).abs() < 1.0, "H-N-H: {a}");
    }

    
}

pub mod library {
    use super::*;
    use elements_rs::Element;
    use elements_rs::Element::*;
    use BondOrder::{Single as Sin, Double as Dou, Triple as Tri};

    fn build(elements: &[Element], bonds: &[(usize, usize, BondOrder)]) -> Molecule {
        let atoms = elements
            .iter()
            .cloned()
            .map(|element| Atom { element, position: [0.0; 3] })
            .collect();
        let mut m = Molecule { atoms, bonds: vec![] };
        for &(a, b, order) in bonds {
            m.add_bond(a, b, order).unwrap();
        }
        m
    }
    

    pub fn all() -> Vec<(&'static str, Molecule)> {
        vec![
            ("Water", build(&[O, H, H], &[(0, 1, Sin), (0, 2, Sin)])),
            ("Ammonia", build(&[N, H, H, H], &[(0, 1, Sin), (0, 2, Sin), (0, 3, Sin)])),
            ("Methane", build(&[C, H, H, H, H], &[(0, 1, Sin), (0, 2, Sin), (0, 3, Sin), (0, 4, Sin)])),
            ("Ethane", build(&[C, C, H, H, H, H, H, H], &[(0, 1, Sin), (0, 2, Sin), (0, 3, Sin), (0, 4, Sin), (1, 5, Sin), (1, 6, Sin), (1, 7, Sin)])),
            ("Propene", build(&[C, C, C, H, H, H, H, H], &[(0, 1, Dou), (1, 2, Sin), (0, 3, Sin), (0, 4, Sin), (1, 5, Sin), (1, 6, Sin), (2, 7, Sin)])),
            ("Carbon Dioxide", build(&[O,C,O], &[(0,1,Dou),(1,2,Dou)])),
            ("Sulfur Hexafluoride", build(&[S,F,F,F,F,F,F], &[(0,1,Sin),(0,2,Sin),(0,3,Sin),(0,4,Sin),(0,5,Sin),(0,6,Sin)])),
            ("Methanol", build(&[C,O,H,H,H,H], &[(0,1,Sin),(0,2,Sin),(0,3,Sin),(0,4,Sin),(1,5,Sin)])),
            ("Formaldehyde", build(&[C,O,H,H], &[(0,1,Dou),(0,2,Sin),(0,3,Sin)])),
            ("Formic Acid", build(&[C,O,O,H,H], &[(0,1,Dou),(0,2,Sin),(1,3,Sin),(2,4,Sin)])),
            ("Acetic Acid", build(&[C,C,O,O,H,H,H,H], &[(0,1,Sin),(0,2,Sin),(1,3,Dou),(1,4,Sin),(0,5,Sin),(0,6,Sin),(3,7,Sin)])),
            ("Acetylene", build(&[C,C,H,H], &[(0,1,Tri),(0,2,Sin),(1,3,Sin)])),
            ("Ethylene", build(&[C,C,H,H,H,H], &[(0,1,Dou),(0,2,Sin),(0,3,Sin),(1,4,Sin),(1,5,Sin)])),

        ]
    }
}