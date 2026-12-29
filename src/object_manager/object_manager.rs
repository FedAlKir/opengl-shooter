use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Error;
use std::num::{ParseFloatError, ParseIntError};
use std::path::Path;
use std::rc::Rc;

use crate::renderer::Texture;

use crate::object_manager::vertex::Vertex;
use crate::object_manager::face::Face;
use crate::object_manager::object::Object;

use image::ImageError;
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

    #[error{"{0}"}]
    TextureLoadingError(#[from] ImageError),
}

pub struct ObjectManager {
    objects: HashMap<String, Object>,
    textures: HashMap<String, Rc<Texture>>
}

pub struct DrawBatch {
    pub first_idx: usize,
    pub count: usize,
    pub texture: Rc<Texture>
}

impl ObjectManager {
    pub fn new() -> Self {
        return Self {
            objects: HashMap::new(),
            textures: HashMap::new()
        }
    }

    pub fn load_obj(&mut self, name: &str, path: &str) -> Result<(), ObjectLoadError> {
        let obj_file = fs::read_to_string(path)?;
        let lines: Vec<&str> = obj_file.lines().collect();

        let mut vertices_map: HashMap<(usize, usize), usize> = HashMap::new();
        let mut geo_vertices: Vec<[f32; 3]> = Vec::new();
        let mut tex_vertices: Vec<[f32; 2]> = Vec::new();

        let mut faces: Vec<Face> = Vec::new();

        let mut curr_mtl = "";

        for line in lines {
            match line.chars().nth(0) {
                Some(c) => if c == '#' { continue; },
                None => { continue; }
            }

            let data: Vec<&str> = line.split_whitespace().collect();
            if data.is_empty() { continue; }
            match data[0] {
                "v" => {
                    if data.len() < 4 { return Err(ObjectLoadError::LineParseError(String::from("Vertex line has less than 3 coords"))); }
                    geo_vertices.push([
                        data[1].parse::<f32>()?,
                        data[2].parse::<f32>()?,
                        data[3].parse::<f32>()?,
                    ]);
                },
                "vt" => {
                    tex_vertices.push([
                        data[1].parse::<f32>()?,
                        data[2].parse::<f32>()?,
                    ]);
                },
                "f" => {
                    let mut f_vertices: Vec<i32> = Vec::new();
                    for i in 1..data.len() {
                        let face_vertex_data: Vec<&str> = data[i].split("/").collect();
                        let geo_v_idx = face_vertex_data[0].parse::<usize>()? - 1;
                        let tex_v_idx = face_vertex_data[1].parse::<usize>()? - 1;
                        
                        match vertices_map.get(&(geo_v_idx, tex_v_idx)) {
                            Some(v) => {
                                f_vertices.push(*v as i32);
                            },
                            None => {
                                let new_v_idx = vertices_map.len();
                                vertices_map.insert((geo_v_idx, tex_v_idx), new_v_idx);
                                f_vertices.push(new_v_idx as i32);
                            }
                        }
                    }
                    let face = Face::from(f_vertices, curr_mtl);
                    faces.push(face);
                },
                "mtllib" => {
                    self.parse_mtl(name, format!("res/models/{}/{}", name, data[1]).as_str())?;
                },
                "usemtl" => {
                    curr_mtl = data[1];
                },
                _ => { continue; }
            }
        }

        let mut vertices: Vec<Vertex> = Vec::with_capacity(vertices_map.len());
        vertices.resize(vertices_map.len(), Vertex::new());

        for ((geo_v_idx, tex_v_idx), idx) in vertices_map {
            vertices[idx] = Vertex::from(geo_vertices[geo_v_idx], tex_vertices[tex_v_idx]);
        }

        self.objects.insert(String::from(name), Object::from(vertices, faces));

        Ok(())
    }

    pub fn parse_mtl(&mut self, name: &str, path: &str) -> Result<(), ObjectLoadError> {
        let mtl_file = fs::read_to_string(path)?;
        let lines: Vec<&str> = mtl_file.lines().collect();

        let mut curr_mtl = "";
        for line in lines {
            match line.chars().nth(0) {
                Some(c) => if c == '#' { continue; },
                None => { continue; }
            }
            let data = line.split_whitespace().collect::<Vec<&str>>();
            if data.is_empty() { continue; }

            match data[0] {
                "newmtl" => {
                    curr_mtl = data[1];
                    unsafe {
                        self.textures.insert(String::from(curr_mtl), Rc::new(Texture::new()));
                    }
                },
                "map_Kd" => {
                    unsafe {
                        self.textures[curr_mtl].load(&Path::new(format!("res/models/{}/{}", name, data[1]).as_str()))?;
                    }
                },
                _ => continue
            }
        }

        Ok(())
    }

    pub fn get_obj(&self, name: &str) -> Option<&Object> {
        if self.objects.contains_key(name) { Some(&self.objects[name]) }
        else { None }
    }

    pub fn draw_batches_with_triangles(&self, objects: &Vec<&str>) -> (Vec<i32>, Vec<DrawBatch>) {
        let mut textures: HashMap<&String, Vec<&Face>> = HashMap::new();
        for key in objects {
            for face in &self.objects[*key].faces {
                match textures.get_mut(&face.texture) {
                    Some(vec) => {
                        vec.push(face);
                    },
                    None => {
                        textures.insert(&face.texture, Vec::from([face]));
                    }
                }
            }
        }

        let mut triangles: Vec<i32> = Vec::new();
        let mut draw_batches: Vec<DrawBatch> = Vec::new();
        for (texture, faces) in textures {
            let prev_count = triangles.len();
            for face in faces {
                triangles.append(&mut face.triangles());
            }
            draw_batches.push(DrawBatch {
                first_idx: prev_count,
                count: triangles.len() - prev_count,
                texture: Rc::clone(&self.textures[texture])
            });
        }
        (triangles, draw_batches)
    }

    // pub fn triangles(&self, objects: &Vec<&str>) -> Vec<i32> {
    //     let mut res: Vec<i32> = vec![];
    //     for key in objects {
    //         for face in &self.objects[*key].faces {
    //             res.append(& mut face.triangles());
    //         }
    //     }
    //     res
    // }

    pub fn edges(&self, objects: &Vec<&str>) -> Vec<i32> {
        let mut res: Vec<i32> = vec![];
        let mut edges: HashMap<i32, HashSet<i32>> = HashMap::new();
        for key in objects {
            for face in &self.objects[*key].faces {
                for i in 0..face.vertices.len() {
                    let v1 = face.vertices[i];
                    let v2 = face.vertices[(i + 1) % face.vertices.len()];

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
                    res.push(v1);
                    res.push(v2);
                }
            }
        }
        res
    }
}