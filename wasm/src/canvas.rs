use web_sys::{CanvasRenderingContext2d, ImageData};
use wasm_bindgen::prelude::*;
use gol_core::Grid;

/// Rendu d'une grille GoL sur un <canvas> HTML5
pub struct CanvasRenderer {
    alive_color: [u8; 4],
    dead_color:  [u8; 4],
}

impl CanvasRenderer {
    pub fn new() -> Self {
        CanvasRenderer {
            alive_color: [34, 197, 94, 255],   // Vert émeraude
            dead_color:  [15, 23, 42, 255],     // Bleu nuit
        }
    }

    pub fn with_colors(mut self, alive: [u8; 4], dead: [u8; 4]) -> Self {
        self.alive_color = alive;
        self.dead_color  = dead;
        self
    }

    /// Dessine la grille sur le contexte Canvas
    pub fn draw(&self, grid: &Grid, ctx: &CanvasRenderingContext2d) -> Result<(), JsValue> {
        let rgba = grid.to_rgba(self.alive_color, self.dead_color);
        let image_data = ImageData::new_with_u8_clamped_array_and_sh(
            wasm_bindgen::Clamped(&rgba),
            grid.width  as u32,
            grid.height as u32,
        )?;
        ctx.put_image_data(&image_data, 0.0, 0.0)?;
        Ok(())
    }

    /// Dessine un individu mis en surbrillance (teinte dorée)
    pub fn highlight_individual(
        &self,
        grid:    &Grid,
        ctx:     &CanvasRenderingContext2d,
        hx:      usize,
        hy:      usize,
        hw:      usize,
        hh:      usize,
    ) -> Result<(), JsValue> {
        self.draw(grid, ctx)?;
        // Overlay rectangle doré autour de la région de l'individu
        ctx.set_stroke_style_str("#f59e0b");
        ctx.set_line_width(2.0);
        ctx.stroke_rect(hx as f64, hy as f64, hw as f64, hh as f64);
        Ok(())
    }
}

impl Default for CanvasRenderer {
    fn default() -> Self { Self::new() }
}
