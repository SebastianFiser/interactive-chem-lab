use elements_rs::Element::Y;
use macroquad::prelude::*;
use crate::chemistry::molecule::MoleculeStats;

pub struct Pointer {
    pub pos: Vec2,
    pub pressed: bool,
    pub down: bool,
    pub released: bool,
}

pub fn pointer() -> Pointer {
    if let Some(h) =  crate::hand::sample() {
        return Pointer {
            pos: h.pos,
            pressed: h.pressed,
            down: h.down,
            released: h.released,
        };
    }
    if let Some(t) = touches().first() {
        return Pointer {
            pos: t.position,
            pressed: t.phase == TouchPhase::Started,
            down: t.phase == TouchPhase::Started || t.phase == TouchPhase::Moved,
            released: t.phase == TouchPhase::Ended,
        };
    }
    let (x, y) = mouse_position();
    Pointer {
        pos: vec2(x, y),
        pressed: is_mouse_button_pressed(MouseButton::Left),
        down: is_mouse_button_down(MouseButton::Left),
        released: is_mouse_button_released(MouseButton::Left),
    }
}

pub fn button(rect: Rect, label: &str, active: bool, p: &Pointer) -> bool {
    let bg = if active { DARKBLUE} else { GRAY };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, BLACK);
    let d = measure_text(label, None, 20, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - d.width) / 2.0,
        rect.y + (rect.h + d.height) / 2.0,
        20.0,
        WHITE
    );
    rect.contains(p.pos) && p.pressed
}

pub fn draw_molecule_card(stats: &MoleculeStats, x: f32, y: f32) {
    let (w, h) = (270.0, 130.0);
    draw_rectangle(x, y, w, h, Color::from_rgba(250, 250, 250, 240));
    draw_rectangle_lines(x, y, w, h, 2.0, BLACK);

    let formula = if stats.formula.is_empty() { "-" } else { stats.formula.as_str() };
    let mut size = 34u16;
    while size > 14 && measure_text(formula, None, size, 1.0).width > w - 28.0 {
        size -= 2;
    }
    draw_text(formula, x + 14.0, y + 40.0, size as f32, BLACK);

    let rows = [
        ("Molar mass", format!("{:.3} g/mol", stats.mass)),
        ("Atoms", stats.atoms.to_string()),
        ("Bonds", stats.bonds.to_string())
    ];
    for (k, (label, value)) in rows.iter().enumerate() {
        let ly = y + 70.0 + k as f32 * 24.0;
        draw_text(label, x + 14.0, ly, 22.0, DARKGRAY);
        draw_text(value, x + 140.0, ly, 22.0, BLACK);
    }
}