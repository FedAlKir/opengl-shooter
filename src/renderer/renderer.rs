use image::ImageError;
use thiserror::Error;
use std::ptr;
use std::path::Path;

use crate::renderer::shader::{Shader, ShaderError};
use crate::renderer::buffer::Buffer;
use crate::renderer::program::ShaderProgram;
use crate::renderer::vertex_array::VertexArray;
use crate::renderer::texture::Texture;
use crate::set_attribute;



const VERTEX_SHADER_SOURCE: &str = r#"
#version 330
in vec2 position;
in vec2 vertexTexCoords;

out vec2 texCoords;

void main() {
    gl_Position = vec4(position, 0.0, 1.0);
    texCoords = vertexTexCoords;
}
"#;

const FRAGMENT_SHADER_SOURCE: &str = r#"
#version 330
in vec2 texCoords;

uniform sampler2D texture0;

out vec4 fragColor;

void main() {
    fragColor = texture(texture0, texCoords);
}
"#;

type Pos = [f32; 2];
type TextureCoords = [f32; 2];

#[repr(C)]
struct Vertex(Pos, TextureCoords);

const VERTICES: [Vertex; 4] = [
    Vertex([-0.5, -0.5], [0.0, 0.0]),
    Vertex([0.5, -0.5], [1.0, 0.0]),
    Vertex([0.5, 0.5], [1.0, 1.0]),
    Vertex([-0.5, 0.5], [0.0, 1.0]),
];

#[rustfmt::skip]
const INDICES: [i32; 6] = [
    0, 1, 2,
    0, 3, 2
];

#[derive(Debug, Error)]
pub enum RendererInitError {
    #[error{"{0}"}]
    ShaderError(#[from] ShaderError),

    #[error{"{0}"}]
    ImageError(#[from] ImageError)
}

pub struct Renderer {
    program: ShaderProgram,
    _vertex_buffer: Buffer,
    vertex_array: VertexArray,
    texture: Texture
}

impl Renderer {
    pub fn new() -> Result<Self, RendererInitError> {
        unsafe {
            let vertex_shader = match Shader::new(VERTEX_SHADER_SOURCE, gl::VERTEX_SHADER) {
                Ok(shader) => shader,
                Err(e) => return Err(RendererInitError::ShaderError(e))
            };

            let fragment_shader = match Shader::new(FRAGMENT_SHADER_SOURCE, gl::FRAGMENT_SHADER) {
                Ok(shader) => shader,
                Err(e) => return Err(RendererInitError::ShaderError(e))
            };

            let program = match ShaderProgram::new(&[vertex_shader, fragment_shader]) {
                Ok(program) => program,
                Err(e) => return Err(RendererInitError::ShaderError(e))
            };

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

            let texture = Texture::new();
            match texture.load(&Path::new("res/textures/img0.png")) {
                Ok(()) => (),
                Err(e) => return Err(RendererInitError::ImageError(e))
            }

            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::Enable(gl::BLEND);

            Ok(Self {
                program,
                _vertex_buffer: vertex_buffer,
                vertex_array,
                texture
            })
        }
    }

    pub fn draw(&self) {
        unsafe {
            gl::ClearColor(0.5, 0.5, 0.5, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            self.texture.bind();
            self.program.apply();
            self.vertex_array.bind();
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());
        }
    }
}