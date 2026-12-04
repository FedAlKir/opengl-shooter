use image::ImageError;
use thiserror::Error;
use std::ptr;
use std::fs;
use std::io::Error;

use crate::renderer::shader::{Shader, ShaderError};
use crate::renderer::buffer::Buffer;
use crate::renderer::program::{ShaderProgram};
use crate::renderer::vertex_array::VertexArray;
use crate::set_attribute;

type Pos = [f32; 3];
type Color = [f32; 3];

#[repr(C)]
struct Vertex(Pos, Color);

const VERTICES: [Vertex; 8] = [
    Vertex([0.5, 0.5, 0.5], [1.0, 0.0, 0.0]),   //A
    Vertex([0.5, -0.5, 0.5], [1.0, 0.0, 0.0]),  //B
    Vertex([-0.5, -0.5, 0.5], [1.0, 0.0, 0.0]), //C
    Vertex([-0.5, 0.5, 0.5], [1.0, 0.0, 0.0]),  //D
    
    Vertex([0.5, 0.5, -0.5], [1.0, 0.0, 0.0]),  //A1
    Vertex([0.5, -0.5, -0.5], [1.0, 0.0, 0.0]), //B1
    Vertex([-0.5, -0.5, -0.5], [1.0, 0.0, 0.0]),//C1
    Vertex([-0.5, 0.5, -0.5], [1.0, 0.0, 0.0]), //D1
];

#[rustfmt::skip]
const INDICES: [i32; 24] = [
    0, 1, //AB
    1, 2, //BC
    2, 3, //CD
    3, 0, //DA

    0, 4, //AA1
    1, 5, //BB1
    2, 6, //CC1
    3, 7, //DD1

    4, 5, //A1B1
    5, 6, //B1C1
    6, 7, //C1D1
    7, 4  //D1A1
];

#[derive(Debug, Error)]
pub enum RendererInitError {
    #[error{"{0}"}]
    ShaderError(#[from] ShaderError),

    #[error{"{0}"}]
    ImageError(#[from] ImageError),

    #[error{"{0}"}]
    FileError(#[from] Error)
}

pub struct Renderer {
    program: ShaderProgram,
    _vertex_buffer: Buffer,
    _index_buffer: Buffer,
    vertex_array: VertexArray
}

impl Renderer {
    pub fn new(
        vertex_file: &str,
        geometry_file: &str,
        fragment_file: &str,
    ) -> Result<Self, RendererInitError> {
        let vertex_shader_source = fs::read_to_string(vertex_file)?;
        let geometry_shader_source = fs::read_to_string(geometry_file)?;
        let fragment_shader_source = fs::read_to_string(fragment_file)?;

        unsafe {            
            let vertex_shader = Shader::new(vertex_shader_source.as_str(), gl::VERTEX_SHADER)?;
            let geometry_shader = Shader::new(geometry_shader_source.as_str(), gl::GEOMETRY_SHADER)?;
            let fragment_shader = Shader::new(fragment_shader_source.as_str(), gl::FRAGMENT_SHADER)?;
            let program = ShaderProgram::new(
                &[
                    vertex_shader,
                    geometry_shader,
                    fragment_shader
                ]
            )?;

            let vertex_array = VertexArray::new();
            vertex_array.bind();

            let vertex_buffer = Buffer::new(gl::ARRAY_BUFFER);
            vertex_buffer.set_data(&VERTICES, gl::STATIC_DRAW);

            let index_buffer = Buffer::new(gl::ELEMENT_ARRAY_BUFFER);
            index_buffer.set_data(&INDICES, gl::STATIC_DRAW);

            let pos_attrib = program.get_attrib_location("position")?;
            set_attribute!(vertex_array, pos_attrib, Vertex::0);
            
            let color_attrib = program.get_attrib_location("color")?;
            set_attribute!(vertex_array, color_attrib, Vertex::1);

            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::Enable(gl::BLEND);

            Ok(Self {
                program,
                _vertex_buffer: vertex_buffer,
                _index_buffer: index_buffer,
                vertex_array,
            })
        }
    }

    pub fn set_f32_uniform(&self, name: &str, value: f32) -> Result<(), ShaderError> {
        unsafe {
            self.program.set_f32_uniform(name, value)?;
        }
        Ok(())
    }

    pub fn set_vec3_uniform(&self, name: &str, value: [f32; 3]) -> Result<(), ShaderError> {
        unsafe {
            self.program.set_vec3_uniform(name, value)?;
        }
        Ok(())
    }

    pub fn draw(&self) -> Result<(), ShaderError> {
        unsafe {
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            self.program.apply();
            self.vertex_array.bind();
            gl::DrawElements(
                gl::LINES,
                INDICES.len() as i32,
                gl::UNSIGNED_INT,
                ptr::null()
            );
        }
        Ok(())
    }
}