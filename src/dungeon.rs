use std::array;
// use std::array::from_fn;
use std::cmp::max;
use std::cmp::min;
use std::collections::HashMap;
use std::sync::LazyLock;

use bitflags::bitflags;
use num::FromPrimitive;
use num_derive::FromPrimitive;
use rand::seq::SliceRandom;
use strum::EnumCount;
use strum::EnumIter;
use strum::EnumString;

use crate::bit;
use crate::display;
use crate::display::CellDisplayBuffer;
use crate::display::Color;
use crate::display::ColorComponents;
use crate::display::DisplayGlyph;
use crate::display::LightType;
use crate::display::color_over_entire_dungeon;
use crate::display::coords_in_window;
use crate::display::draw_char_with_color;
use crate::display::map_to_window;
use crate::engine::Engine;
use crate::engine::RuntimeFlags;
use crate::engine::with_engine;
use crate::grid::GridPos;
use crate::grid::IntGrid;
use crate::item::ItemCategory;
use crate::item::ItemKind;
use crate::math;
use crate::math::RandGen;
use crate::math::clamp;
use crate::tile_blueprint;
use crate::utils;

pub const COL_COUNT: i16 = display::DISPLAY_COL_COUNT - display::STAT_BAR_WIDTH - 1;
pub const ROW_COUNT: i16 = display::DISPLAY_ROW_COUNT - display::MESSAGE_LINES - 2;
pub const COL_COUNT_IDX: usize = COL_COUNT as usize;
pub const ROW_COUNT_IDX: usize = ROW_COUNT as usize;
pub const CAVERN_MIN_WIDTH: i16 = 50;
pub const CAVERN_MIN_HEIGHT: i16 = 20;

pub fn coords_in_map(x: i16, y: i16) -> bool {
    x < COL_COUNT && y < ROW_COUNT
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, EnumCount, EnumIter, Default, FromPrimitive)]
#[repr(i8)]
pub enum Direction {
    #[default]
    None = -1,
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
    UpLeft = 4,
    DownLeft = 5,
    UpRight = 6,
    DownRight = 7
}

impl Direction {
    pub fn make_cardinal_list() -> [Direction; 4] {
        [Direction::Up, Direction::Down, Direction::Left, Direction::Right]
    }

    pub fn make_ordinal_list() -> [Direction; 4] {
        [Direction::UpLeft,
         Direction::DownLeft,
         Direction::UpRight,
         Direction::DownRight]
    }

    pub fn is_none(&self) -> bool {
        self == &Direction::None
    }

    pub fn opposite(&self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            Direction::UpLeft => Direction::DownRight,
            Direction::DownLeft => Direction::UpRight,
            Direction::UpRight => Direction::DownLeft,
            Direction::DownRight => Direction::UpLeft,
            _ => Direction::None
        }
    }

    pub fn from_int(integer: i64) -> Option<Self> {
        Some(match integer {
                 -1 => Direction::None,
                 0 => Direction::Up,
                 1 => Direction::Down,
                 2 => Direction::Left,
                 3 => Direction::Right,
                 4 => Direction::UpLeft,
                 5 => Direction::DownLeft,
                 6 => Direction::UpRight,
                 7 => Direction::DownRight,
                 _ => return None
             })
    }

    pub fn as_idx(&self) -> Option<usize> {
        if self.is_none() { None } else { Some(*self as usize) }
    }

    pub fn as_idx_unchecked(&self) -> usize {
        *self as usize
    }
}

pub const NEIGHBOR_DIR_UNIT_VECTORS: [[i16; 2]; 8] =
    [[0, -1], [0, 1], [-1, 0], [1, 0], [-1, -1], [-1, 1], [1, -1], [1, 1]];

// CLOCKWISE ROTATION
pub const CARDINAL_DIR_UNIT_VECTORS: [[i16; 2]; 8] =
    [[0, 1], [1, 1], [1, 0], [1, -1], [0, -1], [-1, -1], [-1, 0], [-1, 1]];

#[derive(Debug, Clone, Copy, Default)]
struct Blob {
    pub top_min_x: i16,
    pub top_min_y: i16,
    pub width: i16,
    pub height: i16
}

impl Blob {
    pub fn zero(&mut self) {
        self.top_min_x = 0;
        self.top_min_y = 0;
        self.width = 0;
        self.height = 0;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Hash, Default)]
pub struct MachineId(i16);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Hash, Default, EnumCount)]
#[repr(u8)]
enum RoomType {
    #[default]
    Cross,
    SmallSymmetrical,
    Small,
    Circular,
    Chunky,
    Cave,
    LargeCavern,
    Entryway
}

impl RoomType {
    pub fn from_index(idx: usize) -> Option<RoomType> {
        Some(match idx {
                 0 => RoomType::Cross,
                 1 => RoomType::SmallSymmetrical,
                 2 => RoomType::Small,
                 3 => RoomType::Circular,
                 4 => RoomType::Chunky,
                 5 => RoomType::Cave,
                 6 => RoomType::LargeCavern,
                 7 => RoomType::Entryway,
                 _ => return None
             })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Hash, Default, EnumCount)]
#[repr(u8)]
enum DungeonProfileTypes {
    #[default]
    Basic,
    BasicFirstRoom,
    GoblinWarren,
    SentinelSanctuary
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Hash, Default)]
struct DungeonProfile {
    room_freq: [i16; RoomType::COUNT],
    corridor_chance: i16
}

pub struct Architect {
    rng: RandGen,
    blob: Blob,
    map: Map
}

impl Architect {
    const HORIZONTAL_CORRIDOR_MAX_LEN: i16 = 15;
    const HORIZONTAL_CORRIDOR_MIN_LEN: i16 = 5;

    const VERTICAL_CORRIDOR_MAX_LEN: i16 = 9;
    const VERTICAL_CORRIDOR_MIN_LEN: i16 = 2;

    const PROFILE_CATALOG: [DungeonProfile; DungeonProfileTypes::COUNT] =
        [DungeonProfile { room_freq: [2, 1, 1, 1, 7, 1, 0, 0],
                          corridor_chance: 10 },
         DungeonProfile { room_freq: [10, 0, 0, 3, 7, 10, 10, 0],
                          corridor_chance: 0 },
         DungeonProfile { room_freq: [0, 0, 1, 0, 0, 0, 0, 0],
                          corridor_chance: 0 },
         DungeonProfile { room_freq: [0, 5, 0, 1, 0, 0, 0, 0],
                          corridor_chance: 0 }];

    pub fn new(rng_seed: Option<u64>) -> Self {
        Self { rng: RandGen::from_seed(rng_seed),
               blob: Blob::default(),
               map: Map::new() }
    }

    pub fn make_dungeon(&mut self) {
        // with_engine(|engine| engine = 0;)
        //
        self.blob.zero();
        self.clear_map();

        let mut grid = IntGrid::new();
        #[cfg(debug_assertions)]
        println!("begin make_dungeon");

        self.rough_out_dungeon(&mut grid);
    }

