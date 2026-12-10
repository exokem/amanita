use raylib::prelude::{RaylibShader, Shader, Vector2};
use crate::ray::context::RayViewContext;
use crate::vld::RenderContext;

pub trait RenderShader {
    fn apply(&mut self, context: &mut impl RenderContext) -> impl RenderContext;

    fn set_resolution(&mut self, w: i32, h: i32);

    fn set_offset(&mut self, x: i32, y: i32);

    fn set_region(&mut self, x: i32, y: i32, w: i32, h: i32, window_height: i32);
}

#[derive(Debug)]
pub struct GlShader {
    pub handle: Shader,
    pub(super) resolution: (i32, i32),
    pub(super) offset: (i32, i32),
    resolution_loc: i32,
    offset_loc: i32,
}

impl RenderShader for GlShader {
    fn apply(&mut self, context: &mut impl RenderContext) -> impl RenderContext {
        context.apply_shader(self)
    }

    fn set_resolution(&mut self, w: i32, h: i32) {
        self.resolution = (w, h);
        self.handle.set_shader_value(self.resolution_loc, Vector2::new(w as f32, h as f32))
    }

    fn set_offset(&mut self, x: i32, y: i32) {
        self.offset = (x, y);
        self.handle.set_shader_value(self.offset_loc, Vector2::new(x as f32, y as f32))
    }

    fn set_region(&mut self, x: i32, y: i32, w: i32, h: i32, window_height: i32) {
        let offset = (x, y);
        let y = window_height - (y + h);
        self.set_resolution(w, h);
        self.set_offset(x, y);
        self.offset = offset;
    }
}

pub trait GlShaderProvider
{
    fn load_shader(&mut self, vertex: Option<&str>, fragment: Option<&str>) -> GlShader;

    fn load_vertex_shader(&mut self, vertex: &str) -> GlShader {
        self.load_shader(Some(vertex), None)
    }

    fn load_fragment_shader(&mut self, fragment: &str) -> GlShader {
        self.load_shader(None, Some(fragment))
    }
}

impl GlShaderProvider for RayViewContext {
    fn load_shader(&mut self, vertex: Option<&str>, fragment: Option<&str>) -> GlShader {
        let handle = self.handle.load_shader_from_memory(&self.thread, vertex, fragment);

        let rl = handle.get_shader_location("resolution");
        let ol = handle.get_shader_location("offset");
        GlShader {
            handle,
            resolution: (self.handle.get_screen_width(), self.handle.get_screen_height()),
            offset: (0, 0),
            resolution_loc: rl,
            offset_loc: ol,
        }
    }
}