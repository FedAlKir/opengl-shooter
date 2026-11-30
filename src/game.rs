use std::time::Instant;
use thiserror::Error;

use crate::renderer::{Renderer, RendererInitError};
use crate::renderer::ShaderError;

#[derive(Debug, Error)]
pub enum GameError {
    #[error("{0}")]
    RendererInitError(RendererInitError),

    #[error("{0}")]
    ShaderError(ShaderError)
}

pub struct Game {
    angle: f32,
    renderer: Renderer,
    last_time_measurement: Instant
}

impl Game {
    pub fn new() -> Result<Self, GameError> {
        let renderer = match Renderer::new(
            "res/shaders/texture.vert",
            "res/shaders/texture.frag",
            "res/shaders/line.vert",
            "res/shaders/line.frag"
        ) {
            Ok(value) => value,
            Err(e) => return Err(GameError::RendererInitError(e))
        };
        
        Ok(Self {
            angle: 0.0,
            renderer,
            last_time_measurement: Instant::now()
        })
    }

    pub fn tick(&mut self) {
        let current_t = Instant::now();
        let delta = current_t - self.last_time_measurement;

        self.last_time_measurement = current_t;

        self.angle += delta.as_millis() as f32 / 1000.0;

        println!("Tick");
    }

    pub fn draw(&self) -> Result<(), GameError> {
        println!("Render");
        self.renderer.set_f32_uniform("angleSin", f32::sin(self.angle)).expect("Shader error");
        self.renderer.set_f32_uniform("angleCos", f32::cos(self.angle)).expect("Shader error");

        match self.renderer.draw() {
            Ok(()) => (),
            Err(e) => return Err(GameError::ShaderError(e))
        }

        Ok(())
    }
}