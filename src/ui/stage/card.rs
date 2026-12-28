use super::*;

pub struct Part {
    pub first: i32,
    pub count: i32,
    pub picture: Option<glow::Texture>,
    pub tint: Vec3,
    pub blend: Blend,
}

pub struct Card {

    pub gl: Arc<glow::Context>,
    pub program: glow::Program,
    pub show: glow::Program,
    pub corners: glow::VertexArray,
    pub nothing: glow::VertexArray,
    pub buffers: [glow::Buffer; 2],
    pub pictures: Vec<glow::Texture>,
    pub bones: glow::Texture,
    pub parts: Vec<Part>,
    pub target: Option<Target>,
}


pub struct Target {
    pub size: [i32; 2],
    pub smooth: glow::Framebuffer,
    pub plain: glow::Framebuffer,
    pub parts: [glow::Renderbuffer;  2],
    pub picture: glow::Texture,
}

pub const CORNER: &str = "
in vec3 a_at;
in vec3 a_normal;
in vec2 a_uv;
in vec4 a_slots;
in vec4 a_weights;
uniform mat4 u_camera;
uniform highp sampler2D u_bones;
out vec3 v_at;
out vec3 v_normal;
out vec2 v_uv;

mat4 bone(float slot) {
    int i = int(slot + 0.5);
    ivec2 at = ivec2((i % ACROSS) * 3, i / ACROSS);
    vec4 x = texelFetch(u_bones, at, 0);
    vec4 y = texelFetch(u_bones, at + ivec2(1, 0), 0);
    vec4 z = texelFetch(u_bones, at + ivec2(2, 0), 0);
    return transpose(mat4(x, y, z, vec4(0.0, 0.0, 0.0, 1.0)));
}

void main() {
    mat4 m = bone(a_slots.x) * a_weights.x;
    if (a_weights.y > 0.0) m += bone(a_slots.y) * a_weights.y;
    if (a_weights.z > 0.0) m += bone(a_slots.z) * a_weights.z;
    if (a_weights.w > 0.0) m += bone(a_slots.w) * a_weights.w;
    vec4 at = m * vec4(a_at, 1.0);
    v_at = at.xyz / max(at.w, 0.001);
    v_normal = mat3(m) * a_normal;
    v_uv = a_uv;
    gl_Position = u_camera * vec4(v_at, 1.0);
}
";

pub const PIXEL: &str = "
in vec3 v_at;
in vec3 v_normal;
in vec2 v_uv;
uniform sampler2D u_picture;
uniform bool u_has_picture;
uniform vec3 u_tint;
uniform vec3 u_eye;
uniform int u_blend;
out vec4 color;

void main() {
    vec4 paint = u_has_picture ? texture(u_picture, v_uv) : vec4(0.62, 0.62, 0.6, 1.0);
    if (u_blend == 1 && paint.a < 0.5) discard;
    vec3 base = pow(paint.rgb, vec3(2.2)) * u_tint;
    vec3 look = normalize(u_eye - v_at);
    vec3 n = length(v_normal) > 0.0001 ? normalize(v_normal) : look;
    if (dot(n, look) < 0.0) n = -n;
    // A lamp over the viewer's left shoulder, and some light from the sky and the ground.
    vec3 side = normalize(cross(vec3(0.0, 0.0, 1.0), look) + vec3(0.0001, 0.0, 0.0));
    vec3 lamp = normalize(look * 0.8 - side * 0.6 + vec3(0.0, 0.0, 0.8));
    float key = pow(dot(n, lamp) * 0.5 + 0.5, 2.0);
    vec3 around = mix(vec3(0.20, 0.19, 0.17), vec3(0.36, 0.38, 0.40), n.z * 0.5 + 0.5);
    float rim = pow(1.0 - dot(n, look), 4.0) * 0.25;
    vec3 lit = base * (around + key * vec3(1.05, 1.02, 0.96)) + rim * (base + 0.04);
    if (u_blend == 3) lit = base;
    color = vec4(pow(min(lit, vec3(1.0)), vec3(1.0 / 2.2)), u_blend >= 2 ? paint.a : 1.0);
}
";

pub const WHOLE: &str = "
void main() {
    vec2 at = vec2(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0);
    gl_Position = vec4(at, 0.0, 1.0);
}
";

pub const COPY: &str = "
uniform sampler2D u_picture;
uniform vec2 u_corner;
out vec4 color;
void main() {
    color = vec4(texelFetch(u_picture, ivec2(gl_FragCoord.xy - u_corner), 0).rgb, 1.0);
}
";

