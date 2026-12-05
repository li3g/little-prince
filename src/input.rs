//! The Gizlet buttons from `gizlet-device-input`, menu auto-repeat and script
//! replay, merged into one control state each frame.
//!
//! Keys, controllers and, on Gizlet OS (`gizlet-os` feature), the handheld's
//! own evdev devices follow the player's mapping in `GIZLET_INPUT_CONFIG`, or
//! the defaults with `GIZLET_SWAP_AB`. Default keys: arrows or WASD move;
//! Space, Enter or K is A; Backspace or J is B; I is X; U is Y; O is Select;
//! P is Start. L1 and R1 (Q and E) turn the camera left and right, and R and F
//! push the right stick up and down. Escape, Tab, F1–F12 and modifiers are
//! reserved and never bound.

pub use gizlet_device_input::Button;
use gizlet_device_input::{self as device, Frame, Input, InputConfig, BUTTONS};

const DIRS: [Button; 4] = [Button::Up, Button::Down, Button::Left, Button::Right];
/// The left stick also steers menus past this far, and never inside its dead zone.
const STEER: f32 = 0.6;

/// Menu auto-repeat for one direction: how long it has now been held, and
/// whether it repeats this frame. It repeats only while still held, first
/// after 0.38 s and then every 0.11 s.
fn repeat(held: f32, down: bool, dt: f32) -> (f32, bool) {
    const FIRST: f32 = 0.38;
    const EVERY: f32 = 0.11;
    if !down {
        return (0.0, false);
    }
    let now = held + dt;
    let fires = held >= FIRST && ((held - FIRST) / EVERY).floor() != ((now - FIRST) / EVERY).floor();
    (now, fires)
}

/// Caps a resolved walking stick at unit speed (for diagonal keyboard stick bindings).
fn walking_stick((x, y): (f32, f32)) -> (f32, f32) {
    let magnitude = x.hypot(y);
    if magnitude > 1.0 {
        (x / magnitude, y / magnitude)
    } else {
        (x, y)
    }
}

/// Ramps a dead-zoned camera stick quadratically from zero so small pushes
/// give fine control, keeping full deflection at magnitude 1.
fn camera_stick((x, y): (f32, f32)) -> (f32, f32) {
    let m = x.hypot(y);
    if m > 1.0 {
        (x / m, y / m)
    } else {
        (x * m, y * m)
    }
}

/// Presses the D-pad direction the left stick is pushed past 0.6, or
/// past its dead zone when that is larger, so menus move with the stick.
fn stick_directions(buttons: &mut [bool; BUTTONS], (x, y): (f32, f32), dead: f32) {
    let edge = dead.max(STEER);
    if y < -edge {
        buttons[Button::Up as usize] = true;
    }
    if y > edge {
        buttons[Button::Down as usize] = true;
    }
    if x < -edge {
        buttons[Button::Left as usize] = true;
    }
    if x > edge {
        buttons[Button::Right as usize] = true;
    }
}

/// Whether the resolved gamepad mapping trades A (`east`) and B (`south`).
#[allow(dead_code)]
fn is_ab_swapped(config: &InputConfig) -> bool {
    let (Some(south), Some(east)) = (device::position_index("south"), device::position_index("east")) else {
        return false;
    };
    let a = &config.gamepad[Button::A as usize];
    let b = &config.gamepad[Button::B as usize];
    a.contains(&south) && !a.contains(&east) && b.contains(&east) && !b.contains(&south)
}

pub struct Controls {
    input: Input,
    cur: [bool; BUTTONS],
    prev: [bool; BUTTONS],
    /// Buttons tapped and possibly released between the previous and current poll.
    tapped: [bool; BUTTONS],
    /// Seconds each direction has been held, for menu auto-repeat.
    held: [f32; 4],
    repeat: [bool; 4],
    stick: (f32, f32),
    look: (f32, f32),
    /// Buttons a `LITTLEPRINCE_SCRIPT` replay holds down.
    pub scripted: Vec<Button>,
    /// During a replay only its buttons count: a key or gamepad touched
    /// meanwhile would take over autoplay and change what is checked.
    pub replay: bool,
}

impl Controls {
    pub fn new() -> Controls {
        Controls::with_config(InputConfig::load())
    }

    fn with_config(config: InputConfig) -> Controls {
        Controls {
            input: Input::new(config),
            cur: [false; BUTTONS],
            prev: [false; BUTTONS],
            tapped: [false; BUTTONS],
            held: [0.0; 4],
            repeat: [false; 4],
            stick: (0.0, 0.0),
            look: (0.0, 0.0),
            scripted: Vec::new(),
            replay: false,
        }
    }

    pub fn poll(&mut self, dt: f32, time: f64) {
        let frame = if self.replay { Frame::default() } else { self.input.read(time, false) };
        self.update(&frame, dt);
    }