    fn rough_out_dungeon(&mut self, grid: &mut IntGrid) {
        let mut profile = Self::PROFILE_CATALOG[DungeonProfileTypes::Basic as usize].clone();
        self.adjust_profile_for_depth(&mut profile);

        let mut first_room_profile = Self::PROFILE_CATALOG[DungeonProfileTypes::BasicFirstRoom as usize].clone();
        self.adjust_first_room_profile_for_depth(&mut first_room_profile);

        self.design_room(grid, false, &mut None, first_room_profile.room_freq);

        if Engine::runtime_flag_set(RuntimeFlags::InspectLevelGen) {
            color_over_entire_dungeon(&Color::DARK_GRAY);
            grid.highlight(Some(&Color::WHITE), 100);
        }

        self.attach_rooms(grid, &mut profile, 35, 35)
    }

    fn attach_rooms(&mut self,
                    grid: &mut IntGrid,
                    profile: &mut DungeonProfile,
                    max_attempts: i16,
                    max_room_count: i16) {
        // let mut coords =  [i16; COL_COUNT_IDX * ROW_COUNT_IDX];
        let mut coords: [i16; COL_COUNT_IDX * ROW_COUNT_IDX] = std::array::from_fn(|i| i as i16);

        for i in (1..coords.len()).rev() {
            coords.swap(i, self.rng.rand_range(0, (i + 1) as u64) as usize);
        }

        let mut room_map = IntGrid::new();

        let mut rooms_built = 0;
        let mut rooms_attempted = 0;
        let mut door_sites = [MapPos::default(); 4];

        while rooms_built < max_room_count && rooms_attempted < max_attempts {
            room_map.fill(0);

            let attach_hallway =
                rooms_attempted <= max_attempts - 5 && self.rng.test_rand_percent(profile.corridor_chance as u64);

            let mut doors = Some(door_sites);

            self.design_room(&mut room_map, attach_hallway, &mut doors, profile.room_freq.clone());

            door_sites = doors.unwrap();

            if Engine::runtime_flag_set(RuntimeFlags::InspectLevelGen) {
                color_over_entire_dungeon(&Color::DARK_GRAY);
                room_map.highlight(Some(&Color::BLUE), 100);

                // if let Some(ds) = door_sites {
                if door_sites[0].x != -1 {
                    draw_char_with_color('^' as u16, map_to_window(&door_sites[0]), &Color::BLACK, &Color::GREEN);
                }
                if door_sites[1].x != -1 {
                    draw_char_with_color('^' as u16, map_to_window(&door_sites[1]), &Color::BLACK, &Color::GREEN);
                }
                if door_sites[2].x != -1 {
                    draw_char_with_color('^' as u16, map_to_window(&door_sites[2]), &Color::BLACK, &Color::GREEN);
                }
                if door_sites[3].x != -1 {
                    draw_char_with_color('^' as u16, map_to_window(&door_sites[3]), &Color::BLACK, &Color::GREEN);
                }
                // }
            }

            // slide the room around randomly until it lines up with a wall
            'fit_align_loop: for i in 0..ROW_COUNT_IDX * COL_COUNT_IDX {
                let pos = MapPos::new(coords[i] / ROW_COUNT, coords[i] % ROW_COUNT);
                let dir = Self::direction_of_door_site(grid, pos);
                let opposite_dir = dir.opposite();

                if dir != Direction::None
                   && door_sites[opposite_dir as usize].x != -1
                   && Self::room_fits_at(grid,
                                         &room_map,
                                         pos.x - door_sites[opposite_dir as usize].x,
                                         pos.y - door_sites[opposite_dir as usize].y)
                {
                    if Engine::runtime_flag_set(RuntimeFlags::InspectLevelGen) {
                        color_over_entire_dungeon(&Color::DARK_GRAY);
                        grid.highlight(Some(&Color::WHITE), 100);
                    }

                    Self::insert_room_at(grid,
                                         &room_map,
                                         pos.x - door_sites[opposite_dir as usize].x,
                                         pos.y - door_sites[opposite_dir as usize].y,
                                         door_sites[opposite_dir as usize].x,
                                         door_sites[opposite_dir as usize].y);

                    grid.set_value_at(pos.x_idx(), pos.y_idx(), 2);

                    if Engine::runtime_flag_set(RuntimeFlags::InspectLevelGen) {
                        grid.highlight(Some(&Color::GREEN), 50);
                    }

                    rooms_built += 1;
                    break 'fit_align_loop;
                }
            }

            rooms_attempted += 1;
        }
    }

    fn insert_room_at(grid: &mut IntGrid,
                      room_map: &IntGrid,
                      room_to_dungeon_x: i16,
                      room_to_dungeon_y: i16,
                      x_room: i16,
                      y_room: i16) {
        assert!(coords_in_map(x_room + room_to_dungeon_x, y_room + room_to_dungeon_y));

        grid.set_value_at_pos(&MapPos::new(x_room + room_to_dungeon_x, y_room + room_to_dungeon_y), 1);

        for dir_idx in 0..4 {
            let new_x = x_room + NEIGHBOR_DIR_UNIT_VECTORS[dir_idx][0];
            let new_y = y_room + NEIGHBOR_DIR_UNIT_VECTORS[dir_idx][1];

            if coords_in_map(new_x, new_y)
               && room_map.empty_at_pos(&MapPos::new(new_x, new_y))
               && coords_in_map(new_x + room_to_dungeon_x, new_y + room_to_dungeon_y)
               && grid.empty_at_pos(&MapPos::new(new_x + room_to_dungeon_x, new_y + room_to_dungeon_y))
            {
                Self::insert_room_at(grid, room_map, room_to_dungeon_x, room_to_dungeon_y, new_x, new_y);
            }
        }
    }

    fn room_fits_at(grid: &IntGrid, room_map: &IntGrid, room_to_dungeon_x: i16, room_to_dungeon_y: i16) -> bool {
        true
    }

    fn direction_of_door_site(grid: &IntGrid, pos: MapPos) -> Direction {
        if grid.value_at_pos(&pos) >= 1 {
            Direction::None
        } else {
            let mut solution_dir = Direction::None;

            for int_dir in 0..4 {
                let new_pos = MapPos::new(pos.x + NEIGHBOR_DIR_UNIT_VECTORS[int_dir][0],
                                          pos.y + NEIGHBOR_DIR_UNIT_VECTORS[int_dir][1]);

                let opp_pos = MapPos::new(pos.x - NEIGHBOR_DIR_UNIT_VECTORS[int_dir][0],
                                          pos.y - NEIGHBOR_DIR_UNIT_VECTORS[int_dir][1]);

                if coords_in_map(opp_pos.x, opp_pos.y)
                   && coords_in_map(new_pos.x, new_pos.y)
                   && grid.value_at_pos(&opp_pos) == 1
                {
                    if solution_dir != Direction::None {
                        return Direction::None;
                    }

                    solution_dir = Direction::from_usize(int_dir).unwrap_or(Direction::None);
                }
            }

            solution_dir
        }
    }

    fn set_rand_door_sites(&mut self, room_map: &mut IntGrid, door_sites: &mut Option<[MapPos; 4]>) {
        let grid = room_map.clone();

        for x in 0..COL_COUNT_IDX {
            for y in 0..ROW_COUNT_IDX {
                if grid.empty_at(x, y) {
                    let dir: Direction = Self::direction_of_door_site(room_map, MapPos::new(x as i16, y as i16));
                    if !dir.is_none() {
                        let dir_idx = dir.as_idx_unchecked();
                        let mut new_x = x as i16 + NEIGHBOR_DIR_UNIT_VECTORS[dir_idx][0];
                        let mut new_y = y as i16 + NEIGHBOR_DIR_UNIT_VECTORS[dir_idx][1];

                        let mut failed_to_set_site = false;

                        let mut i = 0;
                        while i < 10 && coords_in_map(new_x, new_y) && !failed_to_set_site {
                            if !grid.empty_at(new_x as usize, new_y as usize) {
                                failed_to_set_site = true;
                            }

                            new_x += NEIGHBOR_DIR_UNIT_VECTORS[dir_idx][0];
                            new_y += NEIGHBOR_DIR_UNIT_VECTORS[dir_idx][1];

                            i += 1;
                        }

                        if !failed_to_set_site {
                            grid.set_value_at(x, y, (dir_idx + 2) as i16);
                        }
                    }
                }
            }
        }
    }

    fn get_descent_ratio() -> i16 {
        let cur_lvl = with_engine(|engine| engine.player.borrow().cur_lvl);
        let exit_portal_lvl = with_engine(|engine| engine.gameplay.exit_portal_level) as i16;

        math::clamp((100 * (cur_lvl - 1) / (exit_portal_lvl - 1)) as u64, 0, 100) as i16
    }

    fn adjust_profile_for_depth(&mut self, profile: &mut DungeonProfile) {
        let descent_ratio = Self::get_descent_ratio();
        profile.room_freq[0] += 20 * (100 - descent_ratio) / 100;
        profile.room_freq[1] += 10 * (100 - descent_ratio) / 100;
        profile.room_freq[3] += 7 * (100 - descent_ratio) / 100;
        profile.room_freq[5] += 20 * (100 - descent_ratio) / 100;

        profile.corridor_chance += 80 * (100 - descent_ratio) / 100;
    }

    fn adjust_first_room_profile_for_depth(&mut self, profile: &mut DungeonProfile) {
        let descent_ratio = Self::get_descent_ratio();
        let cur_lvl = Engine::get_current_lvl();
        if cur_lvl == 1 {
            for i in 0..RoomType::COUNT {
                profile.room_freq[i as usize] = 0;
            }
            profile.room_freq[7] = 1;
        } else {
            profile.room_freq[6] += 50 * descent_ratio / 100;
        }
    }

    fn design_room(&mut self,
                   grid: &mut IntGrid,
                   attach_hallway: bool,
                   door_sites: &mut Option<[MapPos; 4]>,
                   room_freqs: [i16; RoomType::COUNT]) {
        let mut sum: i16 = 0;
        let mut rt: Option<RoomType> = None;

        for i in 0..RoomType::COUNT {
            sum += room_freqs[i];
        }

        let mut rand_idx = self.rng.rand_range_short(0, sum - 1);

        for i in 0..RoomType::COUNT {
            if rand_idx < room_freqs[i] {
                rt = RoomType::from_index(i);
                break;
            } else {
                rand_idx -= room_freqs[i];
            }
        }

        match rt {
            Some(rt) => {
                match rt {
                    RoomType::Cross => self.design_cross_room(grid),
                    RoomType::SmallSymmetrical => self.design_symmetrical_cross_room(grid),
                    RoomType::Small => self.design_small_room(grid),
                    RoomType::Circular => self.design_circular_room(grid),
                    RoomType::Chunky => self.design_chunky_room(grid),
                    RoomType::Cave => {
                        match self.rng.rand_range_short(0, 2) {
                            0 => self.design_cavern(grid, 3, 12, 4, 8),              // small cave
                            1 => self.design_cavern(grid, 3, 12, 15, ROW_COUNT - 2), // N->S long cave
                            2 => self.design_cavern(grid, 20, ROW_COUNT - 2, 4, 8),  // E -> W long
                            // cave
                            _ => {
                                #[cfg(debug_assertions)]
                                println!("we should never have gotten here. it shouuld be impossible.");
                            }
                        }
                    }
                    RoomType::LargeCavern => {
                        self.design_cavern(grid, CAVERN_MIN_WIDTH, COL_COUNT - 2, CAVERN_MIN_HEIGHT, ROW_COUNT - 2)
                    }
                    RoomType::Entryway => self.design_entryway(grid)
                }
            }
            None => {
                println!("we never get here.");
                // do nothing
            }
        }

        if door_sites.is_some() {
            self.set_rand_door_sites(grid, door_sites);
            if attach_hallway {
                let mut dir = self.rng.rand_range(0, 3) as usize;
                let mut i = 0;

                while let Some(sites) = door_sites
                      && sites[dir].x == -1
                      && i < 3
                {
                    dir = (dir + 1) % 4;
                    i += 1;
                }

                self.attach_hallway_to(grid, door_sites);
            }
        }
    }

    fn attach_hallway_to(&mut self, grid: &mut IntGrid, door_sites: &mut Option<[MapPos; 4]>) -> bool {
        assert!(door_sites.is_some(), "empty door sites provided to ");
        let Some(openings) = door_sites else {
            println!("empty list of door sites provided to dungeon::Architect::attach_hallway_to");
            return false;
        };

        // if let Some(door_pos) = door_sites;
        // cardinal directions
        let mut dirs = Direction::make_cardinal_list();
        utils::shuffle_list(&mut dirs, 4, &mut self.rng);

        let mut attach_dir = Direction::None;
        for dir_idx in 0..4 {
            attach_dir = dirs[dir_idx];

            if openings[dir_idx].x != -1
               && openings[dir_idx].y != -1
               && coords_in_map(openings[dir_idx].x()
                                + NEIGHBOR_DIR_UNIT_VECTORS[dir_idx][0] * Self::HORIZONTAL_CORRIDOR_MAX_LEN,
                                openings[dir_idx].y()
                                + NEIGHBOR_DIR_UNIT_VECTORS[dir_idx][1] * Self::VERTICAL_CORRIDOR_MAX_LEN)
            {
                break;
            }
        }

        if attach_dir.is_none() {
            // there are no valid directions for this hallway
            return false;
        }

        let hall_length = if attach_dir == Direction::Up || attach_dir == Direction::Down {
            self.rng
                .rand_range_short(Self::VERTICAL_CORRIDOR_MIN_LEN, Self::VERTICAL_CORRIDOR_MAX_LEN)
        } else {
            self.rng
                .rand_range_short(Self::HORIZONTAL_CORRIDOR_MIN_LEN, Self::HORIZONTAL_CORRIDOR_MAX_LEN)
        };

        let attach_dir_idx = attach_dir.as_idx_unchecked();

        let mut x = openings[attach_dir_idx].x();
        let mut y = openings[attach_dir_idx].y();

        for i in 0..hall_length {
            if coords_in_map(x, y) {
                grid.set_value_at_pos(&openings[attach_dir_idx], 1);
            }

            x += NEIGHBOR_DIR_UNIT_VECTORS[attach_dir_idx][0];
            y += NEIGHBOR_DIR_UNIT_VECTORS[attach_dir_idx][1];
        }

        x = clamp(x - NEIGHBOR_DIR_UNIT_VECTORS[attach_dir_idx][0], 0, COL_COUNT - 1);

        y = clamp(y - NEIGHBOR_DIR_UNIT_VECTORS[attach_dir_idx][1], 0, ROW_COUNT - 1);

        let allow_oblique_hall_exit = self.rng.test_rand_percent(15);

        let mut result = false;
        for dir2_idx in 0..4 {
            let new_x = x + NEIGHBOR_DIR_UNIT_VECTORS[dir2_idx][0];
            let new_y = y + NEIGHBOR_DIR_UNIT_VECTORS[dir2_idx][1];

            openings[dir2_idx] = if (dir2_idx != attach_dir_idx && !allow_oblique_hall_exit)
                                    || !coords_in_map(new_x, new_y)
                                    || grid.empty_at(new_x as usize, new_y as usize)
            {
                MapPos::INVALID
            } else {
                result = true;
                MapPos::new(new_x, new_y)
            };
        }

        result
    }

    fn design_cross_room(&mut self, grid: &mut IntGrid) {
        grid.fill(0);

        let width = self.rng.rand_range_short(3, 12);
        let x = self.rng.rand_range_short(max(0, COL_COUNT / 2 - (width - 1)) as i16,
                                          min(COL_COUNT, COL_COUNT / 2) as i16);
        let width2 = self.rng.rand_range_short(4, 20);
        let x2 =
            (x + (width / 2) + self.rng.rand_range_short(0, 2) + self.rng.rand_range_short(0, 2) - 3) - (width2 / 2);

        let height = self.rng.rand_range_short(3, 7);
        let y = ROW_COUNT / 2 - height;

        let height2 = self.rng.rand_range_short(2, 5);
        let y2 = ROW_COUNT / 2 - height2 - (self.rng.rand_range_short(0, 2) + self.rng.rand_range_short(0, 1));

        grid.set_values_in_rect_pattern_at((x - 5) as usize, (y + 5) as usize, width as usize, height as usize, 1);

        grid.set_values_in_rect_pattern_at((x2 - 5) as usize,
                                           (y2 + 5) as usize,
                                           width2 as usize,
                                           height2 as usize,
                                           1);
    }

    fn design_symmetrical_cross_room(&mut self, grid: &mut IntGrid) {
        grid.fill(0);
        let major_width = self.rng.rand_range_short(4, 8);
        let major_height = self.rng.rand_range_short(4, 5);

        let mut minor_width = self.rng.rand_range_short(3, 4);
        if major_height % 2 == 0 {
            minor_width -= 1;
        }

        let mut minor_height = 3;
        if major_width % 2 == 0 {
            minor_height -= 1;
        }

        grid.set_values_in_rect_pattern_at(((COL_COUNT - major_width) / 2) as usize,
                                           ((ROW_COUNT - minor_height) / 2) as usize,
                                           major_width as usize,
                                           minor_height as usize,
                                           1);

        grid.set_values_in_rect_pattern_at(((COL_COUNT - minor_width) / 2) as usize,
                                           ((ROW_COUNT - major_height) / 2) as usize,
                                           minor_width as usize,
                                           major_height as usize,
                                           1);
    }

    fn design_small_room(&mut self, grid: &mut IntGrid) {
        grid.fill(0);
        let width = self.rng.rand_range_short(3, 6);
        let height = self.rng.rand_range_short(2, 4);

        grid.set_values_in_rect_pattern_at(((COL_COUNT - width) / 2) as usize,
                                           ((ROW_COUNT - height) / 2) as usize,
                                           width as usize,
                                           height as usize,
                                           1);
    }

    fn design_circular_room(&mut self, grid: &mut IntGrid) {
        let radius = if self.rng.test_rand_percent(5) {
            self.rng.rand_range(4, 10)
        } else {
            self.rng.rand_range(2, 4)
        };

        grid.fill(0);
        grid.set_values_in_circle_pattern_at((COL_COUNT / 2) as usize, (ROW_COUNT / 2) as usize, radius as usize, 1);

        if radius > 6 && self.rng.test_rand_percent(50) {
            grid.set_values_in_circle_pattern_at((COL_COUNT / 2) as usize,
                                                 (ROW_COUNT / 2) as usize,
                                                 self.rng.rand_range(3, radius - 3) as usize,
                                                 0);
        }
    }

    fn design_chunky_room(&mut self, grid: &mut IntGrid) {
        grid.fill(0);

        grid.set_values_in_circle_pattern_at(COL_COUNT_IDX / 2, ROW_COUNT_IDX / 2, 2, 1);
        let mut min_x = COL_COUNT / 2 - 3;
        let mut max_x = COL_COUNT / 2 + 3;
        let mut min_y = ROW_COUNT / 2 - 3;
        let mut max_y = ROW_COUNT / 2 + 3;

        let chunk_count = self.rng.rand_range(2, 8) as usize;

        let mut i = 0;
        let mut sanity_counter = 0;

        while i < chunk_count && sanity_counter < utils::MAX_GENERATION_ITERATIONS {
            sanity_counter += 1;
            let x = self.rng.rand_range_short(min_x, max_x);
            let y = self.rng.rand_range_short(min_y, max_y);

            let pos = &MapPos::new(x, y);

            if grid.not_empty_at_pos(pos) {
                grid.set_values_in_circle_pattern_at_pos(pos, 2, 1);
                min_x = max(1, min(x - 3, min_x));
                max_x = min(COL_COUNT - 2, max(x + 3, max_x));
                min_y = max(1, min(y - 3, min_y));
                max_y = min(ROW_COUNT - 2, max(y + 3, max_y));

                i += 1;
            }
        }
    }

    fn design_cavern(&mut self, grid: &mut IntGrid, min_width: i16, max_width: i16, min_height: i16, max_height: i16) {
        grid.fill(0);

        let mut blob_grid = IntGrid::new();
    }

    fn design_entryway(&mut self, grid: &mut IntGrid) {
        grid.fill(0);

        let room_width = 8;
        let room_height = 10;
        let room_width2 = 20;
        let room_height2 = 5;

        let room_x = COL_COUNT / 2 - room_width / 2 - 1;
        let room_y = ROW_COUNT - room_height - 2;
        let room_x2 = COL_COUNT / 2 - room_width2 / 2 - 1;
        let room_y2 = ROW_COUNT - room_height2 - 2;

        grid.set_values_in_rect_pattern_at(room_x as usize,
                                           room_y as usize,
                                           room_width as usize,
                                           room_height as usize,
                                           1);

        grid.set_values_in_rect_pattern_at(room_x2 as usize,
                                           room_y2 as usize,
                                           room_width2 as usize,
                                           room_height2 as usize,
                                           1);
    }

    fn clear_map(&mut self) {
        for i in 0..COL_COUNT {
            for j in 0..ROW_COUNT {
                let stable_cell = self.map.mut_stable_cell_at(&MapPos::new(i, j));
                stable_cell.layers[DungeonLayer::Dungeon as usize] = TileType::Granite;
                stable_cell.layers[DungeonLayer::Liquid as usize] = TileType::Nothing;
                stable_cell.layers[DungeonLayer::Gas as usize] = TileType::Nothing;
                stable_cell.layers[DungeonLayer::Surface as usize] = TileType::Nothing;
                stable_cell.machine_id = MachineId(0);
                stable_cell.recalled_details = PlayerRecallCellDetails::default();
                stable_cell.non_terrain_flags = TileFlags::empty();
                stable_cell.gas_volume = 0;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MapPos {
    pub x: i16,
    pub y: i16
}
impl MapPos {
    pub const INVALID: MapPos = MapPos { x: -1, y: -1 };

    pub fn is_valid(&self) -> bool {
        self.x >= 0 && self.y >= 0
    }

    pub fn is_invalid(&self) -> bool {
        !self.is_valid()
    }

    pub fn is_in_map(&self) -> bool {
        self.is_valid() && self.x < COL_COUNT && self.y < ROW_COUNT
    }

    pub fn x_idx(&self) -> usize {
        assert!(self.x >= 0);
        self.x as usize
    }

    pub fn y_idx(&self) -> usize {
        assert!(self.y >= 0);
        self.y as usize
    }

    fn new(x: i16, y: i16) -> Self {
        Self { x, y }
    }
}

impl GridPos for MapPos {
    fn x(&self) -> i16 {
        self.x
    }

    fn y(&self) -> i16 {
        self.y
    }

    fn x_idx(&self) -> usize {
        self.x_idx()
    }

    fn y_idx(&self) -> usize {
        self.y_idx()
    }
}

#[derive(Debug, Clone)]
pub struct Map {
    trans_cells: Box<[[TransientCellData; ROW_COUNT as usize]; COL_COUNT as usize]>,
    stable_cells: Box<[[StableCellData; ROW_COUNT as usize]; COL_COUNT as usize]>
}

impl Map {
    pub fn new() -> Self {
        Self { trans_cells: Box::new([[TransientCellData::default(); ROW_COUNT_IDX]; COL_COUNT_IDX]),
               stable_cells: Box::new([[StableCellData::default(); ROW_COUNT_IDX]; COL_COUNT_IDX]) }
    }

    pub fn mut_trans_cell_at(&mut self, pos: &MapPos) -> &mut TransientCellData {
        &mut self.trans_cells[pos.x_idx()][pos.y_idx()]
    }
    pub fn trans_cell_at(&self, pos: &MapPos) -> &TransientCellData {
        &self.trans_cells[pos.x_idx()][pos.y_idx()]
    }

    pub fn mut_stable_cell_at(&mut self, pos: &MapPos) -> &mut StableCellData {
        &mut self.stable_cells[pos.x_idx()][pos.y_idx()]
    }

    pub fn stable_cell_at(&self, pos: &MapPos) -> &StableCellData {
        &self.stable_cells[pos.x_idx()][pos.y_idx()]
    }

    pub fn terrain_flags_at(&self, pos: &MapPos) -> TerrainFlags {
        TILE_CATALOG.blueprint(self.stable_cell_at(pos).layers[DungeonLayer::Dungeon as usize])
                    .terr_flags
        | TILE_CATALOG.blueprint(self.stable_cell_at(pos).layers[DungeonLayer::Liquid as usize])
                      .terr_flags
        | TILE_CATALOG.blueprint(self.stable_cell_at(pos).layers[DungeonLayer::Surface as usize])
                      .terr_flags
        | TILE_CATALOG.blueprint(self.stable_cell_at(pos).layers[DungeonLayer::Gas as usize])
                      .terr_flags
    }

    pub fn terrain_mechanic_flags_at(&self, pos: &MapPos) -> TerrainMechanicFlags {
        TILE_CATALOG.blueprint(self.stable_cell_at(pos).layers[DungeonLayer::Dungeon as usize])
                    .terr_mech_flags
        | TILE_CATALOG.blueprint(self.stable_cell_at(pos).layers[DungeonLayer::Liquid as usize])
                      .terr_mech_flags
        | TILE_CATALOG.blueprint(self.stable_cell_at(pos).layers[DungeonLayer::Surface as usize])
                      .terr_mech_flags
        | TILE_CATALOG.blueprint(self.stable_cell_at(pos).layers[DungeonLayer::Gas as usize])
                      .terr_mech_flags
    }

    pub fn has_terrain_flag_at(&self, pos: &MapPos, mask: TerrainFlags) -> bool {
        mask.intersects(self.terrain_flags_at(pos))
    }

    pub fn has_terrain_mechanic_flag_at(&self, pos: &MapPos, mask: TerrainMechanicFlags) -> bool {
        mask.intersects(self.terrain_mechanic_flags_at(pos))
    }

    pub fn cell_is_door_or_passable(&self, pos: &MapPos) -> bool {
        !self.has_terrain_flag_at(pos, TerrainFlags::PathingBlocker)
        || (self.has_terrain_mechanic_flag_at(pos,
                                              TerrainMechanicFlags::IsSecret
                                              | TerrainMechanicFlags::PromotesWithKey
                                              | TerrainMechanicFlags::ConnectsLevel)
            && self.has_terrain_flag_at(pos, TerrainFlags::ObstructsPassability))
    }

    // this checks to make sure that a cell is part of the traversable area
    pub fn cell_is_in_loop(&self, pos: &MapPos) -> bool {
        true
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, EnumCount, EnumIter, EnumString)]
pub enum DungeonLayer {
    None = -1,
    Dungeon = 0,
    Liquid,
    Gas,
    Surface
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Default)]
pub struct PlayerRecallCellDetails {
    appearance: CellDisplayBuffer,
    item_category: ItemCategory,
    item_kind: ItemKind,
    item_count: i16,
    item_origin_depth: i16,
    terrain: TileType,
    cell_flags: TileFlags,
    terrain_flags: TerrainFlags,
    terrain_mechanic_flags: TerrainMechanicFlags,
    exposed_to_fire: i16
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Default)]
pub struct StableCellData {
    layers: [TileType; DungeonLayer::COUNT],
    non_terrain_flags: TileFlags,
    gas_volume: u16,
    machine_id: MachineId,
    recalled_details: PlayerRecallCellDetails
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Default)]
pub struct TransientCellData {
    light: ColorComponents,
    old_light: ColorComponents
}