pub unsafe fn prog1(gl: &glow::Context, v: &str, pxl: &str) -> Result<glow::Program, String> {
    let head = match ShaderVersion::get(gl) {
        ShaderVersion::Gl140 => "#version 140\n",
        ShaderVersion::Es300 => "#version 300 es\nprecision highp float;\nprecision highp int;\n",
        _ => return Err(tr!("This graphics driver is too old to show models").into()),
    };
     unsafe {
        let program = gl.create_program()?;
        for (i, n) in ["a_at", "a_normal", "a_uv", "a_slots", "a_weights"].into_iter().enumerate() {
            gl.bind_attrib_location(program, i as u32, n);  // ugly
        }
        let mut r = Ok(program);
           for (kind, s) in [(glow::VERTEX_SHADER, v), (glow::FRAGMENT_SHADER, pxl)] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, &format!("{head}{}", s.replace("ACROSS", &ACROSS.to_string())));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                r = Err(gl.get_shader_info_log(shader));
            }
            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if r.is_ok() && !gl.get_program_link_status(program) {
            r = Err(gl.get_program_info_log(program));
        }
        if r.is_err() {
            gl.delete_program(program);
        }
        r
    }
}

pub fn bytes<T: Copy>(items: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(items.as_ptr().cast(), size_of_val(items)) }
}

