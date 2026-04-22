use bitvec::prelude::*;
use rand::Rng;

/// Lookup table Conway : règles B3/S23
/// Index: alive * 9 + neighbor_count
const CONWAY_LUT: [bool; 18] = {
    let mut lut = [false; 18];
    // Cellule morte (alive=0) : naît si exactement 3 voisins
    lut[0 * 9 + 3] = true;
    // Cellule vivante (alive=1) : survit si 2 ou 3 voisins
    lut[1 * 9 + 2] = true;
    lut[1 * 9 + 3] = true;
    lut
};

/// Grille du Jeu de la Vie — représentation bitset, double-buffering
#[derive(Debug, Clone)]
pub struct Grid {
    pub width:  usize,
    pub height: usize,
    cells:      BitVec<u64, Lsb0>,
    buffer:     BitVec<u64, Lsb0>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        Grid {
            width,
            height,
            cells:  BitVec::repeat(false, size),
            buffer: BitVec::repeat(false, size),
        }
    }

    #[inline]
    fn idx(&self, x: i64, y: i64) -> usize {
        let x = x.rem_euclid(self.width  as i64) as usize;
        let y = y.rem_euclid(self.height as i64) as usize;
        y * self.width + x
    }

    #[inline]
    pub fn get(&self, x: i64, y: i64) -> bool {
        self.cells[self.idx(x, y)]
    }

    #[inline]
    pub fn set(&mut self, x: i64, y: i64, val: bool) {
        let i = self.idx(x, y);
        self.cells.set(i, val);
    }

    fn count_neighbors(&self, x: usize, y: usize) -> u8 {
        let xi = x as i64;
        let yi = y as i64;
        let mut n = 0u8;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 { continue; }
                if self.get(xi + dx, yi + dy) { n += 1; }
            }
        }
        n
    }

    /// Avance d'un pas selon les règles B3/S23
    pub fn step(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let n     = self.count_neighbors(x, y);
                let alive = self.get(x as i64, y as i64);
                let i     = y * self.width + x;
                self.buffer.set(i, CONWAY_LUT[alive as usize * 9 + n as usize]);
            }
        }
        std::mem::swap(&mut self.cells, &mut self.buffer);
    }

    /// Compte le nombre de cellules vivantes
    pub fn live_count(&self) -> usize {
        self.cells.count_ones()
    }

    /// Place un pattern sur la grille à la position (ox, oy)
    pub fn place_pattern(&mut self, pattern: &crate::pattern::Pattern, ox: usize, oy: usize) {
        for &(dx, dy) in &pattern.cells {
            self.set(ox as i64 + dx as i64, oy as i64 + dy as i64, true);
        }
    }

    /// Remplace le contenu de la grille par un état aléatoire
    pub fn randomize(&mut self, density: f64, rng: &mut impl Rng) {
        for i in 0..self.cells.len() {
            self.cells.set(i, rng.gen_bool(density));
        }
    }

    /// Efface toute la grille
    pub fn clear(&mut self) {
        self.cells.fill(false);
    }

    /// Export vers un buffer RGBA pour le rendu Canvas (WASM)
    pub fn to_rgba(&self, alive_color: [u8; 4], dead_color: [u8; 4]) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.width * self.height * 4);
        for alive in self.cells.iter() {
            let color = if *alive { alive_color } else { dead_color };
            buf.extend_from_slice(&color);
        }
        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_grid_is_stable() {
        let mut g = Grid::new(10, 10);
        g.step();
        assert_eq!(g.live_count(), 0);
    }

    #[test]
    fn test_block_is_stable() {
        let mut g = Grid::new(10, 10);
        // Block 2×2 au centre
        g.set(4, 4, true); g.set(5, 4, true);
        g.set(4, 5, true); g.set(5, 5, true);
        g.step();
        assert_eq!(g.live_count(), 4);
    }

    #[test]
    fn test_blinker_oscillates() {
        let mut g = Grid::new(10, 10);
        // Blinker horizontal
        g.set(4, 5, true); g.set(5, 5, true); g.set(6, 5, true);
        g.step();
        assert!(g.get(5, 4)); assert!(g.get(5, 5)); assert!(g.get(5, 6));
        assert!(!g.get(4, 5)); assert!(!g.get(6, 5));
    }
}
