use std::fs;
use std::path::PathBuf;

use macroquad::prelude::*;

use super::*;

const DIR: &str = "saves";

#[derive(Default)]
pub enum Dialog { 
    #[default]
    Closed,
    Save(String),
    Load(Vec<String>),
}

fn file_path(name: &str) -> PathBuf {
    PathBuf::from(DIR).join(format!("{name}.json"))
}

fn list_saves() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(DIR)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .filter_map(|p| p.file_stem()?.to_str().map(String::from))
        .collect();
    names.sort();
    names
}

impl Editor {
    pub fn dialog_open(&self) -> bool {
        !matches!(self.dialog, Dialog::Closed)
    }

    pub fn dialogs(&mut self) {
        let ctrl = is_key_down(KeyCode::LeftControl);

        match std::mem::take(&mut self.dialog) {
            Dialog::Closed => {
                if ctrl && is_key_pressed(KeyCode::S) {
                    while get_char_pressed().is_some() {}
                    self.dialog = Dialog::Save(String::new());
                } else if ctrl && is_key_pressed(KeyCode::O) {
                    self.dialog = Dialog::Load(list_saves());
                }
            }
            Dialog::Save(name) => self.save_dialog(name),
            Dialog::Load(names) => self.load_dialog(names),
        }
    }

    fn save_dialog(&mut self, mut name: String) {
        while let Some(c) = get_char_pressed() {
            let  allowed = c.is_alphanumeric() || " -_".contains(c);
            if allowed && name.chars().count() < 30 {
                name.push(c);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            name.pop();
        }

        let (x, y) = window(160.0);
        draw_text("Molecule name:", x + 20.0, y + 35.0, 26.0, WHITE);
        draw_text(&format!("{name}_"), x + 20.0, y + 80.0, 30.0, YELLOW);
        draw_text("Enter = save, Esc = cancel", x + 20.0, y + 130.0, 20.0, GRAY);

        if is_key_pressed(KeyCode::Escape) {
            return;
        }
        let trimmed = name.trim();
        if is_key_pressed(KeyCode::Enter) && !trimmed.is_empty() {
            let result = fs::create_dir_all(DIR)
                .map_err(Into::into)
                .and_then(|_| self.save(&file_path(trimmed)));
            match result {
                Ok(()) => return,
                Err(e) => eprintln!("Failed to save molecule: {}", e),
            }
        }
        self.dialog = Dialog::Save(name);
    }

    fn load_dialog(&mut self, names: Vec<String>) {
        let shown = names.len().min(10);
        let (x, y) = window(90.0 + shown.max(1) as f32 * 32.0);
        draw_text("Select molecule:", x + 20.0, y + 35.0, 26.0, WHITE);

        if names.is_empty() {
            draw_text("Nohing saved", x + 20.0, y + 75.0, 22.0, GRAY);
        }

        let mouse: Vec2 = mouse_position().into();
        for (i, name) in names.iter().take(shown).enumerate() {
            let row = Rect::new(x + 10.0, y + 50.0 + i as f32 * 32.0, 340.0, 30.0);
            let over = row.contains(mouse);
            if over {
                draw_rectangle(row.x, row.y, row.w, row.h, DARKGRAY);
            }
            draw_text(name, row.x + 10.0, row.y + 21.0, 24.0, WHITE);

            if over && is_mouse_button_pressed(MouseButton::Left) {
                if let Err(e) = self.load(&file_path(name)) {
                    eprintln!("Failed to load: {e}");
                }
                return;
            }
        }
        if !is_key_pressed(KeyCode::Escape) {
            self.dialog = Dialog::Load(names);
        }
    }
}

fn window(height: f32) -> (f32, f32) {
    let width = 360.0;
    let x = (screen_width() - width) / 2.0;
    let y = (screen_height() - height) / 2.0;
    draw_rectangle(x, y, width, height, Color::new(0.1, 0.1, 0.12, 0.97));
    draw_rectangle_lines(x, y, width, height, 2.0, LIGHTGRAY);
    (x, y)
}