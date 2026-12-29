use std::path::Path;

use macroquad::prelude::*;

use crate::chemistry::cube::CubeGrid;

pub struct SliceView {
    grid: CubeGrid,
    layer: usize,
    max: f32
}

impl SliceView {
    pub fn load(path: &Path) -> Result<Self, String> {
        let grid = CubeGrid::load(path)?;
        let max = grid.values.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
        if max == 0.0 {
            return Err("Soubor doesnt contain any viscosity".into());
        }
        let layer = grid.size[2] / 2;
        Ok(Self { grid, layer, max })
    }

    pub fn draw(&mut self) {
        let [nx, ny, nz] = self.grid.size;
        if is_key_pressed(KeyCode::Up) && self.layer + 1 < nz {
            self.layer += 1;
        }
        if is_key_pressed(KeyCode::Down) && self.layer > 0 {
            self.layer -= 1;
        }

        clear_background(BLACK);

        let cell = (screen_width() / nx as f32).min((screen_height() - 50.0) / ny as f32);
        let left = (screen_width() - cell * nx as f32) / 2.0;

        for x in 0..nx {
            for y in 0..ny {
                let value = self.grid.value(x, y, self.layer);
                let t = (value.abs() / self.max).sqrt();
                let color = if value >= 0.0 {
                    Color::new(t, t * t * 0.7, 0.0, 1.0)
                } else {
                    Color::new(0.0, t * t * 0.7, t, 1.0)
                };
                let px = left + x as f32 * cell;
                let py = 50.0 + (ny - 1 - y) as f32 * cell;
                draw_rectangle(px, py, cell + 0.5, cell + 0.5, color);
            }
        }
        let text = format!("Layer {}/{}", self.layer + 1, nz);
        draw_text(&text, 20.0, 32.0, 28.0, WHITE);
    }

    
}