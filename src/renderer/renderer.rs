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

// type Pos = [f32; 3];
// type Color = [f32; 3];

// #[repr(C)]
// struct Vertex(Pos, Color, Color);

// const VERTICES: [Vertex; 8] = [
//     Vertex([0.5, 0.5, 0.5], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]),   //A: 0
//     Vertex([0.5, -0.5, 0.5], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),  //B: 1
//     Vertex([-0.5, -0.5, 0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), //C: 2
//     Vertex([-0.5, 0.5, 0.5], [1.0, 0.0, 0.0], [0.0, 1.0, 1.0]),  //D: 3
    
//     Vertex([0.5, 0.5, -0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),  //A1: 4
//     Vertex([0.5, -0.5, -0.5], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0]), //B1: 5
//     Vertex([-0.5, -0.5, -0.5], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]),//C1: 6
//     Vertex([-0.5, 0.5, -0.5], [1.0, 0.0, 0.0], [1.0, 1.0, 1.0]), //D1: 7
// ];

// #[rustfmt::skip]
// const FACES_INDICES: [u32; 36] = [
//     // ABCD
//     0, 2, 1,
//     2, 0, 3,

//     // A1B1C1D1
//     4, 5, 6,
//     6, 7, 4,

//     // ABB1A1
//     0, 1, 5,
//     5, 4, 0,

//     // BCC1B1
//     1, 2, 6,
//     6, 5, 1,

//     // CDD1C1
//     2, 3, 7,
//     7, 6, 2,

//     // ADD1A1
//     0, 7, 3,
//     7, 0, 4
// ];

// #[rustfmt::skip]
// const EDGES_INDICES: [i32; 24] = [
//     0, 1, //AB
//     1, 2, //BC
//     2, 3, //CD
//     3, 0, //DA

//     0, 4, //AA1
//     1, 5, //BB1
//     2, 6, //CC1
//     3, 7, //DD1

//     4, 5, //A1B1
//     5, 6, //B1C1
//     6, 7, //C1D1
//     7, 4  //D1A1
// ];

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
    edges_program: ShaderProgram,
    faces_program: ShaderProgram,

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
        edges_geometry_file: &str,
        faces_geometry_file: &str,
        fragment_file: &str,

        vertices: &Vec<Vertex>,
        edges_indices: &Vec<i32>,
        triangles_indices: &Vec<i32>
    ) -> Result<Self, RendererInitError> {
        let vertex_shader_source = fs::read_to_string(vertex_file)?;
        let edges_geometry_shader_source = fs::read_to_string(edges_geometry_file)?;
        let faces_geometry_shader_source = fs::read_to_string(faces_geometry_file)?;
        let fragment_shader_source = fs::read_to_string(fragment_file)?;

        unsafe {
            let vertex_shader = Shader::new(vertex_shader_source.as_str(), gl::VERTEX_SHADER)?;
            let edges_geometry_shader = Shader::new(edges_geometry_shader_source.as_str(), gl::GEOMETRY_SHADER)?;
            let faces_geometry_shader = Shader::new(faces_geometry_shader_source.as_str(), gl::GEOMETRY_SHADER)?;
            let fragment_shader = Shader::new(fragment_shader_source.as_str(), gl::FRAGMENT_SHADER)?;

            let edges_program = ShaderProgram::new(
                &[
                    &vertex_shader,
                    &edges_geometry_shader,
                    &fragment_shader
                ]
            )?;
            let faces_program = ShaderProgram::new(
                &[
                    &vertex_shader,
                    &faces_geometry_shader,
                    &fragment_shader
                ]
            )?;

            let vertex_buffer = Buffer::new(gl::ARRAY_BUFFER);
            vertex_buffer.set_data(&vertices, gl::STATIC_DRAW);

            let edges_vertex_array = VertexArray::new();
            edges_vertex_array.bind();

            let edges_index_buffer = Buffer::new(gl::ELEMENT_ARRAY_BUFFER);
            edges_index_buffer.set_data(&edges_indices, gl::STATIC_DRAW);

            let pos_attrib = edges_program.get_attrib_location("position")?;
            set_attribute!(edges_vertex_array, pos_attrib, Vertex::pos);
            
            let edge_color_attrib = edges_program.get_attrib_location("color")?;
            set_attribute!(edges_vertex_array, edge_color_attrib, Vertex::edge_color);
            
            let faces_vertex_array = VertexArray::new();
            faces_vertex_array.bind();
            
            let faces_index_buffer = Buffer::new(gl::ELEMENT_ARRAY_BUFFER);
            faces_index_buffer.set_data(&triangles_indices, gl::STATIC_DRAW);

            let pos_attrib = faces_program.get_attrib_location("position")?;
            set_attribute!(faces_vertex_array, pos_attrib, Vertex::pos);
            
            let face_color_attrib = faces_program.get_attrib_location("color")?;
            set_attribute!(faces_vertex_array, face_color_attrib, Vertex::face_color);

            gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
            gl::Enable(gl::BLEND);

            Ok(Self {
                edges_program,
                faces_program,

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
            self.faces_program.set_f32_uniform(name, value)?;
            self.edges_program.set_f32_uniform(name, value)?;
        }
        Ok(())
    }

    pub fn set_vec3_uniform(&self, name: &str, value: [f32; 3]) -> Result<(), ShaderError> {
        unsafe {
            self.edges_program.set_vec3_uniform(name, value)?;
            self.faces_program.set_vec3_uniform(name, value)?;
        }
        Ok(())
    }

    pub fn draw(&self) -> Result<(), ShaderError> {
        unsafe {
            gl::ClearColor(0.0, 0.0, 0.0, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

            self.faces_program.apply();
            self.faces_vertex_array.bind();
            gl::DrawElements(
                gl::TRIANGLES,
                self.faces_indices_count,
                gl::UNSIGNED_INT,
                ptr::null()
            );
            
            self.edges_program.apply();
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