struct TileTypeBlueprint<'a> {
    glyph: DisplayGlyph,
    fore: &'a Color,
    back: &'a Color,
    draw_prio: i16,
    ignition_chance: i8,
    activation_effect_type: DungeonFeatureType,
    discovered_effect_type: DungeonFeatureType,
    promotion_spawn_type: DungeonFeatureType,
    promote_chance: i16,
    glow_light: LightType,
    terr_flags: TerrainFlags,
    terr_mech_flags: TerrainMechanicFlags,
    desc: &'static str,
    flavor_txt: &'static str
}

pub struct TileTypeCatalog<'a> {
    lookup: HashMap<TileType, TileTypeBlueprint<'a>>
}

impl<'a> TileTypeCatalog<'a> {
    pub fn init() -> Self {
        Self { lookup: HashMap::from([tile_blueprint!(TileType::Nothing,
                                                      DisplayGlyph::None,
                                                      &Color::BLACK,
                                                      &Color::BLACK,
                                                      100,
                                                      0,
                                                      DungeonFeatureType::PlainFire,
                                                      DungeonFeatureType::None,
                                                      DungeonFeatureType::None,
                                                      0,
                                                      LightType::NoLight,
                                                      TerrainFlags::None,
                                                      TerrainMechanicFlags::None,
                                                      "a cold, lightless void",
                                                      "")]) }
    }

