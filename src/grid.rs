use std::cell::RefCell;
use std::cmp;

use crate::display::Color;
use crate::display::bake_color;
use crate::dungeon::COL_COUNT_IDX;
// use crate::jog::i16;
// use crate::jog::display::dungeon::COL_COUNT_IDX;
// use crate::jog::display::DROWS;
use crate::dungeon::NEIGHBOR_DIR_UNIT_VECTORS;
use crate::dungeon::ROW_COUNT_IDX;
use crate::dungeon::coords_in_map;
use crate::dungeon::{self};
// use crate::jog::dungeon::coords_in_map;
use crate::math::RandGen;

// const DROWS: usize = dungeon::ROW_COUNT as usize;
// const dungeon::COL_COUNT_IDX: usize = dungeon::COL_COUNT as usize;

pub trait GridPos {
    fn x(&self) -> i16;
    fn y(&self) -> i16;
    fn x_idx(&self) -> usize;
    fn y_idx(&self) -> usize;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BlobParameters {
    pub min_x: i16,
    pub min_y: i16,
    pub width: i16,
    pub height: i16
}

pub type IntGridData = [[i16; dungeon::ROW_COUNT_IDX]; dungeon::COL_COUNT_IDX];

#[derive(Clone)]
pub struct IntGrid {
    array: Box<RefCell<IntGridData>>
}

impl Default for IntGrid {
    fn default() -> Self {
        Self { array: Box::new(RefCell::new([[0; dungeon::ROW_COUNT_IDX]; dungeon::COL_COUNT_IDX])) }
    }
}

impl IntGrid {
    pub fn new() -> Self {
        Self { array: Box::new(RefCell::new([[0; dungeon::ROW_COUNT_IDX]; dungeon::COL_COUNT_IDX])) }
    }

    pub fn clear(&self) -> IntGridData {
        self.array
            .replace([[0; dungeon::ROW_COUNT_IDX]; dungeon::COL_COUNT_IDX])
    }

    pub fn copy_to(&self, dest: &mut IntGridData) {
        for r in 0..dungeon::COL_COUNT_IDX {
            for c in 0..dungeon::ROW_COUNT_IDX {
                dest[r][c] = self.array.borrow()[r][c];
            }
        }
    }

    pub fn fill(&self, fill_value: i16) {
        for r in 0..dungeon::COL_COUNT_IDX {
            for c in 0..dungeon::ROW_COUNT_IDX {
                self.array.borrow_mut()[r][c] = fill_value;
            }
        }
    }

    pub fn set_value_at(&self, col: usize, row: usize, val: i16) -> i16 {
        let mut raw = self.array.borrow_mut();
        let result = raw[col][row];
        raw[col][row] = val;
        return result;
    }

    pub fn value_at(&self, col: usize, row: usize) -> i16 {
        let raw = self.array.borrow();
        return raw[col][row];
    }

    pub fn set_value_at_pos(&self, pos: &impl GridPos, val: i16) -> i16 {
        self.set_value_at(pos.x_idx(), pos.y_idx(), val)
    }

    pub fn value_at_pos(&self, pos: &impl GridPos) -> i16 {
        self.value_at(pos.x_idx(), pos.y_idx())
    }

    pub fn find_and_replace(&self, find_min_val: i16, find_max_val: i16, replacement_val: i16) {
        let mut raw = self.array.borrow_mut();

        for c in 0..dungeon::COL_COUNT_IDX {
            for r in 0..dungeon::ROW_COUNT_IDX {
                if raw[c][r] >= find_min_val && raw[c][r] <= find_max_val {
                    raw[c][r] = replacement_val;
                }
            }
        }
    }

    pub fn count_valid_values(&self, valid_value: i16) -> usize {
        let mut count: usize = 0;
        let raw = self.array.borrow();

        for c in 0..dungeon::COL_COUNT_IDX {
            for r in 0..dungeon::ROW_COUNT_IDX {
                if raw[c][r] == valid_value {
                    count += 1;
                }
            }
        }

        return count;
    }

    pub fn find_min_positive_value(&self) -> i16 {
        let mut min_pos_val: i16 = 0;

        let raw = self.array.borrow();
        for c in 0..dungeon::COL_COUNT_IDX {
            for r in 0..dungeon::ROW_COUNT_IDX {
                if raw[c][r] > 0 && (min_pos_val == 0 || raw[c][r] < min_pos_val) {
                    min_pos_val = raw[c][r];
                }
            }
        }

        return min_pos_val;
    }

    pub fn get_rand_coords(&self, valid_value: i16) -> Option<(usize, usize)> {
        let valid_val_count = self.count_valid_values(valid_value);
        if valid_val_count <= 0 {
            return None;
        }

        let mut x: usize = 0;
        let mut y: usize = 0;
        let mut rng = RandGen::from_seed(None);
        let mut index = rng.rand_range(0, (valid_val_count - 1) as u64);
        let raw = self.array.borrow();

        let mut c = 0;
        while c < dungeon::COL_COUNT_IDX && index >= 0 {
            let mut r = 0;
            while r < dungeon::ROW_COUNT_IDX && index >= 0 {
                if raw[c][r] == valid_value {
                    if index == 0 {
                        x = c;
                        y = r;
                    }
                    index -= 1;
                }

                r += 1;
            }
            c += 1;
        }

        return Some((x, y));
    }

