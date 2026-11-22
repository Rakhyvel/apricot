//! Drawing into a texture instead of the screen, for minimaps, mirrors, cameras on screens, etc.

use nalgebra_glm::{I32Vec2, Vec4};

use crate::{
    error::Error,
    opengl::{self, Fbo, Texture},
    render::{assets::TextureId, RenderContext},
};

/// A texture you can draw the scene into, then draw on screen like any other texture
pub struct RenderTarget {
    fbo: Fbo,
    _depth: Texture, // only kept alive for the framebuffer
    /// What got drawn, for `draw_texture`. Stored bottom row first, like everything GL draws
    pub texture: TextureId,
    pub width: u32,
    pub height: u32,
}

/// What a render target's pixels hold
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TargetFormat {
    /// Regular 8-bit colors
    Color,
    /// 16-bit floats
    Hdr,
}

impl RenderContext {
    /// Make a `size` x `size` texture to draw into
    pub fn create_render_target(&self, size: u32) -> Result<RenderTarget, Error> {
        self.create_render_target_with(size, size, TargetFormat::Color)
    }

    pub fn create_render_target_with(
        &self,
        width: u32,
        height: u32,
        format: TargetFormat,
    ) -> Result<RenderTarget, Error> {
        let mut color = Texture::new();
        match format {
            TargetFormat::Color => {
                color.set_pixels(width, height, &vec![0; (width * height * 4) as usize]);
            }
            TargetFormat::Hdr => color.load_hdr(width, height),
        }

        let mut depth = Texture::new();
        depth.load_depth_buffer(width, height);
        let fbo = Fbo::new();
        fbo.attach_color_depth(&color, &depth)?;
        Ok(RenderTarget {
            fbo,
            _depth: depth,
            texture: self.add_texture(color, None),
            width,
            height,
        })
    }

    /// Clear `target` to `clear`, and send what `draw` draws there instead of the screen,
    /// from the current camera. Do shadow passes before this: they draw back to the screen when done
    pub fn render_to_target(&self, target: &RenderTarget, clear: Vec4, draw: impl FnOnce()) {
        let screen = self.screen_size();
        let size = I32Vec2::new(target.width as i32, target.height as i32);
        self.set_screen_size(size); // so the camera's aspect matches the target
        target.fbo.bind();
        opengl::set_viewport(size.x, size.y);
        opengl::clear(clear);

        draw();

        target.fbo.unbind();
        self.set_screen_size(screen);
        opengl::set_viewport(screen.x, screen.y);
    }
}