    pub fn blueprint(&self, tt: TileType) -> &TileTypeBlueprint {
        &self.lookup[&tt]
    }
}

pub static TILE_CATALOG: LazyLock<TileTypeCatalog> = LazyLock::new(|| TileTypeCatalog::init());

#[derive(Clone, Copy, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum DungeonFeatureType {
    #[default]
    None = 0,
    GraniteColumn,
    CrystalWall,
    LuminescentFungus,
    Grass,
    DeadGrass,
    Bones,
    Rubble,
    Foliage,
    FungusForest,
    DeadFoliage,
    Sunlight,
    Darkness,
    ShowDoor,
    ShowPoisonGasTrap,
    ShowParalysisGasTrap,
    ShowTrapdoorHalo,
    ShowTrapdoor,
    ShowConfusionGasTrap,
    ShowFlamethrowerTrap,
    ShowFloodTrap,
    ShowNetTrap,
    ShowAlarmTrap,
    RedBlood,
    GreenBlood,
    PurpleBlood,
    WormBlood,
    AcidBlood,
    AshBlood,
    EmberBlood,
    EctoplasmBlood,
    RubbleBlood,
    RotGasBlood,
    Vomit,
    BloatDeath,
    BloatExplosion,
    BloodExplosion,
    FlamedancerCorona,
    MutationExplosion,
    MutationLichen,
    RepelCreatures,
    RotGasPuff,
    SteamPuff,
    SteamAccumulation,
    MethaneGasPuff,
    SalamanderFlame,
    Urine,
    UnicornPoop,
    Puddle,
    Ash,
    EctoplasmDroplet,
    Forcefield,
    ForcefieldMelt,
    SacredGlyphs,
    LichenGrow,
    Tunnelize,
    ShatteringSpell,
    //    Spiderwebs,
    WebSmall,
    WebLarge,
    //   AncientSpirit,
    AncientSpiritVines,
    AncientSpiritGrass,
    //  Foliage,
    TrampledFoliage,
    SmallDeadGrass,
    FoliageRegrow,
    TrampledFungusForest,
    FungusForestRegrow,
    // Brimstone,
    ActiveBrimstone,
    InertBrimstone,
    // Bloodwort,
    BloodflowerPodsGrowInitial,
    BloodflowerPodsGrow,
    BloodflowerPodBurst,
    // Dewars,
    DewarCaustic,
    DewarConfusion,
    DewarParalysis,
    DewarMethane,
    DewarGlass,
    CarpetArea,
    // Algae,
    BuildAlgaeWell,
    Algae1,
    Algae2,
    AlgaeRevert,
    OpenDoor,
    ClosedDoor,
    OpenIronDoorInert,
    ItemCageOpen,
    ItemCageClose,
    AltarInert,
    AltarRetract,
    PortalActivate,
    InactiveGlyph,
    ActiveGlyph,
    SilentGlyphGlow,
    GuardianStep,
    MirrorTotemStep,
    GlyphCircle,
    RevealLever,
    PullLever,
    CreateLever,
    BridgeFallPrep,
    BridgeFall,
    PlainFire,
    GasFire,
    ExplosionFire,
    DartExplosion,
    BrimstoneFire,
    BridgeFire,
    Flamethrower,
    Embers,
    EmbersPatch,
    Obsidian,
    ItemFire,
    CreatureFire,
    Flood,
    Flood2,
    FloodDrain,
    Hole2,
    HoleDrain,
    DeepWaterFreeze,
    Algae1Freeze,
    Algae2Freeze,
    DeepWaterMelting,
    DeepWaterThaw,
    ShallowWaterFreeze,
    ShallowWaterMelting,
    ShallowWaterThaw,
    PoisonGasCloud,
    ConfusionGasTrapCloud,
    Net,
    AggravateTrap,
    MethaneGasArmageddon,
    // Potions,
    PoisonGasCloudPotion,
    ParalysisGasCloudPotion,
    ConfusionGasCloudPotion,
    IncinerationPotion,
    DarknessPotion,
    HolePotion,
    LichenPlanted,
    // OtherItems,
    ArmorImmolation,
    StaffHole,
    StaffHoleEdge,
    // CommutationAltar,
    AltarCommute,
    MagicPiping,
    InertPipe,
    // ResurrectionAltar,
    AltarResurrect,
    MachineFloorTriggerRepeating,
    // SacrificeAltar,
    SacrificeAltar,
    SacrificeComplete,
    SacrificeCageActive,
    // VampireInCoffin,
    CoffinBursts,
    CoffinBurns,
    TriggerArea,
    // ThrowingTutorialButtonInChasm,
    CageDisappears,
    MediumHole,
    MediumLavaPond,
    MachinePressurePlateUsed,
    // RatTrap,
    WallCrack,
    // WoodenBarricadeAtEntrance,
    WoodenBarricadeBurn,
    // WoodenBarricadeAroundAltarDeadGrassAllAround,
    SurroundWoodenBarricade,
    // PoolsOfWaterThatWhenTriggeredSlowlyExpandToFillTheRoom,
    SpreadableWater,
    ShallowWater,
    WaterSpreads,
    SpreadableWaterPool,
    SpreadableDeepWaterPool,
    // WhenTriggeredTheGroundGraduallyTurnsIntoChasm,
    SpreadableCollapse,
    Collapse,
    CollapseSpreads,
    AddMachineCollapseEdgeDormant,
    // WhenTriggeredABridgeAppears,
    BridgeActivate,
    BridgeActivateAnnounce,
    BridgeAppears,
    AddDormantChasmHalo,
    // WhenTriggeredTheLavaRetracts,
    LavaRetractable,
    RetractingLava,
    ObsidianWithSteam,
    // WhenTriggeredTheDoorSealsAndCausticGasFillsTheRoom,
    ShowPoisonGasVent,
    PoisonGasVentOpen,
    ActivatePortcullis,
    OpenPortcullis,
    VentSpewPoisonGas,
    // WhenTriggeredPilotLightIgnitesAndExplosiveGasFillsTheRoom,
    ShowMethaneVent,
    MethaneVentOpen,
    VentSpewMethane,
    PilotLight,
    // ParalysisTrapTriggerPlateWithGasVentsNearby,
    DiscoverParalysisVent,
    ParalysisVentSpew,
    RevealParalysisVentSilently,
    // ThematicDungeon,
    AmbientBlood,
    // StatuesCrackForAFewTurnsAndThenShatterRevealingTheMonsterInside,
    CrackingStatue,
    StatueShatter,
    // ATurretAppears,
    TurretEmerge,
    // AnElaborateWormCatacombOpensUp,
    WormTunnelMarkerDormant,
    WormTunnelMarkerActive,
    GraniteCrumbles,
    WallOpen,
    // TheRoomGraduallyDarkens,
    DarkeningFloor,
    DarkFloor,
    HauntedTorchTransition,
    HauntedTorch,
    // BubblesRiseFromTheMudAndBogMonstersSpawn,
    MudDormant,
    MudActivate,
    // CrystalsChargeWhenHitByLightning,
    ElectricCrystalOn,
    TurretLever,
    // Idyll,
    ShallowWaterPool,
    DeepWaterPool,
    // Swamp,
    SwampWater,
    Swamp,
    SwampMud,
    // Camp,
    Hay,
    Junk,
    // Remnants,
    Remnant,
    RemnantAsh,
    // ChasmCatwalk,
    ChasmHole,
    CatwalkBridge,
    // LakeCatwalk,
    LakeCell,
    LakeHalo,
    // WormDen,
    WallShatter,
    // MonsterCagesOpen,
    MonsterCageOpens,
    // GoblinWarren,
    StenchBurn,
    StenchSmolder
}
//
// #[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
// pub enum TileFlags {}
//
#[derive(Clone, Copy, Debug, Default, Hash, Eq, PartialEq, Ord, PartialOrd)]
pub enum TileType {
    #[default]
    None = 0,
    Nothing,
    Granite,
    Floor,
    FloorFloodable,
    Carpet,
    MarbleFloor,
    Wall,
    Door,
    OpenDoor,
    SecretDoor,
    LockedDoor,
    OpenIronDoorInert,
    DownStairs,
    UpStairs,
    DungeonExit,
    DungeonPortal,
    TorchWallWallLitWithATorch,
    CrystalWall,
    PortcullisClosed,
    PortcullisDormant,
    WoodenBarricade,
    PilotLightDormant,
    PilotLight,
    HauntedTorchDormant,
    HauntedTorchTransitioning,
    HauntedTorch,
    WallLeverHidden,
    WallLever,
    WallLeverPulled,
    WallLeverHiddenDormant,
    StatueInert,
    StatueDormant,
    StatueCracking,
    StatueInstacrack,
    Portal,
    TurretDormant,
    WallMonsterDormant,
    DarkFloorDormant,
    DarkFloorDarkening,
    DarkFloor,
    MachineTriggerFloor,
    AltarInert,
    AltarKeyhole,
    AltarCageOpen,
    AltarCageClosed,
    AltarSwitch,
    AltarSwitchRetracting,
    AltarCageRetractable,
    Pedestal,
    MonsterCageOpen,
    MonsterCageClosed,
    CoffinClosed,
    CoffinOpenconst,

