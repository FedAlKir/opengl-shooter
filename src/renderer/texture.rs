use gl::types::*;

use std::path::Path;
use image::{EncodableLayout, ImageError};

#[derive(Clone)]
pub struct Texture {
    pub id: GLuint,
}

impl Texture {
    pub unsafe fn new() -> Self {
        unsafe {
            let mut id: GLuint = 0;
            gl::GenTextures(1, &mut id);
            Self { id }
        }
    }

    pub unsafe fn bind(&self) {
        unsafe {
            gl::BindTexture(gl::TEXTURE_2D, self.id);
        }
    }

    pub unsafe fn load(&self, path: &Path) -> Result<(), ImageError> {
        unsafe {
            self.bind();

            let img = image::open(path)?.into_rgba8();
            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as i32,
                img.width() as i32,
                img.height() as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                img.as_bytes().as_ptr() as *const _
            );
            gl::GenerateMipmap(gl::TEXTURE_2D);

            Ok(())
        }
    }

    pub unsafe fn activate(&self, unit: GLuint) {
        unsafe {
            gl::ActiveTexture(unit);
            self.bind();
        }
    }
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteTextures(1, [self.id].as_ptr());
        }
    }
}