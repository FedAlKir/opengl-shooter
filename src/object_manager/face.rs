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

    // pub fn parse(texture: &str, vertices: &Vec<&str>) -> Result<Face, ObjectLoadError> {
    //     if vertices.len() < 4 {
    //         return Err(ObjectLoadError::LineParseError(String::from("Incorrect vertices count in face")));
    //     }
        
    //     let mut f = Face::new();
    //     for i in 1..vertices.len() {
    //         let vertex_data = vertices[i].split("/").collect::<Vec<&str>>();
    //         f.vertices.push(vertex_data[0].parse::<i32>()? - 1);
    //         f.t_vertices.push(vertex_data[1].parse::<i32>()? - 1);
    //     }
    //     f.texture = String::from(texture);

    //     Ok(f)
    // }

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