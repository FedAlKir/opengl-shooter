use crate::object_manager::object_manager::ObjectLoadError;

pub struct Face {
    pub vertices: Vec<i32>
}

impl Face {
    pub fn new() -> Face {
        Face {
            vertices: vec![]
        }
    }

    pub fn parse(s: &str) -> Result<Face, ObjectLoadError> {
        let mut f = Face::new();
        let vertices: Vec<&str> = s.split_whitespace().collect();
        if vertices.len() < 4 {
            return Err(ObjectLoadError::LineParseError(String::from("Incorrect vertices count in face")));
        }
        
        for i in 1..vertices.len() {
            let num = vertices[i].split("/").collect::<Vec<&str>>()[0];
            f.vertices.push(num.parse::<i32>()? - 1);
        }

        Ok(f)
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