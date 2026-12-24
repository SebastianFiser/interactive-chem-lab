use macroquad::prelude::*;
use std::cell::RefCell;
use std::net::UdpSocket;
use std::process::{Child, Command, Stdio};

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
    sample: Option<HandSample>,
    child: Option<Child>,
    filter_x: crate::filter::OneEuro,
    filter_y: crate::filter::OneEuro,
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
            sample: None,
            filter_x: crate::filter::OneEuro::new(1.0, 5.0),
            filter_y: crate::filter::OneEuro::new(1.0, 0.5),
            child: spawn_tracker()
        });
    });
}

fn spawn_tracker() -> Option<Child> {
    if std::env::var_os("CHEM_NO_TRACKER").is_some() {
        return None;
    }
    let dir = std::path::Path::new("hand");
    let script = dir.join("tracker.py");
    if !script.exists() {
        return None;
    }
    let venv_python = if cfg!(windows) {
        dir.join(".venv/Scripts/python.exe")
    } else {
        dir.join(".venv/bin/python")
    };
    let python = if venv_python.exists() {
        venv_python
    } else {
        std::path::PathBuf::from("python3")
    };
    match Command::new(python)
        .arg(&script)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(child) => Some(child),
        Err(e) => {
            eprintln!("hand: failed to spawn tracker.py: {}", e);
            None
        }
    }
}


pub fn update() {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(st) = guard.as_mut() else { return; };
        if let Some(child) = st.child.as_mut() {
            if let Ok(Some(status)) = child.try_wait() {
                eprintln!("hand: tracker.py exited with status {}", status);
                st.child = None;
            }
        }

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
                let x = st.filter_x.filter(v[1].parse::<f32>().unwrap_or(0.0));
                let y = st.filter_y.filter(v[2].parse::<f32>().unwrap_or(0.0));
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
            st.filter_x.reset();
            st.filter_y.reset();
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