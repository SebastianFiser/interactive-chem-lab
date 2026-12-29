use macroquad::prelude::*;

use super::*;

const LIMIT: usize = 100;

impl Editor {
    pub fn snapshot(&mut self) {
        if self.history.len() == LIMIT {
            self.history.remove(0);
        }
        self.history.push((self.atoms.clone(), self.bonds.clone()));
    }

    pub fn undo(&mut self) {
        if let Some((atoms, bonds)) = self.history.pop() {
            self.atoms = atoms;
            self.bonds = bonds;

            self.dragging = None;
            self.bond_start = None;
            self.selected = None;
            self.hover = None;
        }
    }

    pub fn handle_undo(&mut self) {
        if !self.dialog_open()
            && is_key_down(KeyCode::LeftControl)
            && is_key_pressed(KeyCode::Z)
        {
            self.undo();
        }
    }
}