use apricot::input::Input;
use sdl2::{joystick::HatState, keyboard::Scancode};

pub const TRIM_KEY: Scancode = Scancode::Home;

/// What the pilot is commanding
pub struct Controls {
    // Flight controls
    pub pitch: f32,    // -1 to 1
    pub roll: f32,     // -1 to 1
    pub yaw: f32,      // -1 to 1
    pub throttle: f32, // 0 to 1

    /// Which way the trim is being run, -1 nose down to 1 nose up, 0 left alone
    pub trim_dir: f32,

    // Component controls
    pub brakes: f32,
    /// Flap switch this frame, +1 a notch down, -1 a notch up, 0 left alone
    pub flap_step: i32,

    // Internal target states for smoothing
    target_pitch: f32,
    target_roll: f32,
    target_yaw: f32,
    target_brakes: f32,
}

impl Controls {
    pub fn new() -> Self {
        Self {
            pitch: 0.0,
            roll: 0.0,
            yaw: 0.0,
            throttle: 0.0,

            trim_dir: 0.0,

            brakes: 0.0,
            flap_step: 0,

            target_pitch: 0.0,
            target_roll: 0.0,
            target_yaw: 0.0,
            target_brakes: 0.0,
        }
    }

    pub fn update_input(&mut self, input: &Input, dt: f32) {
        self.target_roll = 0.0;
        self.target_pitch = 0.0;
        self.target_yaw = 0.0;
        self.target_brakes = 0.0;
        self.flap_step = 0;

        if input.key_down(Scancode::LShift) {
            self.throttle += 0.01;
        }
        if input.key_down(Scancode::LCtrl) {
            self.throttle -= 0.01;
        }
        self.throttle = self.throttle.clamp(0.0, 1.0);

        // TODO: This is kinda a mess but I feel like this is the only way?
        if input.key_down(Scancode::W) {
            self.target_pitch -= 1.0;
        }
        if input.key_down(Scancode::S) {
            self.target_pitch += 1.0;
        }
        if input.key_down(Scancode::A) {
            self.target_yaw += 1.0;
        }
        if input.key_down(Scancode::D) {
            self.target_yaw -= 1.0;
        }
        if input.key_down(Scancode::Q) {
            self.target_roll -= 1.0;
        }
        if input.key_down(Scancode::E) {
            self.target_roll += 1.0;
        }
        if input.key_down(Scancode::B) {
            self.target_brakes = 1.0;
        }
        if input.key_pressed(Scancode::F) {
            self.flap_step += 1;
        }
        if input.key_pressed(Scancode::V) {
            self.flap_step -= 1;
        }

        self.trim_dir = if input.key_down(TRIM_KEY) {
            let hat_dir: f32 = match input.joystick().map_or(HatState::Centered, |js| js.hat(0)) {
                HatState::Up | HatState::LeftUp | HatState::RightUp => -1.0,
                HatState::Down | HatState::LeftDown | HatState::RightDown => 1.0,
                _ => 0.0,
            };
            // TODO: do the same for arrow keys
            hat_dir.clamp(-1.0, 1.0)
        } else {
            0.0
        };

        // Smooth the effects
        let smoothing = 5.0 * dt;
        self.pitch += (self.target_pitch - self.pitch) * smoothing.min(1.0);
        self.roll += (self.target_roll - self.roll) * smoothing.min(1.0);
        self.yaw += (self.target_yaw - self.yaw) * smoothing.min(1.0);

        self.brakes += (self.target_brakes - self.brakes) * smoothing.min(1.0);

        if let Some(js) = input.joystick() {
            let stick_roll = js.axis(0);
            let stick_pitch = js.axis(1);
            let stick_yaw = js.axis(2);

            const STICK_SMOOTHING: f32 = 0.06;
            let follow = 1.0 - (-dt / STICK_SMOOTHING).exp();
            self.pitch += (stick_response(stick_pitch) - self.pitch) * follow;
            self.roll += (stick_response(stick_roll) - self.roll) * follow;
            self.yaw += (-stick_response(stick_yaw) - self.yaw) * follow;

            self.throttle = (1.0 - js.axis(3)) * 0.5;
        }
    }
}

/// Stick travel around the centre that's ignored, to hide the stick's jitter
const STICK_DEADZONE: f32 = 0.02;
/// How much the stick's response bends towards the ends. 0 is straight
const STICK_CURVE: f32 = 0.15;

/// Stick position to control position, both -1 to 1
fn stick_response(x: f32) -> f32 {
    let past_deadzone = ((x.abs() - STICK_DEADZONE) / (1.0 - STICK_DEADZONE)).max(0.0);
    x.signum() * response_curve(past_deadzone, STICK_CURVE)
}

fn response_curve(x: f32, cubic: f32) -> f32 {
    let x3 = x * x * x;
    x * (1.0 - cubic) + x3 * cubic
}