    GasTrapPoisonHidden,
    GasTrapPoison,
    TrapDoorHidden,
    TrapDoor,
    GasTrapParalysisHidden,
    GasTrapParalysis,
    MachineParalysisVentHidden,
    MachineParalysisVent,
    GasTrapConfusionHidden,
    GasTrapConfusion,
    FlamethrowerHidden,
    Flamethrower,
    FloodTrapHidden,
    FloodTrap,
    NetTrapHidden,
    NetTrap,
    AlarmTrapHidden,
    AlarmTrap,
    MachinePoisonGasVentHidden,
    MachinePoisonGasVentDormant,
    MachinePoisonGasVent,
    MachineMethaneVentHidden,
    MachineMethaneVentDormant,
    MachineMethaneVent,
    SteamVent,
    MachinePressurePlate,
    MachinePressurePlateUsed,
    MachineGlyph,
    MachineGlyphInactive,
    DewarCausticGas,
    DewarConfusionGas,
    DewarParalysisGas,
    DewarMethaneGasconst,

    DeepWater,
    ShallowWater,
    Mud,
    Chasm,
    ChasmEdge,
    MachineCollapseEdgeDormant,
    MachineCollapseEdgeSpreading,
    Lava,
    LavaRetractable,
    LavaRetracting,
    SunlightPool,
    DarknessPatch,
    ActiveBrimstone,
    InertBrimstone,
    Obsidian,
    Bridge,
    BridgeFalling,
    BridgeEdge,
    StoneBridge,
    MachineFloodWaterDormant,
    MachineFloodWaterSpreading,
    MachineMudDormant,
    IceDeep,
    IceDeepMelt,
    IceShallow,
    IceShallowMeltconst,

