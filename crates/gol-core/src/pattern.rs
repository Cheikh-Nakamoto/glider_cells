use serde::{Deserialize, Serialize};
use std::fmt;

/// Représente un pattern cellulaire sous forme de liste de coordonnées relatives
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pattern {
    pub cells: Vec<(i32, i32)>,
    pub name:  Option<String>,
}

impl Pattern {
    pub fn new(cells: Vec<(i32, i32)>) -> Self {
        Pattern { cells, name: None }
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Dimensions englobantes (width, height)
    pub fn bounding_box(&self) -> (u32, u32) {
        if self.cells.is_empty() { return (0, 0); }
        let min_x = self.cells.iter().map(|&(x, _)| x).min().unwrap();
        let max_x = self.cells.iter().map(|&(x, _)| x).max().unwrap();
        let min_y = self.cells.iter().map(|&(_, y)| y).min().unwrap();
        let max_y = self.cells.iter().map(|&(_, y)| y).max().unwrap();
        ((max_x - min_x + 1) as u32, (max_y - min_y + 1) as u32)
    }

    /// Nombre de cellules vivantes
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// Normalise les coordonnées pour que le coin supérieur gauche soit (0,0)
    pub fn normalize(&self) -> Pattern {
        if self.cells.is_empty() { return self.clone(); }
        let min_x = self.cells.iter().map(|&(x, _)| x).min().unwrap();
        let min_y = self.cells.iter().map(|&(_, y)| y).min().unwrap();
        Pattern {
            cells: self.cells.iter().map(|&(x, y)| (x - min_x, y - min_y)).collect(),
            name:  self.name.clone(),
        }
    }

    /// Parse un format RLE simple (LifeWiki compatible)
    /// Format: nb 'b'/'o', '$' = nouvelle ligne
    pub fn from_rle(rle: &str) -> Result<Pattern, String> {
        let mut cells = Vec::new();
        let mut x = 0i32;
        let mut y = 0i32;
        let mut count_str = String::new();

        for ch in rle.chars() {
            match ch {
                '0'..='9' => count_str.push(ch),
                'b' => {
                    let n: i32 = if count_str.is_empty() { 1 } else { count_str.parse().unwrap_or(1) };
                    x += n;
                    count_str.clear();
                }
                'o' => {
                    let n: i32 = if count_str.is_empty() { 1 } else { count_str.parse().unwrap_or(1) };
                    for i in 0..n { cells.push((x + i, y)); }
                    x += n;
                    count_str.clear();
                }
                '$' => {
                    let n: i32 = if count_str.is_empty() { 1 } else { count_str.parse().unwrap_or(1) };
                    y += n;
                    x = 0;
                    count_str.clear();
                }
                '!' => break,
                '\n' | '\r' | ' ' => {}
                _ => return Err(format!("Caractère RLE inconnu: {ch}")),
            }
        }
        Ok(Pattern { cells, name: None })
    }

    /// Export vers RLE
    pub fn to_rle(&self) -> String {
        if self.cells.is_empty() { return "!".to_string(); }
        let normalized = self.normalize();
        let (w, h) = normalized.bounding_box();
        let mut grid = vec![vec![false; w as usize]; h as usize];
        for &(x, y) in &normalized.cells {
            if (x as u32) < w && (y as u32) < h {
                grid[y as usize][x as usize] = true;
            }
        }
        let mut rle = String::new();
        for (row_idx, row) in grid.iter().enumerate() {
            if row_idx > 0 { rle.push('$'); }
            let mut count = 0;
            let mut last = false;
            for &cell in row {
                if cell == last { count += 1; }
                else {
                    if count > 0 {
                        if count > 1 { rle.push_str(&count.to_string()); }
                        rle.push(if last { 'o' } else { 'b' });
                    }
                    last = cell;
                    count = 1;
                }
            }
            if last && count > 0 {
                if count > 1 { rle.push_str(&count.to_string()); }
                rle.push('o');
            }
        }
        rle.push('!');
        rle
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_rle())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_glider_rle_roundtrip() {
        let glider_rle = "bob$2bo$3o!";
        let p = Pattern::from_rle(glider_rle).unwrap();
        assert_eq!(p.cell_count(), 5);
    }

    #[test]
    fn test_bounding_box() {
        let p = Pattern::new(vec![(0,0),(1,0),(2,0)]);
        assert_eq!(p.bounding_box(), (3, 1));
    }
}
