use image::ImageError;
use thiserror::Error;
use std::ptr;
use std::path::Path;
use std::fs;
use std::io::Error;

use crate::renderer::shader::{Shader, ShaderError};
use crate::renderer::buffer::Buffer;
use crate::renderer::program::{ShaderProgram};
use crate::renderer::vertex_array::VertexArray;
use crate::renderer::texture::Texture;
use crate::set_attribute;

type Pos = [f32; 2];
type Color = [f32; 3];
type TextureCoords = [f32; 2];

#[repr(C)]
struct Vertex(Pos, TextureCoords);
struct SVertex(Pos, Color);

const VERTICES: [Vertex; 4] = [
    Vertex([-0.5, -0.5], [0.0, 1.0]),
    Vertex([0.5, -0.5], [1.0, 1.0]),
    Vertex([0.5, 0.5], [1.0, 0.0]),
    Vertex([-0.5, 0.5], [0.0, 0.0]),
];

#[rustfmt::skip]
const INDICES: [i32; 6] = [
    0, 1, 2,
    0, 3, 2
];

const SQUARE_VERTICES: [SVertex; 4] = [
    SVertex([-0.75, -0.75], [1.0, 0.0, 0.0]),
    SVertex([0.75, -0.75], [1.0, 0.0, 0.0]),
    SVertex([0.75, 0.75], [1.0, 0.0, 0.0]),
    SVertex([-0.75, 0.75], [1.0, 0.0, 0.0]),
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
    square_program: ShaderProgram,
    _vertex_buffer: Buffer,
    _index_buffer: Buffer,
    _square_vertex_buffer: Buffer,
    vertex_array: VertexArray,
    square_vertex_array: VertexArray,
    texture0: Texture,
    texture1: Texture
}

impl Renderer {
    pub fn new(
        vertex_file1: &str,
        fragment_file1: &str,
        vertex_file2: &str,
        fragment_file2: &str
    ) -> Result<Self, RendererInitError> {
        let vertex_shader_source1 = match fs::read_to_string(vertex_file1) {
            Ok(value) => value,
            Err(e) => return Err(RendererInitError::FileError(e))
        };
        let fragment_shader_source1 = match fs::read_to_string(fragment_file1) {
            Ok(value) => value,
            Err(e) => return Err(RendererInitError::FileError(e))
        };

        
        let vertex_shader_source2 = match fs::read_to_string(vertex_file2) {
            Ok(value) => value,
            Err(e) => return Err(RendererInitError::FileError(e))
        };
        let fragment_shader_source2 = match fs::read_to_string(fragment_file2) {
            Ok(value) => value,
            Err(e) => return Err(RendererInitError::FileError(e))
        };

        unsafe {            
            let vertex_shader = Shader::new(vertex_shader_source1.as_str(), gl::VERTEX_SHADER)?;
            let fragment_shader = Shader::new(fragment_shader_source1.as_str(), gl::FRAGMENT_SHADER)?;
            let program = ShaderProgram::new(&[vertex_shader, fragment_shader])?;

            let vertex_array = VertexArray::new();
            vertex_array.bind();

            let vertex_buffer = Buffer::new(gl::ARRAY_BUFFER);
            vertex_buffer.set_data(&VERTICES, gl::STATIC_DRAW);

            let index_buffer = Buffer::new(gl::ELEMENT_ARRAY_BUFFER);
            index_buffer.set_data(&INDICES, gl::STATIC_DRAW);

            let pos_attrib = program.get_attrib_location("position")?;
            set_attribute!(vertex_array, pos_attrib, Vertex::0);
            
            let tex_attrib = program.get_attrib_location("vertexTexCoords")?;
            set_attribute!(vertex_array, tex_attrib, Vertex::1);

            //

            let vertex_shader= Shader::new(&vertex_shader_source2, gl::VERTEX_SHADER)?;
            let fragment_shader= Shader::new(&fragment_shader_source2, gl::FRAGMENT_SHADER)?;
            let square_program = ShaderProgram::new(&[vertex_shader, fragment_shader])?;

            let square_vertex_array = VertexArray::new();
            square_vertex_array.bind();

            let square_vertex_buffer = Buffer::new(gl::ARRAY_BUFFER);
            square_vertex_buffer.set_data(&SQUARE_VERTICES, gl::STATIC_DRAW);

            let square_pos_attrib = square_program.get_attrib_location("position")?;
            set_attribute!(square_vertex_array, square_pos_attrib, SVertex::0);

            let square_tex_attrib = square_program.get_attrib_location("color")?;
            set_attribute!(square_vertex_array, square_tex_attrib, SVertex::1);

            //

            let rust_logo_texture = Texture::new();
            rust_logo_texture.load(&Path::new("res/textures/logo.png"))?;
            program.set_i32_uniform("logoTexture", 0)?;
            
            let texture = Texture::new();
            texture.load(&Path::new("res/textures/rust.jpg"))?;
            program.set_i32_uniform("texture", 1)?;

            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::Enable(gl::BLEND);

            Ok(Self {
                program,
                square_program,
                _vertex_buffer: vertex_buffer,
                _index_buffer: index_buffer,
                _square_vertex_buffer: square_vertex_buffer,
                vertex_array,
                square_vertex_array: square_vertex_array,
                texture0: rust_logo_texture,
                texture1: texture
            })
        }
    }

    pub fn set_f32_uniform(&self, name: &str, value: f32) -> Result<(), ShaderError> {
        unsafe {
            self.square_program.set_f32_uniform(name, value)?;
        }
        Ok(())
    }

    pub fn draw(&self) -> Result<(), ShaderError> {
        unsafe {
            self.program.set_i32_uniform("useTexture", 1)?;
            gl::ClearColor(0.5, 0.5, 0.5, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            self.texture0.activate(gl::TEXTURE0);
            self.texture1.activate(gl::TEXTURE1);
            self.program.apply();
            self.vertex_array.bind();
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());

            self.square_program.apply();
            self.square_vertex_array.bind();
            self.program.set_i32_uniform("useTexture", 0)?;
            self.program.set_4f32_uniform("color", [1.0, 0.0, 0.0, 1.0])?;
            gl::DrawArrays(gl::LINE_LOOP, 0, 4);
        }
        Ok(())
    }
}