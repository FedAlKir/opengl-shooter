use crate::object_manager::object_manager::ObjectLoadError;

pub struct Vertex {
    pub pos: [f64; 3],
    pub edge_color: [f64; 3],
    pub face_color: [f64; 3]
}

impl Vertex {
    pub fn new() -> Vertex {
        Vertex {
            pos: [0.0, 0.0, 0.0],
            edge_color: [1.0, 0.0, 0.0],
            face_color: [0.0, 0.0, 1.0]
        }
    }

    pub fn parse(s: &str) -> Result<Vertex, ObjectLoadError> {
        let mut v = Vertex::new();
        let vertices: Vec<&str> = s.split_whitespace().collect();
        if vertices.len() < 4 || vertices.len() > 5 {
            return Err(ObjectLoadError::LineParseError(String::from("Incorrect coords count in vertex")));
        }
        
        for i in 1..4 {
            let vertex_coord: Vec<&str> = vertices[i].split_whitespace().collect();
            v.set_pos(i - 1, vertex_coord[0].parse::<f64>()?);
        }

        Ok(v)
    }

    pub fn set_pos(&mut self, idx: usize, value: f64) {
        self.pos[idx] = value;
    }
}