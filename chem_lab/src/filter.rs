use std::f32::consts::PI;
use std::time::Instant;

pub struct OneEuro {
    min_cutoff: f32,
    beta: f32,
    last: Option<(f32, f32, Instant)>,
}

fn alpha(cutoff: f32, dt: f32) -> f32 {
    let tau = 1.0 / (2.0 * PI * cutoff);
    1.0 / (1.0 + tau / dt)
}

impl OneEuro {
    pub fn new(min_cutoff: f32, beta: f32) -> Self {
        Self { min_cutoff, beta, last: None }
    }

    pub fn filter(&mut self, x: f32) -> f32 {
        let now = Instant::now();
        let Some((prev_x, prev_dx, prev_t)) = self.last else {
            self.last = Some((x, 0.0, now));
            return x;
        };
        let dt = (now - prev_t).as_secs_f32().max(0.001);

        let raw_dx = (x - prev_x) / dt;
        let dx = prev_dx + alpha(1.0, dt) * (raw_dx - prev_dx);

        let cutoff = self.min_cutoff + self.beta * dx.abs();
        let out = prev_x + alpha(cutoff, dt) * (x - prev_x);

        self.last = Some((out, dx, now));
        out
    }

    pub fn reset(&mut self) {
        self.last = None;
    }
}