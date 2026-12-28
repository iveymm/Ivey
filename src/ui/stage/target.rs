use super::*;

impl Target {
    pub unsafe fn new(gl: &glow::Context, [w, h]: [i32; 2]) -> Result<Self, String> {
        unsafe {
            let s = gl.get_parameter_i32(glow::MAX_SAMPLES).clamp(0, 4);
            let parts_val = [gl.create_renderbuffer()?, gl.create_renderbuffer()?];
            for (part, form) in parts_val.into_iter().zip([glow::RGBA8, glow::DEPTH_COMPONENT24]) {
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(part));
                gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, s, form, w, h);
            }
            gl.bind_renderbuffer(glow::RENDERBUFFER, None);
            let pictu_2 = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(pictu_2));
            let my_empty = glow::PixelUnpackData::Slice(None);
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, my_empty);
            for t2 in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, t2, glow::NEAREST as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);

            let (smooth, plain2) = (gl.create_framebuffer()?, gl.create_framebuffer()?);
            let targ = Self { size: [w, h], smooth, plain: plain2,  parts: parts_val, picture: pictu_2 };
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(smooth));
            for (part, place) in parts_val.into_iter().zip([glow::COLOR_ATTACHMENT0, glow::DEPTH_ATTACHMENT]) {
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, place, glow::RENDERBUFFER, Some(part));
            }
            let ready = gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(plain2));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(pictu_2), 0);
            if ready && gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE {
                Ok(targ)
            } else {
                targ.del(gl);
                Err(tr!("This graphics driver is too old to show models").into())
            }
        }
    }

    pub unsafe fn del(self, gl: &glow::Context) {
        unsafe {
            gl.delete_framebuffer(self.smooth);
            gl.delete_framebuffer(self.plain);
            gl.delete_texture(self.picture);
            for prt in self.parts {
                gl.delete_renderbuffer(prt);
            }
        }


    }
}

impl Drop for Card {
    fn drop(&mut self) {
        let gl = &self.gl;

        unsafe {
            if let Some(a_target) = self.target.take() {
                a_target.del(gl);
            }
            for text_val in self.pictures.drain(..).chain([self.bones]) {
                gl.delete_texture(text_val);
            }
            for buffer in self.buffers {
                gl.delete_buffer(buffer);
            }
            gl.delete_vertex_array(self.corners);
            gl.delete_vertex_array(self.nothing);
            gl.delete_program(self.program);
            gl.delete_program(self.show);
        }
    }
}
