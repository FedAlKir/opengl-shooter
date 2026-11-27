use thiserror::Error;

use crate::renderer::shader::{Shader, ShaderError   };
use crate::renderer::buffer::Buffer;
use crate::renderer::program::ShaderProgram;
use crate::renderer::vertex_array::VertexArray;
use crate::set_attribute;



const VERTEX_SHADER_SOURCE: &str = r#"
#version 330
in vec2 position;
in vec3 color;

out vec3 vertexColor;

void main() {
    gl_Position = vec4(position, 0.0, 1.0);
    vertexColor = color;
}
"#;

const FRAGMENT_SHADER_SOURCE: &str = r#"
#version 330
in vec3 vertexColor;

out vec4 fragColor;

void main() {
    fragColor = vec4(vertexColor, 1.0);
}
"#;

type Pos = [f32; 2];
type Color = [f32; 3];

struct Vertex(Pos, Color);

const VERTICES: [Vertex; 3] = [
    Vertex([-0.5, -0.5], [1.0, 0.0, 0.0]),
    Vertex([0.5, -0.5], [0.0, 1.0, 0.0]),
    Vertex([0.0, 0.5], [0.0, 0.0, 1.0]),
];

#[derive(Debug, Error)]
pub enum RendererInitError {
    #[error{"{0}"}]
    ShaderError(#[from] ShaderError)
}

pub struct Renderer {
    program: ShaderProgram,
    _vertex_buffer: Buffer,
    vertex_array: VertexArray,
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

            let vertex_buffer = Buffer::new(gl::ARRAY_BUFFER);
            vertex_buffer.set_data(&VERTICES, gl::STATIC_DRAW);

            let vertex_array = VertexArray::new();

            let pos_attrib = program.get_attrib_location("position")?;
            set_attribute!(vertex_array, pos_attrib, Vertex::0);

            let color_attrib = program.get_attrib_location("color")?;
            set_attribute!(vertex_array, color_attrib, Vertex::1);

            Ok(Self {
                program,
                _vertex_buffer: vertex_buffer,
                vertex_array
            })
        }
    }

    pub fn draw(&self) {
        unsafe {
            gl::ClearColor(1.0, 1.0, 1.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            self.program.apply();   
            self.vertex_array.bind();
            gl::DrawArrays(gl::TRIANGLES, 0, 3);
        }
    }
}