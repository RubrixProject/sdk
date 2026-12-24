//! Finds units that are near a place, without looking at all of them.
use sdk::prelude::*;

const CELL: f32 = 5.0;

/// What a search needs of a unit. Units of the same cell lie next to each other in memory.
#[derive(Clone, Copy, Default)]
pub struct Near {
    pub x: f32,
    pub z: f32,
    pub row: u32,
    pub team: u8,
}

/// A square of cells, filled again in every tick.
#[derive(Default)]
pub struct Grid {
    half: f32,
    side: usize,
    /// Where each cell starts in `units`. One more entry than cells.
    start: Vec<u32>,
    units: Vec<Near>,
    cell_of: Vec<u32>,
}

impl Grid {
    fn axis(&self, v: f32) -> usize {
        // Turning a float into usize stops at the ends of the range, so this is always a cell.
        (((v + self.half) * (1.0 / CELL)) as usize).min(self.side - 1)
    }

    /// Sorts all units into cells of a field that reaches from `-half` to `half`.
    pub fn fill(&mut self, half: f32, pos: &[Vec3], team: &[u8]) {
        self.half = half;
        self.side = (2.0 * half / CELL) as usize + 1;
        self.start.clear();
        self.start.resize(self.side * self.side + 1, 0);
        // Count the units of each cell, one entry further, so that adding up gives the starts.
        self.cell_of.clear();
        for p in pos {
            let cell = self.axis(p.z) * self.side + self.axis(p.x);
            self.cell_of.push(cell as u32);
            self.start[cell + 1] += 1;
        }
        for i in 1..self.start.len() {
            self.start[i] += self.start[i - 1];
        }
        self.units.resize(pos.len(), Near::default());
        for (row, ((p, team), cell)) in pos.iter().zip(team).zip(&self.cell_of).enumerate() {
            let next = &mut self.start[*cell as usize];
            self.units[*next as usize] = Near { x: p.x, z: p.z, row: row as u32, team: *team };
            *next += 1;
        }
        // Filling moved every start to the start of the next cell. Move them back.
        self.start.rotate_right(1);
        self.start[0] = 0;
    }

    /// Calls `look` for all units in the cells around a place. Some are farther away than `reach`.
    #[inline]
    pub fn around(&self, x: f32, z: f32, reach: f32, mut look: impl FnMut(&Near)) {
        let (x0, x1) = (self.axis(x - reach), self.axis(x + reach));
        for z in self.axis(z - reach)..=self.axis(z + reach) {
            // Cells of one line follow each other, so one slice holds them all.
            let line = &self.start[z * self.side..];
            for unit in &self.units[line[x0] as usize..line[x1 + 1] as usize] {
                look(unit);
            }
        }
    }
}
