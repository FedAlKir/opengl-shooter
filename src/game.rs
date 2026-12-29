use core::f64;
use std::time::Instant;
use std::collections::HashSet;
use std::ops::{AddAssign, DivAssign, MulAssign};
use std::io::{self, Write};
use glutin::event::{ElementState, MouseButton, VirtualKeyCode};
use thiserror::Error;

use crate::renderer::{Renderer, RendererInitError};
use crate::renderer::ShaderError;

use crate::object_manager::{ObjectManager, ObjectLoadError};

struct Vec3([f64; 3]);

impl Vec3 {
    fn new() -> Self { Self([0.0, 0.0, 0.0]) }
    fn len(&self) -> f64 {
        f64::sqrt(self.0[0].powi(2) + self.0[1].powi(2) + self.0[2].powi(2))
    }
    fn to_f32(&self) -> [f32; 3] {
        [self.0[0] as f32, self.0[1] as f32, self.0[2] as f32]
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

impl DivAssign<f64> for Vec3 {
    fn div_assign(&mut self, rhs: f64) {
        *self *= 1.0 / rhs;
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
    ShaderError(#[from] ShaderError),

    #[error{"{0}"}]
    ObjectParserError(#[from] ObjectLoadError)
}

pub struct Game {
    pos: Vec3,
    theta: f64,
    phi: f64,
    cam_vec: Vec3,
    vel: Vec3,

    use_textured: bool,
    
    renderer: Renderer,
    _object_manager: ObjectManager,

    last_time_measurement: Instant,
    last_fps_print: Instant,
    frames: i32,

    pressed_keys: HashSet<VirtualKeyCode>,
    screen_ratio: f64
}

impl Game {
    const ROTATION_QUANTUM: f64 = 0.001884954;
    //const SPEED: f64 = 500.0;
    const SPEED: f64 = 2.5;
    const CRIT_ANGLE_COS: f64 = 0.0174524064372; //cos(89 deg)
    const CAM_VEC_LENGTH: f64 = 0.3639702342662;
    const PI: f64 = f64::consts::PI;
    
    pub fn new(width: f64, height: f64) -> Result<Self, GameError> {
        let mut object_manager = ObjectManager::new();
        //object_manager.load_obj("cube", "res/models/cube/cube.obj")?;
        object_manager.load_obj("rock", "res/models/rock/rock.obj")?;
        object_manager.load_obj("de_dust2", "res/models/de_dust2/de_dust2.obj")?;

        let loading_model = "rock";
        //let loading_model = "de_dust2";

        let edges_indices = object_manager.edges(&vec![loading_model]);
        let (triangles_indices, draw_batches) = object_manager.draw_batches_with_triangles(&vec![loading_model]);

        let renderer = Renderer::new(
            "res/shaders/colored_obj.vert",
            "res/shaders/colored_obj.frag",
            
            "res/shaders/textured_obj.vert",
            "res/shaders/textured_obj.frag",
            
            &object_manager.get_obj(loading_model).unwrap().vertices,

            &edges_indices,
            &triangles_indices,

            draw_batches

        )?;

        let theta = Self::PI;
        let phi = 0.0;

        let mut cam_vec = Vec3([
            f64::cos(theta),
            f64::sin(theta),
            f64::tan(phi)
        ]);
        cam_vec *= Self::CAM_VEC_LENGTH / cam_vec.len();
        
        Ok(Self {
            pos: Vec3([5.0, 0.0, 0.0]),
            theta,
            phi,
            cam_vec,
            vel: Vec3::new(),

            use_textured: false,

            renderer,
            _object_manager: object_manager,

            last_time_measurement: Instant::now(),
            last_fps_print: Instant::now(),
            frames: 0,

            pressed_keys: HashSet::new(),
            screen_ratio: width / height
        })
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        let delta = (now - self.last_time_measurement).as_secs_f64();

        if (now - self.last_fps_print).as_secs_f64() >= 1.0 {
            print!("\rFPS: {}     \r", self.frames);
            io::stdout().flush().unwrap();
            self.frames = 0;
            self.last_fps_print = now;
        }

        self.last_time_measurement = now;
        self.frames += 1;

        self.vel *= delta;
        self.pos += &self.vel;
        self.vel /= delta;
    }

    pub fn draw(&mut self) -> Result<(), GameError> {
        self.renderer.set_f32_uniform("camVecLength", Self::CAM_VEC_LENGTH as f32)?;
        self.renderer.set_f32_uniform("critAngleCos", Self::CRIT_ANGLE_COS as f32)?;
        self.renderer.set_f32_uniform("screenRatio", self.screen_ratio as f32)?;

        self.renderer.set_vec3_uniform("pos", self.pos.to_f32())?;
        self.renderer.set_vec3_uniform("camVec", self.cam_vec.to_f32())?;

        if self.use_textured { self.renderer.draw_textured(); }
        else { self.renderer.draw_colored(); }

        self.frames += 1;

        Ok(())
    }

    pub fn window_resize(&mut self, width: f64, height: f64) {
        self.screen_ratio = width / height;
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
        if self.pressed_keys.contains(&VirtualKeyCode::LShift) {
            self.vel.0[2] -= 1.0;
        }

        if self.vel.len() != 0.0 {
            self.vel *= Self::SPEED / self.vel.len();
        }
    }

    fn key_pressed(&mut self, key: VirtualKeyCode) {
        self.pressed_keys.insert(key);
    }

    fn key_released(&mut self, key: VirtualKeyCode) {
        self.pressed_keys.remove(&key);
        match key {
            VirtualKeyCode::T => { self.use_textured = !self.use_textured; },
            _ => {}
        }
    }

    pub fn handle_key_event(&mut self, key: VirtualKeyCode, event_type: ElementState) {
        match event_type {
            ElementState::Pressed => self.key_pressed(key),
            ElementState::Released => self.key_released(key),
        }
        self.update_vel_vec();
    }

    pub fn handle_mouse_move(&mut self, (dx, dy): (f64, f64)) {
        self.theta -= dx * Self::ROTATION_QUANTUM;
        let new_phi = self.phi - dy * Self::ROTATION_QUANTUM;
        if new_phi < Self::PI / 2.0 && new_phi > -Self::PI / 2.0 { self.phi = new_phi; }

        self.cam_vec = Vec3([f64::cos(self.theta), f64::sin(self.theta), f64::tan(self.phi)]);
        self.cam_vec *= Self::CAM_VEC_LENGTH / self.cam_vec.len();

        self.update_vel_vec();
    }
    
    pub fn handle_mouse_input(&mut self, _: MouseButton, _: ElementState) {
        self.update_vel_vec();
    }
}