    fn update(&mut self, frame: &Frame, dt: f32) {
        let mut buttons = frame.mapped.buttons;
        for &b in &self.scripted {
            buttons[b as usize] = true;
        }
        self.stick = walking_stick(frame.mapped.sticks[0]);
        // The right stick turns the camera, and L1 and R1 turn it left and right.
        self.look = camera_stick(frame.mapped.sticks[1]);
        let turn = buttons[Button::R1 as usize] as i32 as f32 - buttons[Button::L1 as usize] as i32 as f32;
        if turn != 0.0 {
            self.look.0 = turn;
        }
        stick_directions(&mut buttons, frame.mapped.raw[0], self.input.config.deadzone[0]);
        self.prev = self.cur;
        self.cur = buttons;
        self.tapped = frame.presses;
        for (i, d) in DIRS.iter().enumerate() {
            (self.held[i], self.repeat[i]) = repeat(self.held[i], self.cur[*d as usize], dt);
        }
    }

    pub fn down(&self, b: Button) -> bool {
        self.cur[b as usize]
    }

    pub fn pressed(&self, b: Button) -> bool {
        let i = b as usize;
        (self.cur[i] && !self.prev[i]) || self.tapped[i]
    }

    /// Pressed, or repeating while held: for menu directions.
    #[allow(dead_code)]
    pub fn nav(&self, b: Button) -> bool {
        self.pressed(b) || DIRS.iter().position(|d| *d == b).is_some_and(|i| self.repeat[i])
    }

    /// The camera stick: right (+x) and down (+y), each -1..1.
    pub fn look(&self) -> (f32, f32) {
        self.look
    }

    /// The walking direction: the stick when it is pushed, else the D-pad.
    pub fn movement(&self) -> (f32, f32) {
        if self.stick != (0.0, 0.0) {
            return self.stick;
        }
        let mut x = 0.0;
        let mut y = 0.0;
        if self.down(Button::Left) {
            x -= 1.0;
        }
        if self.down(Button::Right) {
            x += 1.0;
        }
        if self.down(Button::Up) {
            y -= 1.0;
        }
        if self.down(Button::Down) {
            y += 1.0;
        }
        let l: f32 = f32::hypot(x, y);
        if l > 0.0 {
            (x / l, y / l)
        } else {
            (0.0, 0.0)
        }
    }

