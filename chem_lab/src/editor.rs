use macroquad::prelude::*;
use elements_rs::{ AtomicNumber, BondsNumber, Electronegativity, Element as RsElement, ValenceElectrons};
use crate::chemistry::atom::Atom;
use crate::chemistry::bond::{Bond, BondOrder};
use crate::chemistry::molecule::Molecule;
use std::str::FromStr;
use crate::rendering::element_style::{style_of, ROWS};
use crate::ui::{button, pointer, Pointer, draw_molecule_card};
mod storage;
mod dialogs;
mod history;

const ATOM_R: f32 = 26.0;
pub const TOP: f32 = 56.0;  
const BOTTOM: f32 = 76.0;
const CELL_H: f32 = 44.0;     

fn default_valence(sym: &str) -> Option<u8> {
    Some(match sym {
        "H" | "F" | "Cl" | "Br" | "I" => 1,
        "O" | "S" | "Se" => 2,
        "B" | "N" | "P" | "As" => 3,
        "C" | "Si" | "Ge" => 4,
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Move,
    Add(&'static str),
    Bond,
    Erase,
}

#[derive(Clone)]
struct DraftAtom {
    element: RsElement,
    pos: Vec2,
}

#[derive(Clone)]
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
    drag_sym: Option<&'static str>,
    table_open: bool,
    zoom: f32,
    offset: Vec2,
    pan_last: Option<Vec2>,
    auto_h: bool,
    selected: Option<usize>,
    hover: Option<usize>,
    dialog: dialogs::Dialog,
    history: Vec<(Vec<DraftAtom>, Vec<DraftBond>)>,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            atoms: vec![],
            bonds: vec![],
            tool: Tool::Add("C"),
            dragging: None,
            bond_start: None,
            drag_sym: None,
            table_open: false,
            zoom: 1.0,
            offset: Vec2::ZERO,
            pan_last: None,
            auto_h: true,
            selected: None,
            hover: None,
            dialog: Default::default(),
            history: Vec::new(),
        }
    }

    fn to_screen(&self, w: Vec2) -> Vec2 { w * self.zoom + self.offset }
    fn to_world(&self, s: Vec2) -> Vec2 { ( s - self.offset ) / self.zoom }

    fn fit(&mut self) {
        if self.atoms.is_empty() {
            self.zoom = 1.0;
            self.offset = Vec2::ZERO;
            return;
        }
        let (mut lo, mut hi) = (self.atoms[0].pos, self.atoms[0].pos);
        for a in &self.atoms {
            lo = lo.min(a.pos);
            hi = hi.max(a.pos);
        }
        let size = (hi - lo) + Vec2::splat(4.0 * ATOM_R);
        let area = vec2(screen_width(), screen_height()- TOP - BOTTOM);
        self.zoom = (area.x / size.x).min(area.y / size.y).clamp(0.15, 2.0);
        let center = (lo + hi) / 2.0;
        self.offset = vec2(screen_width() / 2.0, TOP + area.y / 2.0) - center * self.zoom;
    }

    /// Zpracuje vstup a nakreslí editor. Volej každý snímek na záložce Editor.
    pub fn frame(&mut self) {
        let p = pointer();
        let panel = self.table_rect();
        let in_canvas = p.pos.y > TOP
            && p.pos.y < screen_height() - BOTTOM
            && !(self.table_open && panel.contains(p.pos));

        let (_, wheel) = mouse_wheel();
        let active = !self.dialog_open();

        if active && wheel != 0.0 && in_canvas {
            let before = self.to_world(p.pos);
            self.zoom = (self.zoom * if wheel > 0.0 { 1.1 } else { 1.0/1.1}).clamp(0.15, 4.0);
            self.offset = p.pos - before * self.zoom;
        }
        if active && is_mouse_button_pressed(MouseButton::Right) && in_canvas {
            self.pan_last = Some(p.pos);
        }
        if active && is_mouse_button_down(MouseButton::Right) {
            if let Some(last) = self.pan_last {
                self.offset += p.pos - last;
                self.pan_last = Some(p.pos);
            }
        } else {
            self.pan_last = None;
        }

        if is_key_pressed(KeyCode::F) {
            self.fit();
        }

        if active && p.pressed && in_canvas {
            self.on_press(self.to_world(p.pos));
        }

        if !p.down {
            self.dragging = None;
        }
        if let Some(i) = self.dragging {
            self.atoms[i].pos = self.to_world(p.pos);
        }

        self.hover = if in_canvas && self.dragging.is_none() && !p.down {
            self.atom_at(self.to_world(p.pos))
        } else {
            None
        };

        self.draw_graph();

        let pinned = if self.tool == Tool::Move { self.selected } else { None };
        if let Some(i) = self.dragging.or(self.hover).or(pinned) {
            self.draw_card(i);
        }

        if let Some((m, _)) = self.to_molecule() {
            draw_molecule_card(&m.stats(), 10.0, TOP + 10.0);
        }

        self.table(&p);

        if let Some(sym) = self.drag_sym {
            let c = style_of(sym).color;
            draw_circle(p.pos.x, p.pos.y, ATOM_R, Color::new(c.r, c.g, c.b, 0.5));
            if p.released {
                if in_canvas {
                    self.add_atom(sym, self.to_world(p.pos));
                }
                self.drag_sym = None;
            }
        }

        self.palette(&p);

    }

    fn atom_at(&self, pos: Vec2) -> Option<usize> {
        self.atoms.iter().rposition(|a| a.pos.distance(pos) < ATOM_R)
    }

    fn add_atom(&mut self, sym: &str, pos: Vec2) {
        if let Ok(element) = RsElement::from_str(sym) {
            self.snapshot();
            self.atoms.push(DraftAtom { element, pos });
        }
    }

    fn on_press(&mut self, pos: Vec2) {
        let hit = self.atom_at(pos);
        match self.tool {
            Tool::Move => {
                self.snapshot();
                self.dragging = hit;
                self.selected = hit;
            },
            Tool::Add(sym) => {
                if hit.is_none() {
                    self.add_atom(sym, pos);
                }
            }
            Tool::Bond => {
                if let Some(i) = hit {
                    self.snapshot();
                    match self.bond_start.take() {
                        Some(s) if s != i => self.toggle_bond(s, i),
                        _ => self.bond_start = Some(i),
                    }
                }
            }
            Tool::Erase => {
                if let Some(i) = hit {
                    self.snapshot();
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
        self.selected = None;
        self.hover = None;
    }

    fn draw_graph(&self) {
        let z = self.zoom;
        for b in &self.bonds {
            let pa = self.to_screen(self.atoms[b.a].pos);
            let pb = self.to_screen(self.atoms[b.b].pos);
            let d = (pb - pa).normalize_or_zero();
            let perp = vec2(-d.y, d.x);
            let offsets: &[f32] = match b.order {
                BondOrder::Single => &[0.0],
                BondOrder::Double => &[-5.0, 5.0],
                BondOrder::Triple => &[-8.0, 0.0, 8.0],
            };
            for o in offsets {
                let s = perp * *o * z;
                draw_line(pa.x + s.x, pa.y + s.y, pb.x + s.x, pb.y + s.y, (3.0 * z).max(1.0), BLACK);
            }
        }
        for (i, a) in self.atoms.iter().enumerate() {
            let c = self.to_screen(a.pos);
            let sym = a.element.symbol();
            let style = style_of(sym);
            draw_circle(c.x, c.y, ATOM_R * z, style.color);
            if self.bond_start == Some(i) {
                draw_circle_lines(c.x, c.y, (ATOM_R + 4.0) * z, 3.0, BLUE);
            }
            if self.selected == Some(i) {
                draw_circle_lines(c.x, c.y, (ATOM_R + 4.0) * z, 3.0, ORANGE);
            }
            draw_text(&sym, c.x - 7.0 * z, c.y + 8.0 * z, (28.0 * z).max(12.0), BLACK);
            if self.auto_h {
                let h = self.implicit_h(i);
                if h > 0 {
                    let label = if h == 1 { "H".to_string() } else { format!("H{}", h) };
                    draw_text(&label, c.x - 8.0 * z, c.y + (ATOM_R + 16.0) * z, (20.0 * z).max(10.0), DARKGRAY);
                }
            }
        }
    }

    fn table_rect(&self) -> Rect {
        let h = ROWS.len() as f32 * CELL_H;
        Rect::new(0.0, screen_height() - BOTTOM - h, screen_width(), h)
    }

    fn table(&mut self, p: &Pointer) {
        if !self.table_open {
            return;
        }
        let r = self.table_rect();
        draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(235, 235, 235, 255));
        let cw = r.w / 18.0;
        for (row, line) in ROWS.iter().enumerate() {
            for (col, &sym) in line.iter().enumerate() {
                if sym.is_empty() {
                    continue;
                }
                let cell = Rect::new(
                    r.x + col as f32 * cw,
                    r.y + row as f32 * CELL_H,
                    cw,
                    CELL_H,
                );
                let style = style_of(sym);
                draw_rectangle(cell.x + 1.0, cell.y + 1.0, cell.w - 2.0, cell.h - 2.0, style.color);
                draw_text(sym, cell.x + 6.0, cell.y + CELL_H / 2.0 + 8.0, 24.0, BLACK);
                if p.pressed && cell.contains(p.pos) {
                    self.tool = Tool::Add(sym);
                    self.drag_sym = Some(sym);
                    self.bond_start = None;
                }
            }
        }
    }

    fn palette(&mut self, p: &Pointer) {
        let w = screen_width() / 9.0;
        let y = screen_height() - BOTTOM;
        let cell = |k: usize| Rect::new(k as f32 * w, y, w, BOTTOM);

        let quick: [(&str, Tool); 4] = [
            ("Move", Tool::Move),
            ("C", Tool::Add("C")),
            ("O", Tool::Add("O")),
            ("H", Tool::Add("H")),
        ];
        for (k, (label, t)) in quick.iter().enumerate() {
            if button(cell(k), label, self.tool == *t, p) {
                self.tool = *t;
                self.bond_start = None;
            }
        }

        
        let other = match self.tool {
            Tool::Add(s) if !["C", "O", "H"].contains(&s) => Some(s),
            _ => None,
        };
        if button(cell(4), other.unwrap_or("Elements"), other.is_some() || self.table_open, p) {
            self.table_open = !self.table_open;
        }

        if button(cell(5), "Bond", self.tool == Tool::Bond, p) {
            self.tool = Tool::Bond;
            self.bond_start = None;
        }
        if button(cell(6), "Erase", self.tool == Tool::Erase, p) {
            self.tool = Tool::Erase;
            self.bond_start = None;
        }
        if button(cell(7), "Clear", false, p) {
            self.atoms.clear();
            self.bonds.clear();
            self.bond_start = None;
            self.dragging = None;
            self.selected = None;
        }
        if button(cell(8), "Auto H", self.auto_h, p) {
            self.auto_h = !self.auto_h;
        }
    }

    /// Nakreslený graf -> Molecule + index kořene pro BFS.
    pub fn to_molecule(&self) -> Option<(Molecule, usize)> {
        if  self.atoms.is_empty() {
            return None;
        }
        let mut atoms: Vec<Atom> = self
            .atoms
            .iter()
            .map(|a| Atom { element: a.element.clone(), position: [0.0; 3] })
            .collect();
        let mut bonds: Vec<Bond> = self
            .bonds
            .iter()
            .map(|b| Bond { atoms: [b.a, b.b], bond_order: b.order})
            .collect();

        if self.auto_h {
            for i in 0..self.atoms.len() {
                for _ in 0..self.implicit_h(i) {
                    let h = atoms.len();
                    atoms.push(Atom { element: RsElement::H, position: [0.0; 3] });
                    bonds.push(Bond { atoms: [i, h], bond_order: BondOrder::Single });
                }
            }
        }
        let mut degree = vec![0usize; atoms.len()];
        for b in &bonds {
            degree[b.atoms[0]] += 1;
            degree[b.atoms[1]] += 1;
        }
        let root = (0..degree.len()).max_by_key(|&i| degree[i]).unwrap();

        Some((Molecule { atoms, bonds }, root)) 
    }

    fn bond_order_sum(&self, i: usize) -> u8 {
        self.bonds
            .iter()
            .filter(|b| b.a == i || b.b == i)
            .map(|b| match b.order {
                BondOrder::Single => 1,
                BondOrder::Double => 2,
                BondOrder::Triple => 3,
            })
            .sum()
    }

    fn implicit_h(&self, i: usize) -> u8 {
        let sym = self.atoms[i].element.symbol();
        if sym == "H" {
            return 0;
        }
        let Some(valence) = default_valence(&sym) else { return 0; };
        valence.saturating_sub(self.bond_order_sum(i))
    }

    fn draw_card(&self, i: usize) {
        let Some(a) = self.atoms.get(i) else { return };
        let sym = a.element.symbol();
        let style = style_of(&sym);

        let en = match a.element.pauling_electronegativity() {
            Some(v) => format!("{v:.2}"),
            None => "n/a".to_string(),
        };
        let (_, max_bonds) = a.element.number_of_bonds();

        let mut rows: Vec<(&str, String)> = vec![
            ("Atomic number", a.element.atomic_number().to_string()),
            ("Mass", format!("{:.3} u", a.element.standard_atomic_weight())),
            ("Electronegativity", en),
            ("Max. bonds", max_bonds.to_string()),
            ("Bond orders used", self.bond_order_sum(i).to_string()),
        ];
        if self.auto_h {
            rows.push(("Implicit H", self.implicit_h(i).to_string()));
        }

        let (w, h) = (270.0, 90.0 + rows.len() as f32 * 24.0);
        let x = screen_width() - w - 10.0;
        let y = TOP + 10.0;
        draw_rectangle(x, y, w, h, Color::from_rgba(250, 250, 250, 240));
        draw_rectangle_lines(x, y, w, h, 2.0, BLACK);

        draw_circle(x + 34.0, y + 38.0, 24.0, style.color);
        draw_text(&sym, x + 26.0, y + 46.0, 28.0, BLACK);
        draw_text(a.element.name(), x + 70.0, y + 46.0, 30.0, BLACK);

        for (k, (label, value)) in rows.iter().enumerate() {
            let ly = y + 86.0 + k as f32 * 24.0;
            draw_text(label, x + 14.0, ly, 22.0, DARKGRAY);
            draw_text(value, x + 190.0, ly, 22.0, BLACK);
        }
    }
}