impl Card {
    pub unsafe fn new(gl: Arc<glow::Context>, aa: Shape) -> Result<Self, String> {
        unsafe {
            let draw = prog1(&gl, CORNER, PIXEL)?;
             let show = prog1(&gl, WHOLE, COPY).inspect_err(|_| gl.delete_program(draw))?;
            let bffrs  = [gl.create_buffer()?, gl.create_buffer()?];
            let new_corn = gl.create_vertex_array()?;
            let wdst = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(64) as usize;
            gl.bind_vertex_array(Some(new_corn));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(bffrs[0]));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&aa.vertices), glow::STATIC_DRAW);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(bffrs[1]));
            gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, bytes(&aa.indices), glow::STATIC_DRAW);
            const { assert!(size_of::<Vertex>() == 44) };
            for (i, count, kind, scaled1, y) in [
                (0, 3, glow::FLOAT, false, 0),
                (1, 3, glow::FLOAT, false, 12),
                (2, 2, glow::FLOAT, false, 24),
                (3, 4, glow::UNSIGNED_SHORT, false, 32),
                (4, 4, glow::UNSIGNED_BYTE, true, 40),
            ] {
                gl.enable_vertex_attrib_array(i);
                gl.vertex_attrib_pointer_f32(i, count, kind, scaled1,  44, y);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER,  None);

            gl.active_texture(glow::TEXTURE0);
            gl.bind_buffer(glow::PIXEL_UNPACK_BUFFER, None);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let mut my_pict = Vec::new();
            for pctr in aa.pictures.iter() {
                let textu2 = gl.create_texture()?;
                gl.bind_texture(glow::TEXTURE_2D, Some(textu2));
                 let fitss1 = pctr.width.max(pctr.height) <= wdst;
                let (size, pixels) =
                    if fitss1 { ((pctr.width, pctr.height), &pctr.pixels[..]) } else { ((1,   1), &[160, 160, 155, 255][..]) };

                let pixels = glow::PixelUnpackData::Slice(Some(pixels));

                let (w, h) = (size.0 as i32, size.1 as i32);
                gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA8 as i32, w, h, 0, glow::RGBA, glow::UNSIGNED_BYTE, pixels);
                // todo
                gl.generate_mipmap(glow::TEXTURE_2D);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
                gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::LINEAR as i32);
                my_pict.push(textu2);

            }
            let the_bones = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(the_bones));
            for kind in [glow::TEXTURE_MIN_FILTER, glow::TEXTURE_MAG_FILTER] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, kind, glow::NEAREST as i32);
            }
            gl.bind_texture(glow::TEXTURE_2D, None);

            let mut p: Vec<Part> = aa
                .parts
                .iter()
                .filter_map(|parts1|  {
                    let mat = aa.materials.get(parts1.material)?;
                    Some(Part {
                        first: (parts1.first * 4) as i32,
                        count: parts1.count as i32,
                        picture: mat.picture.and_then(|i| my_pict.get(i).copied()),
                        tint: mat.tint,
                        blend: mat.blend,
                    })
                })
                .collect();
            p.sort_by_key(|parts1| matches!(parts1.blend, Blend::Glass | Blend::Glow));
            let no   = gl.create_vertex_array()?;
            Ok(Self {
                program: draw,
                show,
                corners: new_corn,
                nothing: no,
                buffers: bffrs,
                pictures: my_pict,
                bones: the_bones,
                parts: p,
                target: None,
                gl,
            })
        }


    }

    pub unsafe fn pnt(&mut self, [x, y, w, h]: [i32; 4], vw: &View) -> Result<(), String> {


        unsafe {
            let gl = self.gl.clone();
            let scre = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);

            if self.target.as_ref().is_none_or(|t| t.size != [w, h]) {
                if let Some(old) = self.target.take() {

                    old.del(&gl);
                }
                let trgt = Target::new(&gl, [w, h]);
                gl.bind_framebuffer(glow::FRAMEBUFFER, scre);
                self.target = Some(trgt?);
            }
            let Some(trgt) =  &self.target else { return Ok(()) };

            let mut rws = vec![0f32; vw.bones.len().div_ceil(ACROSS).max(1) * ACROSS * 12];
            for (out, cur_bone) in  rws.as_chunks_mut::<12>().0.iter_mut().zip(&vw.bones) {
                out.copy_from_slice(&cur_bone.transpose().to_cols_array()[..12]);
            }
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.bones));
             let   (across_x, dwn) = ((ACROSS * 3) as i32, (rws.len() / (ACROSS * 12)) as i32);
            let d = glow::PixelUnpackData::Slice(Some(bytes(&rws)));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::RGBA32F as i32, across_x, dwn, 0, glow::RGBA, glow::FLOAT, d);

            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(trgt.smooth));
            gl.disable(glow::SCISSOR_TEST);
            gl.disable(glow::CULL_FACE);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            gl.color_mask(true, true, true, true);
            gl.viewport(0, 0, w, h);
            let [r, g, b, _] = rgb(theme::FIELD);
            gl.clear_color(r, g, b, 1.0);
            gl.clear_depth(1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);

            gl.use_program(Some(self.program));
            let pl = |name_val:  &str| gl.get_uniform_location(self.program, name_val);
            gl.uniform_matrix_4_f32_slice(pl("u_camera").as_ref(), false, &vw.camera.to_cols_array());
            gl.uniform_3_f32_slice(pl("u_eye").as_ref(), &vw.eye.to_array());
            gl.uniform_1_i32(pl("u_bones").as_ref(), 1);
            gl.uniform_1_i32(pl("u_picture").as_ref(), 0);
            let [hs, tint, blend] = ["u_has_picture", "u_tint", "u_blend"].map(pl);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_vertex_array(Some(self.corners));
            gl.blend_equation(glow::FUNC_ADD);
            for thing in &self.parts {
                let clr = matches!(thing.blend, Blend::Glass | Blend::Glow);
                gl.depth_mask(!clr);
                if clr {
                    gl.enable(glow::BLEND);
                    let onto = if thing.blend == Blend::Glow { glow::ONE } else { glow::ONE_MINUS_SRC_ALPHA };
                    gl.blend_func(glow::SRC_ALPHA, onto);
                } else {
                    gl.disable(glow::BLEND);
                }
                gl.bind_texture(glow::TEXTURE_2D, thing.picture);
                gl.uniform_1_i32(hs.as_ref(), thing.picture.is_some().into());
                gl.uniform_3_f32_slice(tint.as_ref(), &thing.tint.to_array());
                gl.uniform_1_i32(blend.as_ref(), thing.blend as i32);
                gl.draw_elements(glow::TRIANGLES, thing.count, glow::UNSIGNED_INT, thing.first);
            }
            gl.depth_mask(true);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);

            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(trgt.smooth));
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(trgt.plain));
            gl.blit_framebuffer(0,   0, w, h, 0, 0, w, h, glow::COLOR_BUFFER_BIT, glow::NEAREST);

            gl.bind_framebuffer(glow::FRAMEBUFFER, scre);
            gl.viewport(x, y,  w, h);
            gl.enable(glow::SCISSOR_TEST);
            gl.use_program(Some(self.show));
            gl.bind_texture(glow::TEXTURE_2D, Some(trgt.picture));
            gl.uniform_1_i32(gl.get_uniform_location(self.show, "u_picture").as_ref(), 0);
            gl.uniform_2_f32(gl.get_uniform_location(self.show, "u_corner").as_ref(), x as f32, y as f32);
            gl.bind_vertex_array(Some(self.nothing));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.enable(glow::BLEND);
            while gl.get_error() != glow::NO_ERROR {}
            Ok(())
        }
    }
}

pub fn rgb(clr2: Color32) -> [f32; 4] {
    clr2.to_array().map(|v| f32::from(v) / 255.0)
}
