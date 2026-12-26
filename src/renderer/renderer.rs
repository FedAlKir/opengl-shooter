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

use crate::object_manager::Vertex;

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
    shader_program: ShaderProgram,

    _vertex_buffer: Buffer,

    _edges_index_buffer: Buffer,
    _faces_index_buffer: Buffer,

    edges_vertex_array: VertexArray,
    faces_vertex_array: VertexArray,

    edges_indices_count: i32,
    faces_indices_count: i32,
}

impl Renderer {
    pub fn new(
        vertex_file: &str,
        fragment_file: &str,

        vertices: &Vec<Vertex>,
        edges_indices: &Vec<i32>,
        triangles_indices: &Vec<i32>
    ) -> Result<Self, RendererInitError> {
        let vertex_shader_source = fs::read_to_string(vertex_file)?;
        let fragment_shader_source = fs::read_to_string(fragment_file)?;

        unsafe {
            let vertex_shader = Shader::new(vertex_shader_source.as_str(), gl::VERTEX_SHADER)?;
            let fragment_shader = Shader::new(fragment_shader_source.as_str(), gl::FRAGMENT_SHADER)?;

            let shader_program = ShaderProgram::new(
                &[
                    &vertex_shader,
                    &fragment_shader
                ]
            )?;

            let vertex_buffer = Buffer::new(gl::ARRAY_BUFFER);
            vertex_buffer.set_data(&vertices, gl::STATIC_DRAW);

            let edges_vertex_array = VertexArray::new();
            edges_vertex_array.bind();

            let edges_index_buffer = Buffer::new(gl::ELEMENT_ARRAY_BUFFER);
            edges_index_buffer.set_data(&edges_indices, gl::STATIC_DRAW);

            let pos_attrib = shader_program.get_attrib_location("position")?;
            set_attribute!(edges_vertex_array, pos_attrib, Vertex::pos);
            
            let edge_color_attrib = shader_program.get_attrib_location("color")?;
            set_attribute!(edges_vertex_array, edge_color_attrib, Vertex::edge_color);
            
            let faces_vertex_array = VertexArray::new();
            faces_vertex_array.bind();
            
            let faces_index_buffer = Buffer::new(gl::ELEMENT_ARRAY_BUFFER);
            faces_index_buffer.set_data(&triangles_indices, gl::STATIC_DRAW);

            let pos_attrib = shader_program.get_attrib_location("position")?;
            set_attribute!(faces_vertex_array, pos_attrib, Vertex::pos);
            
            let face_color_attrib = shader_program.get_attrib_location("color")?;
            set_attribute!(faces_vertex_array, face_color_attrib, Vertex::face_color);

            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::Enable(gl::BLEND);

            Ok(Self {
                shader_program,

                _vertex_buffer: vertex_buffer,

                _edges_index_buffer: edges_index_buffer,
                _faces_index_buffer: faces_index_buffer,

                edges_vertex_array,
                faces_vertex_array,

                edges_indices_count: edges_indices.len() as i32,
                faces_indices_count: triangles_indices.len() as i32,
            })
        }
    }

    pub fn set_f32_uniform(&self, name: &str, value: f32) -> Result<(), ShaderError> {
        unsafe {
            self.shader_program.set_f32_uniform(name, value)?;
        }
        Ok(())
    }

    pub fn set_vec3_uniform(&self, name: &str, value: [f32; 3]) -> Result<(), ShaderError> {
        unsafe {
            self.shader_program.set_vec3_uniform(name, value)?;
        }
        Ok(())
    }

    pub fn draw(&self) -> Result<(), ShaderError> {
        unsafe {
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

            self.shader_program.apply();

            self.faces_vertex_array.bind();
            gl::DrawElements(
                gl::TRIANGLES,
                self.faces_indices_count,
                gl::UNSIGNED_INT,
                ptr::null()
            );
            
            self.edges_vertex_array.bind();
            gl::DrawElements(
                gl::LINES,
                self.edges_indices_count,
                gl::UNSIGNED_INT,
                ptr::null()
            );
        }
        Ok(())
    }
}