#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub tex: [f32; 2],
    pub edge_color: [f32; 3],
    pub face_color: [f32; 3]
}

impl Vertex {
    pub fn new() -> Vertex {
        Self {
            pos: [0.0, 0.0, 0.0],
            tex: [0.0, 0.0],
            edge_color: [1.0, 0.0, 0.0],
            face_color: [0.2, 0.2, 0.2]
        }
    }

    pub fn from(pos: [f32; 3], tex: [f32; 2]) -> Self {
        let mut v = Self::new();
        v.pos = pos;
        v.tex = tex;
        v
    }
}