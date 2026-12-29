use std::{ffi::CString, fs};

use crate::renderer::shader::{Shader, ShaderError};
use gl::types::*;

pub struct ShaderProgram {
    pub id: GLuint
}

impl ShaderProgram {
    pub unsafe fn new(shaders: &Vec<Shader>) -> Result<Self, ShaderError> {
        unsafe {
            let program = Self {
                id: gl::CreateProgram(),
            };

            for shader in shaders {
                gl::AttachShader(program.id, shader.id);
            }

            gl::LinkProgram(program.id);

            let mut success: GLint = 0;
            gl::GetProgramiv(program.id, gl::LINK_STATUS, &mut success);

            if success == 1 {
                Ok(program)
            } else {
                let mut error_log_size: GLint = 0;
                gl::GetProgramiv(program.id, gl::INFO_LOG_LENGTH, &mut error_log_size);
                let mut error_log: Vec<u8> = Vec::with_capacity(error_log_size as usize);
                gl::GetProgramInfoLog(
                    program.id,
                    error_log_size,
                    &mut error_log_size,
                    error_log.as_mut_ptr() as *mut _,
                );

                error_log.set_len(error_log_size as usize);
                let log = String::from_utf8(error_log)?;
                Err(ShaderError::LinkingError(log))
            }
        }
    }

    pub unsafe fn from(shaders_files: &[(&str, GLenum)]) -> Result<Self, ShaderError> {
        unsafe {
            let mut shaders: Vec<Shader> = Vec::new();
            for (file, shader_type) in shaders_files {
                let shader_source = fs::read_to_string(*file)?;
                let shader = Shader::new(&shader_source, *shader_type)?;
                shaders.push(shader);
            }

            return Self::new(&shaders);
        }
    }

    pub unsafe fn apply(&self) {
        unsafe { gl::UseProgram(self.id); }
    }

    pub unsafe fn get_attrib_location(&self, attrib: &str) -> Result<GLuint, ShaderError> {
        unsafe {
            let attrib = CString::new(attrib)?;
            Ok(gl::GetAttribLocation(self.id, attrib.as_ptr()) as GLuint)
        }
    }

    pub unsafe fn set_vec3_uniform(&self, name: &str, value: [f32; 3]) -> Result<(), ShaderError> {
        unsafe {
            self.apply();
            let uniform = CString::new(name)?;
            gl::Uniform3f(
                gl::GetUniformLocation(self.id, uniform.as_ptr()),
                value[0],
                value[1],
                value[2]
            );
        }
        Ok(())
    }

    pub unsafe fn set_f32_uniform(&self, name: &str, value: f32) -> Result<(), ShaderError> {
        unsafe {
            self.apply();
            let uniform = CString::new(name)?;
            gl::Uniform1f(
                gl::GetUniformLocation(self.id, uniform.as_ptr()),
                value
            );
        }
        Ok(())
    }
}

impl Drop for ShaderProgram {
    fn drop(&mut self) {
        unsafe {
            gl::DeleteProgram(self.id);
        }
    }
}