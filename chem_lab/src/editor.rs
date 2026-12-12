use macroquad::prelude::*;
use elements_rs::Element as RsElement;
use crate::chemistry::atom::Atom;
use crate::chemistry::bond::{Bond, BondOrder};
use crate::chemistry::molecule::Molecule;
use crate::rendering::element_style::style_of;
use crate::ui::{button, pointer, Pointer};

const ATOM_R: f32 = 26.0;
pub const TOP: f32 = 56.0;    // výška lišty se záložkami
const BOTTOM: f32 = 76.0;     // výška palety nástrojů

fn element_for(i: usize) -> RsElement {
    match i {
        0 => RsElement::C,
        1 => RsElement::H,
        2 => RsElement::O,
        _ => RsElement::N,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Move,
    Add(usize), // index do element_for
    Bond,
    Erase,
}

struct DraftAtom {
    element: RsElement,
    pos: Vec2,
}

struct DraftBond {
    a: usize,
    b: usize,
    order: BondOrder,
}

pub struct Editor {
    atoms: Vec<DraftAtom>,
    bonds: Vec<DraftBond>,
    tool: Tool,
    dragging: Option<usize>,
    bond_start: Option<usize>,
}

impl Editor {
    pub fn new() -> Self {
        Self { atoms: vec![], bonds: vec![], tool: Tool::Add(0), dragging: None, bond_start: None }
    }

    /// Zpracuje vstup a nakreslí editor. Volej každý snímek na záložce Editor.
    pub fn frame(&mut self) {
        let p = pointer();
        let in_canvas = p.pos.y > TOP && p.pos.y < screen_height() - BOTTOM;

        if p.pressed && in_canvas {
            self.on_press(p.pos);
        }
        if !p.down {
            self.dragging = None;
        }
        if let Some(i) = self.dragging {
            self.atoms[i].pos = p.pos;
        }

        self.draw_graph();
        self.palette(&p);
    }

    fn atom_at(&self, pos: Vec2) -> Option<usize> {
        self.atoms.iter().rposition(|a| a.pos.distance(pos) < ATOM_R)
    }

    fn on_press(&mut self, pos: Vec2) {
        let hit = self.atom_at(pos);
        match self.tool {
            Tool::Move => self.dragging = hit,
            Tool::Add(i) => {
                if hit.is_none() {
                    self.atoms.push(DraftAtom { element: element_for(i), pos });
                }
            }
            Tool::Bond => {
                if let Some(i) = hit {
                    match self.bond_start.take() {
                        Some(s) if s != i => self.toggle_bond(s, i),
                        _ => self.bond_start = Some(i),
                    }
                }
            }
            Tool::Erase => {
                if let Some(i) = hit {
                    self.remove_atom(i);
                }
            }
        }
    }

    /// Žádná vazba -> jednoduchá -> dvojná -> trojná -> smazat.
    fn toggle_bond(&mut self, a: usize, b: usize) {
        let found = self
            .bonds
            .iter()
            .position(|x| (x.a == a && x.b == b) || (x.a == b && x.b == a));
        match found {
            None => self.bonds.push(DraftBond { a, b, order: BondOrder::Single }),
            Some(k) => {
                let next = match self.bonds[k].order {
                    BondOrder::Single => Some(BondOrder::Double),
                    BondOrder::Double => Some(BondOrder::Triple),
                    BondOrder::Triple => None,
                };
                match next {
                    Some(o) => self.bonds[k].order = o,
                    None => {
                        self.bonds.remove(k);
                    }
                }
            }
        }
    }

    fn remove_atom(&mut self, i: usize) {
        self.atoms.remove(i);
        self.bonds.retain(|b| b.a != i && b.b != i);
        for b in &mut self.bonds {
            if b.a > i { b.a -= 1; }
            if b.b > i { b.b -= 1; }
        }
        self.bond_start = None;
        self.dragging = None;
    }

    fn draw_graph(&self) {
        for b in &self.bonds {
            let (pa, pb) = (self.atoms[b.a].pos, self.atoms[b.b].pos);
            let d = (pb - pa).normalize_or_zero();
            let perp = vec2(-d.y, d.x);
            let offsets: &[f32] = match b.order {
                BondOrder::Single => &[0.0],
                BondOrder::Double => &[-5.0, 5.0],
                BondOrder::Triple => &[-8.0, 0.0, 8.0],
            };
            for o in offsets {
                let s = perp * *o;
                draw_line(pa.x + s.x, pa.y + s.y, pb.x + s.x, pb.y + s.y, 3.0, BLACK);
            }
        }
        for (i, a) in self.atoms.iter().enumerate() {
            let sym = a.element.symbol();
            let style = style_of(&sym);
            draw_circle(a.pos.x, a.pos.y, ATOM_R, style.color);
            if self.bond_start == Some(i) {
                draw_circle_lines(a.pos.x, a.pos.y, ATOM_R + 4.0, 3.0, BLUE);
            }
            draw_text(&sym, a.pos.x - 7.0, a.pos.y + 8.0, 28.0, BLACK);
        }
    }

    fn palette(&mut self, p: &Pointer) {
        let w = screen_width() / 8.0;
        let y = screen_height() - BOTTOM;
        let tools: [(&str, Tool); 7] = [
            ("Move", Tool::Move),
            ("C", Tool::Add(0)),
            ("H", Tool::Add(1)),
            ("O", Tool::Add(2)),
            ("N", Tool::Add(3)),
            ("Bond", Tool::Bond),
            ("Delete", Tool::Erase),
        ];
        for (k, (label, t)) in tools.iter().enumerate() {
            if button(Rect::new(k as f32 * w, y, w, BOTTOM), label, self.tool == *t, p) {
                self.tool = *t;
                self.bond_start = None;
            }
        }
        if button(Rect::new(7.0 * w, y, w, BOTTOM), "Nový", false, p) {
            self.atoms.clear();
            self.bonds.clear();
            self.bond_start = None;
            self.dragging = None;
        }
    }

    /// Nakreslený graf -> Molecule + index kořene pro BFS.
    pub fn to_molecule(&self) -> Option<(Molecule, usize)> {
        if self.atoms.is_empty() {
            return None;
        }
        let atoms: Vec<Atom> = self
            .atoms
            .iter()
            .map(|a| Atom { element: a.element.clone(), position: [0.0; 3] })
            .collect();
        let bonds: Vec<Bond> = self
            .bonds
            .iter()
            .map(|b| Bond { atoms: [b.a, b.b], bond_order: b.order })
            .collect();

        let mut degree = vec![0usize; self.atoms.len()];
        for b in &self.bonds {
            degree[b.a] += 1;
            degree[b.b] += 1;
        }
        let root = (0..degree.len()).max_by_key(|&i| degree[i]).unwrap();

        Some((Molecule { atoms, bonds }, root))
    }
}