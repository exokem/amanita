use raylib::color::Color;
use raylib::prelude::{RaylibShader, Vector2};
use crate::ray::context::RayViewContext;
use crate::shader::opengl::{GlShader, GlShaderProvider};
use crate::vld::RenderContext;

pub trait ShaderTemplateProvider
{
    fn load_vignette_shader(&mut self) -> GlShader;
}

impl ShaderTemplateProvider for RayViewContext
{
    fn load_vignette_shader(&mut self) -> GlShader {
        let max_opacity = 1.0;
        let spread = 0.35;

        let glsl = format!("
        #version 330
        in vec4 fragColor;
        out vec4 finalColor;
        uniform vec2 resolution;
        uniform vec2 offset;
        void main() {{
            float max_opacity = {max_opacity};
            vec2 uv = (gl_FragCoord.xy - offset.xy) / resolution;
            uv *= 1.0 - uv.yx;
            float vig = clamp(uv.x * uv.y * 16.0, 0.0, 1.0);
            vig = pow(vig, {spread});
            finalColor = vec4(fragColor.r, fragColor.g, fragColor.b, clamp(max_opacity - vig, 0.0, 1.0));
        }}
        ", max_opacity = max_opacity);

        self.load_fragment_shader(&glsl)
    }
}