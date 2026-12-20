use elements_rs::Element::Y;
use macroquad::prelude::*;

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