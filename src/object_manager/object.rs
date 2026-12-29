use crate::object_manager::Vertex;
use crate::object_manager::face::Face;

pub struct Object {
    pub vertices: Vec<Vertex>,
    pub faces: Vec<Face>,
}

impl Object {
    pub fn from(vertices: Vec<Vertex>, faces: Vec<Face>) -> Self {
        Self {
            vertices,
            faces
        }
    }
}