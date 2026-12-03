use core::f64;
use std::io::Write;
use std::time::Instant;
use std::collections::HashSet;
use std::ops::{AddAssign, MulAssign};
use glutin::event::{ElementState, VirtualKeyCode};
use thiserror::Error;

use crate::renderer::{Renderer, RendererInitError};
use crate::renderer::ShaderError;

struct Vec3([f64; 3]);

impl Vec3 {
    fn new() -> Self { Self([0.0, 0.0, 0.0]) }
    fn len(&self) -> f64 {
        f64::sqrt(self.0[0].powi(2) + self.0[1].powi(2) + self.0[2].powi(2))
    }
}

impl AddAssign<[f64; 3]> for Vec3 {
    fn add_assign(&mut self, rhs: [f64; 3]) {
        self.0[0] += rhs[0];
        self.0[1] += rhs[1];
        self.0[2] += rhs[2];
    }
}

impl AddAssign<&Vec3> for Vec3 {
    fn add_assign(&mut self, rhs: &Self) {
        *self += rhs.0;
    }
}

impl MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, rhs: f64) {
        self.0[0] *= rhs;
        self.0[1] *= rhs;
        self.0[2] *= rhs;
    }
}

#[derive(Debug, Error)]
pub enum GameError {
    #[error("{0}")]
    RendererInitError(#[from] RendererInitError),

    #[error("{0}")]
    ShaderError(#[from] ShaderError)
}

pub struct Game {
    pos: Vec3,
    theta: f64,
    phi: f64,
    cam_vec: Vec3,
    vel: Vec3,
    
    angle: f32,
    renderer: Renderer,

    last_time_measurement: Instant,
    last_fps_sec: i32,
    frames: i32,

    pressed_keys: HashSet<VirtualKeyCode>,
    screen_ratio: f64
}

impl Game {
    const ROTATION_QUANTUM: f64 = 0.001884954;
    const SPEED: f64 = 2.5;
    const CRIT_ANGLE_COS: f64 = 3.1241393610698;
    const CAM_VEC_LENGTH: f64 = 0.8390996311773;
    const PI: f64 = f64::consts::PI;
    
    pub fn new(width: f64, height: f64) -> Result<Self, GameError> {
        let renderer = Renderer::new(
            "res/shaders/segment.vert",
            "res/shaders/segment.geom",
            "res/shaders/segment.frag"
        )?;

        let theta = Self::PI;
        let phi = 0.0;

        let mut cam_vec = Vec3([f64::cos(theta), f64::sin(theta), f64::tan(phi)]);
        cam_vec *= Self::CAM_VEC_LENGTH / cam_vec.len();
        
        Ok(Self {
            pos: Vec3([10.0, 0.0, 0.0]),
            theta,
            phi,
            cam_vec,
            vel: Vec3::new(),

            angle: 0.0,
            renderer,

            last_time_measurement: Instant::now(),
            last_fps_sec: 0,
            frames: 0,

            pressed_keys: HashSet::new(),
            screen_ratio: height / width
        })
    }

    pub fn tick(&mut self) {
        let current_t = Instant::now();
        let delta = current_t - self.last_time_measurement;

        self.last_time_measurement = current_t;

        self.angle += delta.as_secs_f32();

        if self.angle as i32 > self.last_fps_sec {
            print!("\rFPS: {}", self.frames);
            std::io::stdout().flush().unwrap();
            self.frames = 0;
            self.last_fps_sec += 1;
        }

        self.pos += &self.vel;
    }

    pub fn draw(&mut self) -> Result<(), GameError> {
        self.renderer.set_f64_uniform("critAngleCos", Self::CRIT_ANGLE_COS)?;
        self.renderer.set_f64_uniform("screenRatio", self.screen_ratio)?;

        self.renderer.set_vec3_uniform("pos", self.pos.0)?;
        self.renderer.set_vec3_uniform("pos", self.cam_vec.0)?;

        self.renderer.draw()?;

        self.frames += 1;

        Ok(())
    }

    pub fn window_resize(&mut self, width: f64, height: f64) {
        self.screen_ratio = height / width;
    }

    fn update_vel_vec(&mut self) {
        self.vel = Vec3::new();
        if self.pressed_keys.contains(&VirtualKeyCode::W) {
            self.vel += [self.cam_vec.0[0], self.cam_vec.0[1], 0.0];
        }
        if self.pressed_keys.contains(&VirtualKeyCode::A) {
            self.vel += [-self.cam_vec.0[1], self.cam_vec.0[0], 0.0];
        }
        if self.pressed_keys.contains(&VirtualKeyCode::S) {
            self.vel += [-self.cam_vec.0[0], -self.cam_vec.0[1], 0.0];
        }
        if self.pressed_keys.contains(&VirtualKeyCode::D) {
            self.vel += [self.cam_vec.0[1], -self.cam_vec.0[0], 0.0];
        }
        if self.pressed_keys.contains(&VirtualKeyCode::Space) {
            self.vel.0[2] += 1.0;
        }
        if self.pressed_keys.contains(&VirtualKeyCode::W) {
            self.vel.0[2] -= 1.0;
        }

        self.vel *= Self::SPEED / self.vel.len();
    }

    fn key_pressed(&mut self, key: VirtualKeyCode) {
        self.pressed_keys.insert(key);
    }

    fn key_released(&mut self, key: VirtualKeyCode) {
        self.pressed_keys.remove(&key);
    }

    pub fn handle_key_event(&mut self, key: VirtualKeyCode, event_type: ElementState) {
        match event_type {
            ElementState::Pressed => self.key_pressed(key),
            ElementState::Released => self.key_released(key),
        }
        self.update_vel_vec();
    }

    pub fn handle_mouse_move(&mut self, (dx, dy): (f64, f64)) {
        self.theta += dx * Self::ROTATION_QUANTUM;
        let new_phi = self.phi + dy * Self::ROTATION_QUANTUM;
        if new_phi < Self::PI / 2.0 && new_phi > -Self::PI / 2.0 { self.phi = new_phi; }

        self.cam_vec = Vec3([f64::cos(self.theta), f64::sin(self.theta), f64::tan(self.phi)]);
        self.cam_vec *= Self::CAM_VEC_LENGTH / self.cam_vec.len();

        self.update_vel_vec();
    }
    
    // pub fn handle_mouse_input(&mut self, button: MouseButton, state: ElementState) {
    //     self.update_vel_vec();
    // }
}