    /// The button label to show for an action, after the A/B swap.
    #[allow(dead_code)]
    pub fn label(&self, b: Button) -> &'static str {
        match (b, is_ab_swapped(&self.input.config)) {
            (Button::A, false) | (Button::B, true) => "A",
            (Button::A, true) | (Button::B, false) => "B",
            (Button::X, _) => "X",
            (Button::Y, _) => "Y",
            (Button::Start, _) => "Start",
            (Button::Select, _) => "Select",
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{camera_stick, repeat, stick_directions, walking_stick, Button, Controls};
    use gizlet_device_input::{self as device, deadzone, Frame, Input, InputConfig, Pad, Raw, BUTTONS};

    fn frame(config: &InputConfig, keys: &[&str], pad: Option<Pad>) -> Frame {
        let mut raw = Raw::default();
        for key in keys {
            raw.set_key(key);
        }
        if let Some(pad) = pad {
            raw.pads.push(pad);
        }
        Input::new(config.clone()).resolve(&raw, &Pad::default())
    }

    #[test]
    fn walking_stick_caps_diagonal_speed() {
        let (x, y) = walking_stick((1.0, -1.0));
        assert!((x.hypot(y) - 1.0).abs() < 1e-6);
        assert_eq!(x, -y);
        assert!(x > 0.0);
        assert_eq!(walking_stick(deadzone((1.0, 0.0), 0.2)), (1.0, 0.0));
        assert_eq!(walking_stick(deadzone((0.1, 0.1), 0.2)), (0.0, 0.0));
        assert_eq!(walking_stick(deadzone((0.3, -0.4), 0.5)), (0.0, 0.0));
        let (x, y) = walking_stick(deadzone((0.6, 0.0), 0.2));
        assert!((x - 0.5).abs() < 1e-6 && y == 0.0);
    }

    #[test]
    fn camera_stick_ramps_up_from_its_dead_zone() {
        assert_eq!(camera_stick(deadzone((0.1, 0.1), 0.18)), (0.0, 0.0));
        let (x, y) = camera_stick(deadzone((1.0, 0.0), 0.18));
        assert!((x - 1.0).abs() < 1e-6 && y == 0.0);
        let (x, _) = camera_stick(deadzone((0.5, 0.0), 0.18));
        assert!(x > 0.0 && x < 0.5);

        // Right-stick keys R / F work directly without a dead zone, and L1/R1 turn left/right.
        let config = InputConfig::default();
        let mut controls = Controls::with_config(config.clone());
        controls.update(&frame(&config, &["KeyR"], None), 1.0 / 60.0);
        assert_eq!(controls.look(), (0.0, -1.0));
        controls.update(&frame(&config, &["KeyE"], None), 1.0 / 60.0);
        assert_eq!(controls.look(), (1.0, 0.0));
        controls.update(&frame(&config, &["KeyQ"], None), 1.0 / 60.0);
        assert_eq!(controls.look(), (-1.0, 0.0));
    }

    #[test]
    fn default_start_and_select_avoid_reserved_keys() {
        let config = InputConfig::default();
        let mut controls = Controls::with_config(config.clone());
        controls.update(&frame(&config, &["KeyP", "KeyO"], None), 1.0 / 60.0);
        assert!(controls.pressed(Button::Start) && controls.pressed(Button::Select));

        let mut controls = Controls::with_config(config.clone());
        controls.update(&frame(&config, &["Escape", "Tab", "F1", "ShiftLeft"], None), 1.0 / 60.0);
        assert!(!controls.down(Button::Start) && !controls.down(Button::Select));

        // Even a config file cannot bind reserved keys; all-reserved keeps defaults.
        let parsed =
            InputConfig::parse(r#"{"version":1,"keyboard":{"start":["Escape"],"select":["Tab","AltLeft"]}}"#).unwrap();
        assert_eq!(parsed.keys_for(Button::Start as usize), ["KeyP"]);
        assert_eq!(parsed.keys_for(Button::Select as usize), ["KeyO"]);
    }

    #[test]
    fn swapping_a_and_b_swaps_controller_only_and_ignores_file_config() {
        let mut config = InputConfig::default();
        config.swap_ab(true);
        let mut controls = Controls::with_config(config.clone());
        let mut east = Pad::default();
        east.buttons[device::position_index("east").unwrap()] = true;
        controls.update(&frame(&config, &[], Some(east)), 1.0 / 60.0);
        assert!(controls.pressed(Button::B) && !controls.down(Button::A));
        assert_eq!(controls.label(Button::A), "B");
        assert_eq!(controls.label(Button::B), "A");

        // Keyboard keeps its default keys when GIZLET_SWAP_AB is active.
        controls.update(&frame(&config, &["KeyK"], None), 1.0 / 60.0);
        assert!(controls.pressed(Button::A) && !controls.down(Button::B));

        // A config from GIZLET_INPUT_CONFIG is left alone by swap_ab.
        let mut from_file = InputConfig::parse(r#"{"version":1}"#).unwrap();
        from_file.swap_ab(true);
        let mut controls = Controls::with_config(from_file.clone());
        controls.update(&frame(&from_file, &[], Some(east)), 1.0 / 60.0);
        assert!(controls.pressed(Button::A) && !controls.down(Button::B));
        assert_eq!(controls.label(Button::A), "A");
        assert_eq!(controls.label(Button::B), "B");
    }

    #[test]
    fn a_tap_between_polls_counts_as_pressed() {
        let mut controls = Controls::with_config(InputConfig::default());
        let mut f = Frame::default();
        f.presses[Button::A as usize] = true;
        controls.update(&f, 1.0 / 60.0);
        assert!(controls.pressed(Button::A) && !controls.down(Button::A));

        controls.update(&Frame::default(), 1.0 / 60.0);
        assert!(!controls.pressed(Button::A) && !controls.down(Button::A));
    }

    fn directions(x: f32, y: f32, dead: f32) -> [bool; 4] {
        let mut buttons = [false; BUTTONS];
        stick_directions(&mut buttons, (x, y), dead);
        [Button::Up, Button::Down, Button::Left, Button::Right].map(|b| buttons[b as usize])
    }

    #[test]
    fn menu_directions_respect_the_stick_dead_zone() {
        assert_eq!(directions(0.7, 0.0, 0.2), [false, false, false, true]);
        assert_eq!(directions(-0.5, -0.65, 0.2), [true, false, false, false]);
        assert_eq!(directions(0.7, 0.0, 0.8), [false; 4]);
        assert_eq!(directions(0.0, 0.85, 0.8), [false, true, false, false]);
    }

    /// Counts repeats over `frames` held frames, then one released frame.
    fn run(frames: usize) -> (usize, bool) {
        let (mut held, mut n) = (0.0, 0);
        for _ in 0..frames {
            let (h, fires) = repeat(held, true, 1.0 / 60.0);
            held = h;
            n += fires as usize;
        }
        (n, repeat(held, false, 1.0 / 60.0).1)
    }

    #[test]
    fn repeats_while_held_only() {
        assert_eq!(run(20).0, 0, "no repeat before 0.38 s");
        let (n, on_release) = run(60);
        assert!((5..=6).contains(&n), "about one repeat per 0.11 s after 0.38 s, got {n}");
        assert!(!on_release, "releasing a held direction must not step the menu");
    }
}
