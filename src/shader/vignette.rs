use raylib::color::Color;
use raylib::prelude::RaylibShader;
use crate::shader::opengl::{GlShader, GlShaderProvider, RenderShader};
use crate::vld::RenderContext;

#[derive(Debug)]
pub struct VignetteShader
{
    pub shader: GlShader,
    pub color: Color,
    max_opacity_loc: i32,
    spread_loc: i32,
}

const VIGNETTE_GLSL: &str = "
#version 330
in vec4 fragColor;
out vec4 finalColor;
uniform vec2 resolution;
uniform vec2 offset;
uniform float max_opacity;
uniform float spread;
void main() {
    vec2 uv = (gl_FragCoord.xy - offset.xy) / resolution;
    uv *= 1.0 - uv.yx;
    float vig = clamp(uv.x * uv.y * 16.0, 0.0, 1.0);
    vig = pow(vig, spread);
    finalColor = vec4(fragColor.r, fragColor.g, fragColor.b, clamp(max_opacity - vig, 0.0, 1.0));
}
";

impl VignetteShader {
    pub fn new(loader: &mut impl GlShaderProvider) -> Self {
        let shader = loader.load_fragment_shader(VIGNETTE_GLSL);

        let max_opacity_loc = shader.handle.get_shader_location("max_opacity");
        let spread_loc = shader.handle.get_shader_location("spread");

        let mut shader = VignetteShader {
            shader,
            color: Color::BLACK,
            max_opacity_loc,
            spread_loc,
        };

        shader.set_max_opacity(1.0);
        shader.set_spread(0.35);

        shader
    }

    pub fn set_max_opacity(&mut self, max_opacity: f32) {
        self.shader.handle.set_shader_value(self.max_opacity_loc, max_opacity);
    }

    pub fn set_spread(&mut self, spread: f32) {
        self.shader.handle.set_shader_value(self.spread_loc, spread);
    }
}

impl RenderShader for VignetteShader
{
    fn apply(&mut self, context: &mut impl RenderContext) -> impl RenderContext {
        let x = self.shader.offset.0;
        let y = self.shader.offset.1;
        let w = self.shader.resolution.0;
        let h = self.shader.resolution.1;
        let mut c = self.shader.apply(context);
        c.fill_rect(x, y, w, h, self.color);
        c
    }

    fn set_resolution(&mut self, w: i32, h: i32) {
        self.shader.set_resolution(w, h);
    }

    fn set_offset(&mut self, x: i32, y: i32) {
        self.shader.set_offset(x, y);
    }

    fn set_region(&mut self, x: i32, y: i32, w: i32, h: i32, window_height: i32) {
        self.shader.set_region(x, y, w, h, window_height);
    }
}