    Hole,
    HoleGlow,
    HoleEdge,
    FloodWaterDeep,
    FloodWaterShallow,
    Grass,
    DeadGrass,
    GrayFungus,
    LuminescentFungus,
    Lichen,
    Hay,
    RedBlood,
    GreenBlood,
    PurpleBlood,
    AcidSplatter,
    Vomit,
    Urine,
    UnicornPoop,
    WormBlood,
    Ash,
    BurnedCarpet,
    Puddle,
    Bones,
    Rubble,
    Junk,
    BrokenGlass,
    Ectoplasm,
    Embers,
    Spiderweb,
    Netting,
    Foliage,
    DeadFoliage,
    TrampledFoliage,
    FungusForest,
    TrampledFungusForest,
    Forcefield,
    ForcefieldMelt,
    SacredGlyph,
    ManacleTl,
    ManacleBr,
    ManacleTr,
    ManacleBl,
    ManacleT,
    ManacleB,
    ManacleL,
    ManacleR,
    PortalLight,
    GuardianGlowconst,

    PlainFire,
    BrimstoneFire,
    FlamedancerFire,
    GasFire,
    GasExplosion,
    DartExplosion,
    ItemFire,
    CreatureFireconst,

    PoisonGas,
    ConfusionGas,
    RotGas,
    StenchSmokeGas,
    ParalysisGas,
    MethaneGas,
    Steam,
    DarknessCloud,
    HealingCloudconst,

