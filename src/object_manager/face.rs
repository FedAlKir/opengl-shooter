pub struct Face {
    pub vertices: Vec<i32>,
    pub texture: String
}

impl Face {
    pub fn from(vertices: Vec<i32>, texture: &str) -> Self {
        Self {
            vertices,
            texture: String::from(texture)
        }
    }

    pub fn triangles(&self) -> Vec<i32> {
        let mut arr: Vec<i32> = vec![];
        for i in 1..(self.vertices.len() - 1) {
            arr.push(self.vertices[0]);
            arr.push(self.vertices[i]);
            arr.push(self.vertices[i + 1]);
        }

        arr
    }
}