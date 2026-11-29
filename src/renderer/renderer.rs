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

uniform sampler2D logoTexture;
uniform sampler2D texture;
uniform bool useTexture;
uniform vec4 color;

out vec4 fragColor;

void main() {
    if (useTexture) {
        vec4 color0 = texture(logoTexture, texCoords);
        vec4 color1 = texture(texture, texCoords);
        fragColor = mix(color0, color1, 0.6) * color0.a;
    }
    else {
        fragColor = color;
    }
}
"#;

type Pos = [f32; 2];
type TextureCoords = [f32; 2];

#[repr(C)]
struct Vertex(Pos, TextureCoords);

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

const SQUARE_VERTICES: [Vertex; 4] = [
    Vertex([-0.75, -0.75], [0.0, 0.0]),
    Vertex([0.75, -0.75], [0.0, 0.0]),
    Vertex([0.75, 0.75], [0.0, 0.0]),
    Vertex([-0.75, 0.75], [0.0, 0.0]),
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
    _index_buffer: Buffer,
    _square_vertex_buffer: Buffer,
    vertex_array: VertexArray,
    texture0: Texture,
    texture1: Texture
}

impl Renderer {
    pub fn new() -> Result<Self, RendererInitError> {
        unsafe {
            let vertex_shader = Shader::new(VERTEX_SHADER_SOURCE, gl::VERTEX_SHADER)?;
            let fragment_shader = Shader::new(FRAGMENT_SHADER_SOURCE, gl::FRAGMENT_SHADER)?;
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

            let square_vertex_buffer = Buffer::new(gl::ARRAY_BUFFER);
            square_vertex_buffer.set_data(&SQUARE_VERTICES, gl::STATIC_DRAW);

            let square_pos_attrib = program.get_attrib_location("position")?;
            set_attribute!(vertex_array, square_pos_attrib, Vertex::0);

            let square_tex_attrib = program.get_attrib_location("vertexTexCoords")?;
            set_attribute!(vertex_array, square_tex_attrib, Vertex::1);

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
                _vertex_buffer: vertex_buffer,
                _index_buffer: index_buffer,
                _square_vertex_buffer: square_vertex_buffer,
                vertex_array,
                texture0: rust_logo_texture,
                texture1: texture
            })
        }
    }

    pub fn draw(&self) -> Result<(), ShaderError> {
        unsafe {
            self.program.set_i32_uniform("useTexture", 0)?;
            gl::ClearColor(0.5, 0.5, 0.5, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            self.texture0.activate(gl::TEXTURE0);
            self.texture1.activate(gl::TEXTURE1);
            self.program.apply();
            self.vertex_array.bind();
            gl::DrawElements(gl::TRIANGLES, 6, gl::UNSIGNED_INT, ptr::null());

            self.program.set_i32_uniform("useTexture", 1)?;
            self.program.set_4f32_uniform("color", [1.0, 0.0, 0.0, 1.0])?;
            gl::DrawArrays(gl::LINE_LOOP, 0, 4);

            Ok(())
        }
    }
}