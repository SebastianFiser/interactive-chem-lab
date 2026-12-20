use macroquad::prelude::*;
use std::cell::RefCell;
use std::net::UdpSocket;

#[derive(Clone, Copy)]
pub struct HandSample {
    pub pos: Vec2,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
}

struct State {
    socket: UdpSocket,
    enabled: bool,
    present: bool,
    last_msg_time: f64,
    target: Vec2,
    pos: Vec2,
    pinch: bool,
    prev_down: bool,
    sample: Option<HandSample>
}

thread_local! {
    static STATE: RefCell<Option<State>> = RefCell::new(None);
}

pub fn init() {
    let socket = UdpSocket::bind("127.0.0.1:9000")
        .ok()
        .and_then(|s| s.set_nonblocking(true).ok().map(|_| s));
    if socket.is_none() {
        eprintln!("hand: faild to open UDP socket on port 9000");
    }
    STATE.with(|cell| {
        *cell.borrow_mut() = socket.map(|socket| State {
            socket,
            enabled: true,
            present: false,
            last_msg_time: 0.0,
            target: Vec2::ZERO,
            pos: Vec2::ZERO,
            pinch: false,
            prev_down: false,
            sample: None
        });
    });
}

pub fn update() {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(st) = guard.as_mut() else { return; };

        if is_key_pressed(KeyCode::H) {
            st.enabled = !st.enabled;
        }

        let mut buf = [0u8; 128];
        let mut latest: Option<String> = None;
        while let Ok(n) = st.socket.recv(&mut buf) {
            latest = Some(String::from_utf8_lossy(&buf[..n]).into_owned());
        }
        if let Some(msg) = latest {
            let v: Vec<&str> = msg.split_whitespace().collect();
            if v.len() == 4 {
                let present = v[0] == "1";
                let x = v[1].parse::<f32>().unwrap_or(0.0);
                let y = v[2].parse::<f32>().unwrap_or(0.0);
                st.pinch = v[3] == "1";
                if present {
                    st.target = vec2(x, y);
                    if !st.present {
                        st.pos = st.target;
                    }
                }
                st.present = present;
                st.last_msg_time = get_time();
            }
        }

        if get_time() - st.last_msg_time > 0.5 {
            st.present = false;
        }
        if !st.present {
            st.pinch = false;
        }

        st.pos += (st.target - st.pos) * 0.35;

        let nx = ((st.pos.x - 0.15) / 0.7).clamp(0.0, 1.0);
        let ny = ((st.pos.y - 0.15) / 0.7).clamp(0.0, 1.0);
        let pos = vec2(nx * screen_width(), ny * screen_height());

        let down = st.enabled && st.present && st.pinch;
        let pressed = down && !st.prev_down;
        let released = !down && st.prev_down;
        st.prev_down = down;

        st.sample = if st.enabled && (st.present || released) {
            Some(HandSample { pos, down, pressed, released })
        } else {
            None
        };
    });
}

pub fn sample() -> Option<HandSample> {
    STATE.with(|cell| cell.borrow().as_ref().and_then(|st| st.sample))
}

pub fn draw_cursor() {
    if let Some(s) = sample() {
        if s.down {
            draw_circle(s.pos.x, s.pos.y, 12.0, RED);
        } else {
            draw_circle_lines(s.pos.x, s.pos.y, 12.0, 3.0, RED);
        }
    }
}