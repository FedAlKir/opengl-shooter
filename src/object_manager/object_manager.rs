use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Error;
use std::num::{ParseFloatError, ParseIntError};

use crate::object_manager::vertex::Vertex;
use crate::object_manager::face::Face;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ObjectLoadError {
    #[error{"{0}"}]
    FileNotFoundError(#[from] Error),

    #[error{"{0}"}]
    IntParseError(#[from] ParseIntError),

    #[error{"{0}"}]
    FloatParseError(#[from] ParseFloatError),

    #[error{"{0}"}]
    LineParseError(String),
}

pub struct Object {
    pub vertices: Vec<Vertex>,
    pub faces: Vec<Face>
}

impl Object {
    pub fn new() -> Object {
        Object {
            vertices: vec![],
            faces: vec![]
        }
    }
}

pub struct ObjectManager {
    objects: HashMap<String, Object>
}

impl ObjectManager {
    pub fn new() -> ObjectManager {
        return ObjectManager {
            objects: HashMap::new()
        }
    }

    pub fn load_obj(&mut self, name: &str, path: &str) -> Result<(Vec<i32>, Vec<i32>), ObjectLoadError> {
        let obj_file = fs::read_to_string(path)?;
        let mut new_object = Object::new();

        let mut edges: HashMap<i32, HashSet<i32>> = HashMap::new();

        let mut edges_indices = Vec::new();
        let mut triangles_indices = Vec::new();

        let lines = obj_file.split("\n");
        for line in lines {
            match line.chars().nth(0) {
                Some(c) => if c == '#' { continue; },
                None => { continue; }
            }
            let data_arr: Vec<&str> = line.split_whitespace().collect();
            if data_arr.is_empty() { continue; }
            match data_arr[0] {
                "v" => {
                    new_object.vertices.push(Vertex::parse(line)?);
                },
                "f" => {
                    let f = Face::parse(line)?;
                    triangles_indices.append(&mut f.triangles());
                    for i in 0..f.vertices.len() {
                        let v1 = f.vertices[i];
                        let v2 = f.vertices[(i + 1) % f.vertices.len()];

                        if (edges.contains_key(&v1) && edges[&v1].contains(&v2)) ||
                           (edges.contains_key(&v2) && edges[&v2].contains(&v1)) 
                           { continue; }

                        match edges.get_mut(&v1) {
                            Some(set) => {
                                set.insert(v2);
                            },
                            None => {
                                edges.insert(v1, HashSet::from([v2]));
                            }
                        }
                        edges_indices.push(v1);
                        edges_indices.push(v2);
                    }
                    new_object.faces.push(f);
                },
                _ => continue
            }
        }

        self.objects.insert(String::from(name), new_object);

        Ok((edges_indices, triangles_indices))
    }

    pub fn get_obj(&self, name: &str) -> Option<&Object> {
        if self.objects.contains_key(name) { Some(&self.objects[name]) }
        else { None }
    }
}