    BloodflowerStal,
    BloodflowerPodconst,

    HavenBedrolconst,

    DeepWaterAlgaeWel,
    DeepWaterAlgae1,
    DeepWaterAlgae2const,

    AncientSpiritVine,
    AncientSpiritGrassconst,

    AmuletSwitcconst,

    CommutationAlta,
    CommutationAltarInert,
    PipeGlowing,
    PipeInertconst,

    ResurrectionAlta,
    ResurrectionAltarInert,
    MachineTriggerFloorRepeatingconst,

    SacrificeAltarDorman,
    SacrificeAltar,
    SacrificeLava,
    SacrificeCageDormant,
    DemonicStatueconst,

    StatueInertDoorwa,
    StatueDormantDoorwayconst,

    ChasmWithHiddenBridg,
    ChasmWithHiddenBridgeActive,
    MachineChasmEdgeconst,

    RatTrapWallDorman,
    RatTrapWallCracking,
    ElectricCrystalOff,
    ElectricCrystalOn,
    TurretLeverconst,

    WormTunnelMarkerDorman,
    WormTunnelMarkerActive,
    WormTunnelOuterWallconst,

    Brazier,

    MudFloo,
    MudWall,
    MudDoorway
}

bitflags! {


   #[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
   pub struct TileFlags: u32 {
        const Discovered = bit!(0);
        const Visible = bit!(1);
        const HasPlayer = bit!(2);
        const HasMonster = bit!(3);
        const HasDormantMonster = bit!(4);
        const HasItem = bit!(5);
        const InFieldOfView = bit!(6);
        const WasVisible = bit!(7);
        const HasStairs = bit!(8);
        const SearchedFromHere = bit!(9);
        const IsInShadow = bit!(10);
        const MagicMapped = bit!(11);
        const ItemDetected = bit!(12);
        const VisibleInClairvoyance = bit!(13);
        const WasVisibleInClairvoyance = bit!(14);
        const ClairvoyantDarkened = bit!(15);
        const CaughtFireThisTurn = bit!(16);
        const PressurePlateActivated = bit!(17);
        const StableMemory = bit!(18);
        const KnownToBeTrapFree = bit!(19);
        const IsInPath = bit!(20);
        const InLoop = bit!(21);
        const IsChokepoint = bit!(22);
        const IsGateSite = bit!(23);
        const IsInRoomMachine = bit!(24);
        const IsInAreaMachine = bit!(25);
        const IsPowered = bit!(26);
        const IsImpregnable = bit!(27);
        const TerrainColorsDance = bit!(28);
        const IsTelepathicallyVisible = bit!(29);
        const WasTelepathicallyVisible = bit!(30);
        const IsInMachine = TileFlags::IsInRoomMachine.bits() | TileFlags::IsInAreaMachine.bits();

        const StableFlags = TileFlags::Discovered.bits() | TileFlags::MagicMapped.bits()|
                            TileFlags::ItemDetected.bits() | TileFlags::HasItem.bits() |
                            TileFlags::HasDormantMonster.bits() | TileFlags::HasMonster.bits() |
                            TileFlags::HasStairs.bits() | TileFlags::SearchedFromHere.bits() |
                            TileFlags::PressurePlateActivated.bits() | TileFlags::StableMemory.bits() |
                            TileFlags::KnownToBeTrapFree.bits() | TileFlags::InLoop.bits() |
                            TileFlags::IsChokepoint.bits() | TileFlags::IsGateSite.bits() |
                            TileFlags::IsInMachine.bits() | TileFlags::IsImpregnable.bits();

        const IsAnyKindOfVisible = TileFlags::Visible.bits() |
                                    TileFlags::VisibleInClairvoyance.bits() |
                                    TileFlags::IsTelepathicallyVisible.bits();
    }

   #[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
   pub struct TerrainMechanicFlags: u32 {
       const None = 0;
       const IsSecret = bit!(0);
       const PromotesWithKey = bit!(1);
       const PromotesWithoutKey = bit!(2);
       const PromotesOnCreature = bit!(3);
       const PromotesOnItem = bit!(4);
       const PromotesOnItemPickup = bit!(5);
       const PromotesOnPlayerEntry = bit!(6);
       const PromotesOnSacrificeEntry = bit!(7);
       const PromotesOnElectricity = bit!(8);
       const AllowsSubmerging = bit!(9);
       const IsWired = bit!(10);
       const IsCircuitBreaker = bit!(11);
       const GasDissipates = bit!(12);
       const GasDissipatesQuickly = bit!(13);
       const ExtinguishesFire = bit!(14);
       const VanishesUponPromotion = bit!(15);
       const ReflectsBolts = bit!(16);
       const StandInTile = bit!(17);
       const ListInSidebar = bit!(18);
       const VisuallyDistinct = bit!(19);
       const BrightMemory = bit!(20);
       const ExplosivePromote = bit!(21);
       const ConnectsLevel  = bit!(22);
       const InterruptExploraionWhenSeen = bit!(23);
       const InvertWhenHighlighted  = bit!(24);
       const SwapEnchantsActivation = bit!(25);

       const PromotesOnStep = TerrainMechanicFlags::PromotesOnCreature.bits() | TerrainMechanicFlags::PromotesOnItem.bits();

   }

   #[derive(Debug, Clone, Copy, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
   pub struct TerrainFlags: u32{
       const None = 0;
       const ObstructsPassability = bit!(0); // cannot be traversed
       const ObstructsVistion = bit!(1); // blocks line of sight
       const ObstructsItems = bit!(2); // items cannot be placed on tile
       const ObstructsSurfaceEffects = bit!(3); // 'stuff' cannot be placed on tile
       const ObstructsGas = bit!(4); // blocks gas permeability
       const ObstructsDiagonalMvmt = bit!(5); // can't traverse diagonally around tile
       const SpontaneousIgnition = bit!(6); // monster avoid this unless chasing PC or they're
                                            // immune to fire
       const AutoDescent = bit!(7); // drops any creatures down a single level and does 2d6
       const InstaDeathLava = bit!(8); // kill any non-flying non-fire immune creature
       const CausesPoison = bit!(9); // non-flying creatures get 10 poison damage
       const IsFlammable = bit!(10); // can catch fire
       const IsFire = bit!(11); // terrain is fire, ignites surrounding cells
       const Entangles = bit!(12); // works like a spider web
       const IsDeepWater = bit!(13); // steals items half of the time and moves them to another
                                     // cell deep water cell
       const CausesDamage = bit!(14); // anything on tile takes max(1-2, 10%) damage per turn
       const CausesNausea = bit!(15); // creatures become nauseous
       const CausesParalysis = bit!(16); // creatures become paralyzed
       const CausesConfusion = bit!(17); // creatures become confused
       const CausesHealing = bit!(18); // heals max 20% per turn for PC or non-inanimate creatures
       const IsDungeonFeatureTrap = bit!(19); // spews gas when stepped into
       const CausesExplosiveDmg = bit!(20); // explodes for max(15-20, 50%) when stepped on and
                                            // then every 5 turns after that
       const IsSacred = bit!(21); // consecrated ground, non allied monsters avoid going here

       const ObstructsScent = TerrainFlags::ObstructsPassability.bits()
                               | TerrainFlags::ObstructsVistion.bits()
                               | TerrainFlags::AutoDescent.bits()
                               | TerrainFlags::InstaDeathLava.bits()
                               | TerrainFlags::IsDeepWater.bits()
                               | TerrainFlags::SpontaneousIgnition.bits();

       const PathingBlocker = TerrainFlags::ObstructsPassability.bits()
                               | TerrainFlags::AutoDescent.bits()
                               | TerrainFlags::IsDungeonFeatureTrap.bits()
                               | TerrainFlags::InstaDeathLava.bits()
                               | TerrainFlags::IsDeepWater.bits()
                               | TerrainFlags::IsFire.bits()
                               | TerrainFlags::SpontaneousIgnition.bits();

       const DividesLevel = TerrainFlags::ObstructsPassability.bits()
                           | TerrainFlags::AutoDescent.bits()
                           | TerrainFlags::IsDungeonFeatureTrap.bits()
                           | TerrainFlags::InstaDeathLava.bits()
                           | TerrainFlags::IsDeepWater.bits();

       const LakePathingBlocker = TerrainFlags::AutoDescent.bits()
                               | TerrainFlags::InstaDeathLava.bits()
                               | TerrainFlags::IsDeepWater.bits()
                               | TerrainFlags::SpontaneousIgnition.bits();

       const WaypointBlocker = TerrainFlags::ObstructsPassability.bits()
                               | TerrainFlags::AutoDescent.bits()
                               | TerrainFlags::IsDungeonFeatureTrap.bits()
                               | TerrainFlags::InstaDeathLava.bits()
                               | TerrainFlags::IsDeepWater.bits()
                               | TerrainFlags::SpontaneousIgnition.bits();

       const MovesItems = TerrainFlags::IsDeepWater.bits()
                       | TerrainFlags::InstaDeathLava.bits();

       const CanBeBridged = TerrainFlags::AutoDescent.bits();

       const ObstructsEverything = TerrainFlags::ObstructsPassability.bits()
                                   | TerrainFlags::ObstructsVistion.bits()
                                   | TerrainFlags::ObstructsItems.bits()
                                   | TerrainFlags::ObstructsSurfaceEffects.bits()
                                   | TerrainFlags::ObstructsGas.bits()
                                   | TerrainFlags::ObstructsDiagonalMvmt.bits();

       const HarmfulTerrain = TerrainFlags::CausesPoison.bits()
                           | TerrainFlags::IsFire.bits()
                           | TerrainFlags::CausesDamage.bits()
                           | TerrainFlags::CausesParalysis.bits()
                           | TerrainFlags::CausesConfusion.bits()
                           | TerrainFlags::CausesExplosiveDmg.bits();

       const RespirationImmunities = TerrainFlags::CausesDamage.bits()
                                   | TerrainFlags::CausesConfusion.bits()
                                   | TerrainFlags::CausesParalysis.bits()
                                   | TerrainFlags::CausesNausea.bits();

}   }