    pub fn get_rand_coords_with_min_positive_value(&self, deterministic: bool) -> Option<(usize, usize)> {
        let tgt_val = self.find_min_positive_value();

        if tgt_val == 0 {
            return None;
        }

        let val_count = self.count_valid_values(tgt_val);

        let mut index = if deterministic {
            (val_count / 2) as u64
        } else {
            let mut rng = RandGen::from_seed(None);
            rng.rand_range(0, (val_count - 1) as u64)
        };

        let raw = self.array.borrow();

        let mut c = 0;
        while c < dungeon::COL_COUNT_IDX && index >= 0 {
            let mut r = 0;
            while r < dungeon::ROW_COUNT_IDX && index >= 0 {
                if raw[c][r] == tgt_val {
                    if index == 0 {
                        return Some((c, r));
                    }
                    index -= 1;
                }
                r += 1;
            }
            c += 1;
        }

        return None;
    }

    pub fn flood_fill_at_pos(&self,
                             pos: &impl GridPos,
                             eligible_min_val: i16,
                             eligible_max_val: i16,
                             fill_value: i16)
                             -> usize {
        self.flood_fill_at(pos.x_idx(), pos.y_idx(), eligible_min_val, eligible_max_val, fill_value)
    }

    pub fn flood_fill_at(&self,
                         x: usize,
                         y: usize,
                         eligible_min_val: i16,
                         eligible_max_val: i16,
                         fill_value: i16)
                         -> usize {
        let mut fill_count: usize = 1;

        self.set_value_at(x, y, fill_value);

        for dir in 0..4 {
            let new_x = (x as i16 + NEIGHBOR_DIR_UNIT_VECTORS[dir][0]) as usize;
            let new_y = (y as i16 + NEIGHBOR_DIR_UNIT_VECTORS[dir][1]) as usize;

            if coords_in_map(new_x as i16, new_y as i16)
               && self.value_at(new_x, new_y) >= eligible_min_val
               && self.value_at(new_x, new_y) <= eligible_max_val
            {
                fill_count += self.flood_fill_at(new_x, new_y, eligible_min_val, eligible_max_val, fill_value);
            }
        }

        return fill_count;
    }

    pub fn set_values_in_rect_pattern_at_pos(&self, pos: &impl GridPos, width: usize, height: usize, value: i16) {
        self.set_values_in_rect_pattern_at(pos.x_idx(), pos.y_idx(), width, height, value)
    }

    pub fn set_values_in_rect_pattern_at(&self, x: usize, y: usize, width: usize, height: usize, value: i16) {
        let mut c = x;

        while c < x + width {
            let mut r = y;

            while r < y + height {
                self.set_value_at(c, r, value);
                r += 1;
            }

            c += 1;
        }
    }

    pub fn set_values_in_circle_pattern_at_pos(&self, pos: &impl GridPos, radius: usize, value: i16) {
        self.set_values_in_circle_pattern_at(pos.x_idx(), pos.y_idx(), radius, value)
    }

    pub fn set_values_in_circle_pattern_at(&self, x: usize, y: usize, radius: usize, value: i16) {
        let mut c = cmp::max(0, x - radius - 1);
        while c < cmp::max(dungeon::COL_COUNT_IDX, x + radius) {
            let mut r = cmp::max(0, y - radius - 1);

            while r < cmp::max(dungeon::ROW_COUNT_IDX, y + radius) {
                self.set_value_at(c, r, value);
                r += 1;
            }

            c += 1;
        }
    }

    pub fn highlight(&mut self, color: Option<&Color>, mut intensity: i16) {
        let mut c = color.unwrap_or(&Color::YELLOW).clone();
        bake_color(&mut c);
        if intensity <= 0 {
            intensity = 75;
        }

        for i in 0..COL_COUNT_IDX {
            for j in 0..ROW_COUNT_IDX {
                // self.array.borrow()[i][j]
            }
        }
    }

    pub fn empty_at(&self, x: usize, y: usize) -> bool {
        let array = self.array.borrow();
        array[x][y] <= 0
    }

    pub fn empty_at_pos(&self, pos: &impl GridPos) -> bool {
        self.empty_at(pos.x_idx(), pos.y_idx())
    }

    pub fn not_empty_at(&self, x: usize, y: usize) -> bool {
        !self.empty_at(x, y)
    }

    pub fn not_empty_at_pos(&self, pos: &impl GridPos) -> bool {
        self.not_empty_at(pos.x_idx(), pos.y_idx())
    }

    pub fn set_values_in_cell_automata_blob_pattern(&self, round_count: i16) -> BlobParameters {
        BlobParameters::default()
    }
}
