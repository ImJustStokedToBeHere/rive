use std::cmp::max;
use std::cmp::min;

use crate::color;
use crate::dungeon;
use crate::dungeon::COL_COUNT_IDX;
use crate::dungeon::Map;
use crate::dungeon::MapPos;
use crate::dungeon::ROW_COUNT_IDX;
use crate::engine::Engine;
use crate::engine::with_engine;
use crate::math::RandGen;
use crate::math::RngType;

pub const MESSAGE_LINES: i16 = 3;
pub const DISPLAY_COL_COUNT: i16 = 100;
pub const DISPLAY_ROW_COUNT: i16 = 31 + MESSAGE_LINES;
pub const TEXT_MAX_LEN: i16 = DISPLAY_COL_COUNT * DISPLAY_ROW_COUNT * 2;
pub const STAT_BAR_WIDTH: i16 = 20;
pub const LOD_SLOPE_GRANULARITY: i16 = 32768;
pub const INTERFACE_OPACITY: i16 = 95;

pub fn coords_in_window(x: i16, y: i16) -> bool {
    x < DISPLAY_COL_COUNT && y < DISPLAY_ROW_COUNT
}
pub struct WindowPos {
    pub x: i16,
    pub y: i16
}

pub fn window_to_map(win: &WindowPos) -> MapPos {
    MapPos { x: win.x - STAT_BAR_WIDTH - 1,
             y: win.y - MESSAGE_LINES }
}

pub fn map_to_window(map: &MapPos) -> WindowPos {
    WindowPos { x: map.x + STAT_BAR_WIDTH + 1,
                y: map.y + MESSAGE_LINES }
}

pub fn color_over_entire_dungeon(color: &Color) {
    for i in 0..dungeon::COL_COUNT {
        for j in 0..dungeon::ROW_COUNT {
            draw_char_with_color(' ' as u16, map_to_window(&MapPos { x: i, y: j }), color, color);
        }
    }
}

pub fn draw_char_with_color(mut glyph_numeric: u16, pos: WindowPos, fore_color: &Color, back_color: &Color) {
    let mut fore_red = fore_color.red;
    let mut fore_green = fore_color.green;
    let mut fore_blue = fore_color.blue;

    let mut back_red = fore_color.red;
    let mut back_green = fore_color.green;
    let mut back_blue = fore_color.blue;

    assert!(coords_in_window(pos.x, pos.y));
    if !coords_in_window(pos.x, pos.y) {
        return;
    }

    let mut rng = RandGen::from_ctx(Engine::get_rng_ctx(), RngType::Plain);
    let fore_rand = rng.rand_range_short(0, fore_color.rand);
    let back_rand = rng.rand_range_short(0, back_color.rand);

    fore_red += rng.rand_range_short(0, fore_color.red_rand) + fore_rand;
    fore_green += rng.rand_range_short(0, fore_color.green_rand) + fore_rand;
    fore_blue += rng.rand_range_short(0, fore_color.blue_rand) + fore_rand;

    back_red += rng.rand_range_short(0, back_color.red_rand) + back_rand;
    back_green += rng.rand_range_short(0, back_color.green_rand) + back_rand;
    back_blue += rng.rand_range_short(0, back_color.blue_rand) + back_rand;

    fore_red = min(100, max(0, fore_red));
    fore_green = min(100, max(0, fore_green));
    fore_blue = min(100, max(0, fore_blue));

    back_red = min(100, max(0, back_red));
    back_green = min(100, max(0, back_green));
    back_blue = min(100, max(0, back_blue));

    if glyph_numeric != ' ' as u16 && fore_red == back_red && fore_green == back_green && fore_blue == back_blue {
        glyph_numeric = ' ' as u16;
    }

    // if glyph != DisplayGlyph::None && fore_red == back_red && fore_green == back_green && fore_blue == back_blue {
    //     glyph = DisplayGlyph::None;
    // }

    with_engine(|engine| {
        let mut screen_buf = engine.screen_buffer.borrow_mut();
        screen_buf.color_cell(pos.x,
                              pos.y,
                              glyph_numeric,
                              ColorComponents(fore_red as i8, fore_green as i8, fore_blue as i8),
                              ColorComponents(back_red as i8, back_green as i8, back_blue as i8));
    });
}

pub fn bake_color(color: &mut Color) {
    let mut rng = RandGen::from_ctx(Engine::get_rng_ctx(), RngType::Cosmetic);
    let rand = rng.rand_range_short(0, color.rand);
    color.red = rng.rand_range_short(0, color.red_rand) + rand;
    color.green = rng.rand_range_short(0, color.green_rand) + rand;
    color.blue = rng.rand_range_short(0, color.blue_rand) + rand;
    color.red_rand = 0;
    color.green_rand = 0;
    color.blue_rand = 0;
    color.rand = 0;
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Default)]
pub struct CellDisplayBuffer {
    pub glyph_num: u16,
    pub foreground: ColorComponents,
    pub background: ColorComponents,
    pub opacity: i8
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct ScreenDisplayBuffer {
    pub cells: [[CellDisplayBuffer; DISPLAY_ROW_COUNT as usize]; DISPLAY_COL_COUNT as usize]
}

impl ScreenDisplayBuffer {
    pub fn color_cell(&mut self,
                      x: i16,
                      y: i16,
                      glyph_numeric: u16,
                      foreground: ColorComponents,
                      background: ColorComponents) {
        let cell_buf = &mut self.cells[x as usize][y as usize];
        cell_buf.glyph_num = glyph_numeric;
        cell_buf.foreground = foreground;
        cell_buf.background = background;
    }
}

impl Default for ScreenDisplayBuffer {
    fn default() -> Self {
        Self { cells: [[CellDisplayBuffer::default(); DISPLAY_ROW_COUNT as usize]; DISPLAY_COL_COUNT as usize] }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Default)]
pub struct ColorComponents(i8, i8, i8);

#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub enum LightType {
    #[default]
    None,
    NoLight
}

#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub enum DisplayGlyph {
    #[default]
    None,
    UpArrow = 128,
    DownArrow,
    Potion,
    Grass,
    Wall,
    Demon,
    OpenDoor,
    Gold,
    ClosedDoor,
    Rubble,
    Key,
    Bog,
    ChainTopLeft,
    ChainBottomRight,
    ChainTopRight,
    ChainBottomLeft,
    ChainTop,
    ChainBottom,
    ChainLeft,
    ChainRight,
    Food,
    UpStairs,
    Vent,
    DownStairs,
    Player,
    BogMonster,
    Centaur,
    Dragon,
    Flamedancer,
    Golem,
    TentacleHorror,
    Ifrit,
    Jelly,
    Kraken,
    Lich,
    Naga,
    Ogre,
    Phantom,
    Revenant,
    Salamander,
    Troll,
    Underworm,
    Vampire,
    Wraith,
    Zombie,
    Armor,
    Staff,
    Web,
    Mound,
    Bloat,
    Centipede,
    DarBlademaster,
    Eel,
    Fury,
    Goblin,
    Imp,
    Jackal,
    Kobold,
    Monkey,
    Pixie,
    Rat,
    Spider,
    Toad,
    Bat,
    Wisp,
    Phoenix,
    Altar,
    Liquid,
    Floor,
    Chasm,
    Trap,
    Fire,
    Foliage,
    Amulet,
    Scroll,
    Ring,
    Weapon,
    Turret,
    Totem,
    GoodMagic,
    BadMagic,
    Doorway,
    Charm,
    WallTop,
    DarPriestess,
    DarBattlemage,
    GoblinMagic,
    GoblinChieftan,
    OgreMagic,
    Guardian,
    WingedGuardian,
    Egg,
    Warden,
    Dewar,
    AncientSpirit,
    Lever,
    LeverPulled,
    BloodwortStalk,
    FloorAlt,
    Unicorn,
    Gem,
    Wand,
    Granite,
    Carpet,
    ClosedIronDoor,
    OpenIronDoor,
    Torch,
    Crystal,
    Portcullis,
    Barricade,
    Statue,
    CrackedStatue,
    ClosedCage,
    OpenCage,
    Pedestal,
    ClosedCoffin,
    OpenCoffin,
    MagicGlyph,
    Bridge,
    Bones,
    ElectricCrystal,
    Ashes,
    Bedroll,
    BloodwortPod,
    Vine,
    Net,
    Lichen,
    Pipes,
    SacAltar,
    OrbAltar,
    LeftTriangle
}

#[derive(Clone, Copy, Default, Eq, PartialEq, Ord, PartialOrd)]
pub struct Color {
    pub red: i16,
    pub green: i16,
    pub blue: i16,
    pub red_rand: i16,
    pub green_rand: i16,
    pub blue_rand: i16,
    pub rand: i16,
    pub shimmer: bool
}

impl Color {
    pub const DESCENT_BOLT: Color = color!(-40, -40, -40, 0, 0, 80, 80, true);
    pub const DISCORD: Color = color!(25, 0, 25, 66, 0, 0, 0, true);
    pub const POISON: Color = color!(0, 0, 0, 10, 50, 10, 0, true);
    pub const BECKON: Color = color!(10, 10, 10, 5, 5, 5, 50, true);
    pub const INVULNERABILITY: Color = color!(25, 0, 25, 0, 0, 66, 0, true);
    pub const FIRE_BOLT: Color = color!(500, 150, 0, 45, 30, 0, 0, true);
    pub const YENDOR_LIGHT: Color = color!(50, -100, 30, 0, 0, 0, 0, true);
    pub const FLAMEDANCER_CORONA: Color = color!(500, 150, 100, 45, 30, 0, 0, true);

    // tile colors
    pub const UNDISCOVERED: Color = color!(0, 0, 0, 0, 0, 0, 0, false);

    pub const WALL_FORE: Color = color!(7, 7, 7, 3, 3, 3, 0, false);
    pub const WALL_BACK_START: Color = color!(45, 40, 40, 15, 0, 5, 20, false);
    pub const WALL_BACK_END: Color = color!(40, 30, 35, 0, 20, 30, 20, false);

    pub const MUD_WALL_FORE: Color = color!(55, 45, 0, 5, 5, 5, 1, false);
    pub const MUD_WALL_BACK: Color = color!(20, 12, 3, 8, 4, 3, 0, false);

    pub const GRANITE_BACK: Color = color!(10, 10, 10, 0, 0, 0, 0, false);

    pub const FLOOR_FORE: Color = color!(30, 30, 30, 0, 0, 0, 35, false);

    pub const FLOOR_BACK_START: Color = color!(2, 2, 10, 2, 2, 0, 0, false);
    pub const FLOOR_BACK_END: Color = color!(5, 5, 5, 2, 2, 0, 0, false);

    pub const STAIRS_BACK: Color = color!(15, 15, 5, 0, 0, 0, 0, false);
    pub const FIRST_STAIRS_BACK: Color = color!(10, 10, 25, 0, 0, 0, 0, false);

    pub const REFUSE_BACK: Color = color!(6, 5, 3, 2, 2, 0, 0, false);
    pub const RUBBLE_BACK: Color = color!(7, 7, 8, 2, 2, 1, 0, false);
    pub const BLOODFLOWER_FORE: Color = color!(30, 5, 40, 5, 1, 3, 0, false);
    pub const BLOODFLOWER_POD_FORE: Color = color!(50, 5, 25, 5, 1, 3, 0, false);
    pub const BLOODFLOWER_BACK: Color = color!(15, 3, 10, 3, 1, 3, 0, false);
    pub const BEDROLL_BACK: Color = color!(10, 8, 5, 1, 1, 0, 0, false);

    pub const OBSIDIAN_BACK: Color = color!(6, 0, 8, 2, 0, 3, 0, false);
    pub const CARPET_FORE: Color = color!(23, 30, 38, 0, 0, 0, 0, false);
    pub const CARPET_BACK: Color = color!(15, 8, 5, 0, 0, 0, 0, false);
    pub const MARBLE_FORE: Color = color!(30, 23, 38, 0, 0, 0, 0, false);
    pub const MARBLE_BACK: Color = color!(6, 5, 13, 1, 0, 1, 0, false);
    pub const DOOR_FORE: Color = color!(70, 35, 15, 0, 0, 0, 0, false);
    pub const DOOR_BACK: Color = color!(30, 10, 5, 0, 0, 0, 0, false);
    pub const IRON_DOOR_FORE: Color = color!(500, 500, 500, 0, 0, 0, 0, false);
    pub const IRON_DOOR_BACK: Color = color!(15, 15, 30, 0, 0, 0, 0, false);
    pub const BRIDGE_FRONT: Color = color!(33, 12, 12, 12, 7, 2, 0, false);
    pub const BRIDGE_BACK: Color = color!(12, 3, 2, 3, 2, 1, 0, false);
    pub const STATUE_BACK: Color = color!(20, 20, 20, 0, 0, 0, 0, false);
    pub const GLYPH: Color = color!(20, 5, 5, 50, 0, 0, 0, true);
    pub const GLYPH_LIGHT: Color = color!(150, 0, 0, 150, 0, 0, 0, true);
    pub const SACRED_GLYPH: Color = color!(5, 20, 5, 0, 50, 0, 0, true);
    pub const SACRED_GLYPH_LIGHT: Color = color!(45, 150, 60, 25, 80, 25, 0, true);

    pub const MINERS_LIGHT_START: Color = color!(180, 180, 180, 0, 0, 0, 0, false);
    pub const MINERS_LIGHT_END: Color = color!(90, 90, 120, 0, 0, 0, 0, false);
    pub const TORCH: Color = color!(150, 75, 30, 0, 30, 20, 0, true);

    pub const DEEP_WATER_FORE: Color = color!(5, 8, 20, 0, 4, 15, 10, true);
    pub const DEEP_WATER_BACK_START: Color = color!(5, 10, 31, 5, 5, 5, 6, true);
    pub const DEEP_WATER_BACK_END: Color = color!(5, 8, 20, 2, 3, 5, 5, true);
    pub const SHALLOW_WATER_FORE: Color = color!(28, 28, 60, 0, 0, 10, 10, true);
    pub const SHALLOW_WATER_BACK_START: Color = color!(20, 20, 60, 0, 0, 10, 10, true);
    pub const SHALLOW_WATER_BACK_END: Color = color!(12, 15, 40, 0, 0, 5, 5, true);

    pub const MUD_FORE: Color = color!(18, 14, 5, 5, 5, 0, 0, false);
    pub const MUD_BACK: Color = color!(23, 17, 7, 5, 5, 0, 0, false);
    pub const CHASM_FORE: Color = color!(7, 7, 15, 4, 4, 8, 0, false);
    pub const CHASM_EDGE_BACK_START: Color = color!(5, 5, 25, 2, 2, 2, 0, false);
    pub const CHASM_EDGE_BACK_END: Color = color!(8, 8, 20, 2, 2, 2, 0, false);
    pub const FIRE_FORE: Color = color!(70, 20, 0, 15, 10, 0, 0, true);
    pub const LAVA_FORE: Color = color!(20, 20, 20, 100, 10, 0, 0, true);
    pub const BRIMSTONE_FORE: Color = color!(100, 50, 10, 0, 50, 40, 0, true);
    pub const BRIMSTONE_BACK: Color = color!(18, 12, 9, 0, 0, 5, 0, false);

    pub const LAVA_BACK: Color = color!(70, 20, 0, 15, 10, 0, 0, true);
    pub const ACID_BACK: Color = color!(15, 80, 25, 5, 15, 10, 0, true);

    pub const LIGHTNING: Color = color!(100, 150, 500, 50, 50, 0, 50, true);
    pub const FUNGUS_LIGHT: Color = color!(2, 11, 11, 4, 3, 3, 0, true);
    pub const LAVA_LIGHT: Color = color!(47, 13, 0, 10, 7, 0, 0, true);
    pub const DEEP_WATER_LIGHT: Color = color!(10, 30, 100, 0, 30, 100, 0, true);

    pub const GRASS: Color = color!(15, 40, 15, 15, 50, 15, 10, false);
    pub const DEAD_GRASS: Color = color!(20, 13, 0, 20, 10, 5, 10, false);
    pub const FUNGUS: Color = color!(15, 50, 50, 0, 25, 0, 30, true);
    pub const GRAY_FUNGUS: Color = color!(30, 30, 30, 5, 5, 5, 10, false);
    pub const FOLIAGE: Color = color!(25, 100, 25, 15, 0, 15, 0, false);
    pub const DEAD_FOLIAGE: Color = color!(20, 13, 0, 30, 15, 0, 20, false);
    pub const LICHEN: Color = color!(50, 5, 25, 10, 0, 5, 0, true);
    pub const HAY: Color = color!(70, 55, 5, 0, 20, 20, 0, false);
    pub const ASH_FORE: Color = color!(20, 20, 20, 0, 0, 0, 20, false);
    pub const BONES_FORE: Color = color!(80, 80, 30, 5, 5, 35, 5, false);
    pub const ECTOPLASM: Color = color!(45, 20, 55, 25, 0, 25, 5, false);
    pub const FORCE_FIELD: Color = color!(0, 25, 25, 0, 25, 25, 0, true);
    pub const WALL_CRYSTAL: Color = color!(40, 40, 60, 20, 20, 40, 0, true);
    pub const ALTAR_FORE: Color = color!(5, 7, 9, 0, 0, 0, 0, false);
    pub const ALTAR_BACK: Color = color!(35, 18, 18, 0, 0, 0, 0, false);
    pub const GREEN_ALTAR_BACK: Color = color!(18, 25, 18, 0, 0, 0, 0, false);
    pub const GOLD_ALTAR_BACK: Color = color!(25, 24, 12, 0, 0, 0, 0, false);
    pub const PEDESTAL_BACK: Color = color!(10, 5, 20, 0, 0, 0, 0, false);

    // monster colors
    pub const GOBLIN: Color = color!(40, 30, 20, 0, 0, 0, 0, false);
    pub const JACKAL: Color = color!(60, 42, 27, 0, 0, 0, 0, false);
    pub const OGRE: Color = color!(60, 25, 25, 0, 0, 0, 0, false);
    pub const EEL: Color = color!(30, 12, 12, 0, 0, 0, 0, false);
    pub const GOBLIN_CONJURER: Color = color!(67, 10, 100, 0, 0, 0, 0, false);
    pub const SPECTRAL_BLADE: Color = color!(15, 15, 60, 0, 0, 70, 50, true);
    pub const SPECTRAL_IMAGE: Color = color!(13, 0, 0, 25, 0, 0, 0, true);
    pub const TOAD: Color = color!(40, 65, 30, 0, 0, 0, 0, false);
    pub const TROLL: Color = color!(40, 60, 15, 0, 0, 0, 0, false);
    pub const CENTIPEDE: Color = color!(75, 25, 85, 0, 0, 0, 0, false);
    pub const DRAGON: Color = color!(20, 80, 15, 0, 0, 0, 0, false);
    pub const KRAKEN: Color = color!(100, 55, 55, 0, 0, 0, 0, false);
    pub const SALAMANDER: Color = color!(40, 10, 0, 8, 5, 0, 0, true);
    pub const PIXIE: Color = color!(60, 60, 60, 40, 40, 40, 0, true);
    pub const DAR_PRIESTESS: Color = color!(0, 50, 50, 0, 0, 0, 0, false);
    pub const DAR_MAGE: Color = color!(50, 50, 0, 0, 0, 0, 0, false);
    pub const WRAITH: Color = color!(66, 66, 25, 0, 0, 0, 0, false);
    pub const PINK_JELLY: Color = color!(100, 40, 40, 5, 5, 5, 20, true);
    pub const WORM: Color = color!(80, 60, 40, 0, 0, 0, 0, false);
    pub const SENTINEL: Color = color!(3, 3, 30, 0, 0, 10, 0, true);
    pub const GOBLIN_MYSTIC: Color = color!(10, 67, 100, 0, 0, 0, 0, false);
    pub const IFRIT: Color = color!(50, 10, 100, 75, 0, 20, 0, true);
    pub const PHOENIX: Color = color!(100, 0, 0, 0, 100, 0, 0, true);

    // light colors

    pub const TORCH_LIGHT: Color = color!(75, 38, 15, 0, 15, 7, 0, true);
    pub const HAUNTED_TORCH: Color = color!(75, 20, 40, 30, 10, 0, 0, true);
    pub const HAUNTED_TORCH_LIGHT: Color = color!(67, 10, 10, 20, 4, 0, 0, true);
    pub const IFRIT_LIGHT: Color = color!(0, 10, 150, 100, 0, 100, 0, true);
    pub const UNICORN_LIGHT: Color = color!(-50, -50, -50, 250, 250, 250, 0, true);
    pub const WISP_LIGHT: Color = color!(75, 100, 250, 33, 10, 0, 0, true);
    pub const SUMMONED_IMAGE_LIGHT: Color = color!(200, 0, 75, 0, 0, 0, 0, true);
    pub const SPECTRAL_BLADE_LIGHT: Color = color!(40, 0, 230, 0, 0, 0, 0, true);
    pub const ECTOPLASM_LIGHT: Color = color!(23, 10, 28, 13, 0, 13, 3, false);
    pub const EXPLOSION: Color = color!(10, 8, 2, 0, 2, 2, 0, true);
    pub const EXPLOSIVE_AURA: Color = color!(2000, 0, -1000, 200, 200, 0, 0, true);
    pub const SACRIFICE_TARGET: Color = color!(100, -100, -300, 0, 100, 100, 0, true);
    pub const DART_FLASH: Color = color!(500, 500, 500, 0, 2, 2, 0, true);
    pub const LICH_LIGHT: Color = color!(-50, 80, 30, 0, 0, 20, 0, true);
    pub const FORCE_FIELD_LIGHT: Color = color!(10, 10, 10, 0, 50, 50, 0, true);
    pub const CRYSTAL_WALL_LIGHT: Color = color!(10, 10, 10, 0, 0, 50, 0, true);
    pub const SUN_LIGHT: Color = color!(100, 100, 75, 0, 0, 0, 0, false);
    pub const FUNGUS_FOREST_LIGHT: Color = color!(30, 40, 60, 0, 0, 0, 40, true);
    pub const FUNGUS_TRAMPLED_LIGHT: Color = color!(10, 10, 10, 0, 50, 50, 0, true);
    pub const RED_FLASH: Color = color!(100, 10, 10, 0, 0, 0, 0, false);
    pub const DARKNESS_PATCH: Color = color!(-10, -10, -10, 0, 0, 0, 0, false);
    pub const DARKNESS_CLOUD: Color = color!(-20, -20, -20, 0, 0, 0, 0, false);
    pub const MAGIC_MAP_FLASH: Color = color!(60, 20, 60, 0, 0, 0, 0, false);
    pub const SENTINEL_LIGHT: Color = color!(20, 20, 120, 10, 10, 60, 0, true);
    pub const TELEPATHY: Color = color!(30, 30, 130, 0, 0, 0, 0, false);
    pub const CONFUSION_LIGHT: Color = color!(10, 10, 10, 10, 10, 10, 0, true);
    pub const PORTAL_ACTIVATE_LIGHT: Color = color!(300, 400, 500, 0, 0, 0, 0, true);
    pub const DESCENT_LIGHT: Color = color!(20, 20, 70, 0, 0, 0, 0, false);
    pub const ALGAE_BLUE_LIGHT: Color = color!(20, 15, 50, 0, 0, 0, 0, false);
    pub const ALGAE_GREEN_LIGHT: Color = color!(15, 50, 20, 0, 0, 0, 0, false);

    // flare colors
    pub const SCROLL_PROTECTION: Color = color!(375, 750, 0, 0, 0, 0, 0, true);
    pub const SCROLL_ENCHANTMENT: Color = color!(250, 225, 300, 0, 0, 450, 0, true);
    pub const POTION_STRENGTH: Color = color!(1000, 0, 400, 600, 0, 0, 0, true);
    pub const EMPOWERMENT_FLASH: Color = color!(500, 1000, 600, 0, 500, 0, 0, true);
    pub const GENERIC_FLASH: Color = color!(800, 800, 800, 0, 0, 0, 0, false);
    pub const SUMMONING_FLASH: Color = color!(0, 0, 0, 600, 0, 1200, 0, true);
    pub const FIRE_FLASH: Color = color!(750, 225, 0, 100, 50, 0, 0, true);
    pub const EXPLOSION_FLARE: Color = color!(10000, 6000, 1000, 0, 0, 0, 0, false);
    pub const QUIETUS_FLASH: Color = color!(0, -1000, -200, 0, 0, 0, 0, true);
    pub const SLAYING_FLASH: Color = color!(-1000, -200, 0, 0, 0, 0, 0, true);

    // pub const multipliers
    pub const COLOR_DIM25: Color = color!(25, 25, 25, 25, 25, 25, 25, false);
    pub const COLOR_MULTIPLIER100: Color = color!(100, 100, 100, 100, 100, 100, 100, false);
    pub const MEMORY: Color = color!(25, 25, 50, 20, 20, 20, 0, false);
    pub const MEMORY_OVERLAY: Color = color!(25, 25, 50, 0, 0, 0, 0, false);
    pub const MAGIC_MAP: Color = color!(60, 20, 60, 60, 20, 60, 0, false);
    pub const CLAIRVOYANCE: Color = color!(50, 90, 50, 50, 90, 50, 66, false);
    pub const TELEPATHY_MULTIPLIER: Color = color!(30, 30, 130, 30, 30, 130, 66, false);
    pub const OMNISCIENCE: Color = color!(140, 100, 60, 140, 100, 60, 90, false);
    pub const BASIC_LIGHT: Color = color!(180, 180, 180, 180, 180, 180, 180, false);

    // blood colors
    pub const HUMAN_BLOOD: Color = color!(60, 20, 10, 15, 0, 0, 15, false);
    pub const INSECT_BLOOD: Color = color!(10, 60, 20, 0, 15, 0, 15, false);
    pub const VOMIT: Color = color!(60, 50, 5, 0, 15, 15, 0, false);
    pub const URINE: Color = color!(70, 70, 40, 0, 0, 0, 10, false);
    pub const METHANE: Color = color!(45, 60, 15, 0, 0, 0, 0, false);

    // gas colors
    pub const POISON_GAS: Color = color!(75, 25, 85, 0, 0, 0, 0, false);
    pub const CONFUSION_GAS: Color = color!(60, 60, 60, 40, 40, 40, 0, true);

    // interface colors
    pub const ITEM: Color = color!(100, 95, -30, 0, 0, 0, 0, false);
    pub const BLUE_BAR: Color = color!(15, 10, 50, 0, 0, 0, 0, false);
    pub const RED_BAR: Color = color!(45, 10, 15, 0, 0, 0, 0, false);
    pub const HILITE: Color = color!(100, 100, 0, 0, 0, 0, 0, false);
    pub const INTERFACE_BOX: Color = color!(7, 6, 15, 0, 0, 0, 0, false);
    pub const INTERFACE_BUTTON: Color = color!(18, 15, 38, 0, 0, 0, 0, false);
    pub const BUTTON_HOVER: Color = color!(100, 70, 40, 0, 0, 0, 0, false);
    pub const TITLE_BUTTON: Color = color!(23, 15, 30, 0, 0, 0, 0, false);

    pub const PLAYER_INVISIBLE: Color = color!(20, 20, 30, 0, 0, 80, 0, true);
    pub const PLAYER_IN_LIGHT: Color = color!(100, 90, 30, 0, 0, 0, 0, false);
    pub const PLAYER_IN_SHADOW: Color = color!(60, 60, 100, 0, 0, 0, 0, false);
    pub const PLAYER_IN_DARKNESS: Color = color!(30, 30, 65, 0, 0, 0, 0, false);

    pub const IN_LIGHT_MULTIPLIER: Color = color!(150, 150, 75, 150, 150, 75, 100, true);
    pub const IN_DARKNESS_MULTIPLIER: Color = color!(66, 66, 120, 66, 66, 120, 66, true);

    pub const GOOD_MESSAGE: Color = color!(60, 50, 100, 0, 0, 0, 0, false);
    pub const BAD_MESSAGE: Color = color!(100, 50, 60, 0, 0, 0, 0, false);
    pub const ADVANCEMENT_MESSAGE: Color = color!(50, 100, 60, 0, 0, 0, 0, false);
    pub const ITEM_MESSAGE: Color = color!(100, 100, 50, 0, 0, 0, 0, false);
    pub const FLAVOR_TEXT: Color = color!(50, 40, 90, 0, 0, 0, 0, false);
    pub const BACKGROUND_MESSAGE: Color = color!(60, 20, 70, 0, 0, 0, 0, false);

    pub const SUPER_VICTORY: Color = color!(150, 100, 300, 0, 0, 0, 0, false);

    pub const FLAME_SOURCE: Color = color!(20, 7, 7, 60, 40, 40, 0, true); // 8
    pub const FLAME_SOURCE_SECONDARY: Color = color!(7, 2, 0, 10, 0, 0, 0, true);

    pub const FLAME_TITLE: Color = color!(0, 0, 0, 9, 9, 15, 0, true);

    pub const WHITE: Color = color!(100, 100, 100, 0, 0, 0, 0, false);
    pub const GRAY: Color = color!(50, 50, 50, 0, 0, 0, 0, false);
    pub const DARK_GRAY: Color = color!(30, 30, 30, 0, 0, 0, 0, false);
    pub const VERY_DARK_GRAY: Color = color!(15, 15, 15, 0, 0, 0, 0, false);
    pub const BLACK: Color = color!(0, 0, 0, 0, 0, 0, 0, false);
    pub const YELLOW: Color = color!(100, 100, 0, 0, 0, 0, 0, false);
    pub const DARK_YELLOW: Color = color!(50, 50, 0, 0, 0, 0, 0, false);
    pub const TEAL: Color = color!(30, 100, 100, 0, 0, 0, 0, false);
    pub const PURPLE: Color = color!(100, 0, 100, 0, 0, 0, 0, false);
    pub const DARK_PURPLE: Color = color!(50, 0, 50, 0, 0, 0, 0, false);
    pub const BROWN: Color = color!(60, 40, 0, 0, 0, 0, 0, false);
    pub const GREEN: Color = color!(0, 100, 0, 0, 0, 0, 0, false);
    pub const DARK_GREEN: Color = color!(0, 50, 0, 0, 0, 0, 0, false);
    pub const ORANGE: Color = color!(100, 50, 0, 0, 0, 0, 0, false);
    pub const DARK_ORANGE: Color = color!(50, 25, 0, 0, 0, 0, 0, false);
    pub const BLUE: Color = color!(0, 0, 100, 0, 0, 0, 0, false);
    pub const DARK_BLUE: Color = color!(0, 0, 50, 0, 0, 0, 0, false);
    pub const DARK_TURQUOISE: Color = color!(0, 40, 65, 0, 0, 0, 0, false);
    pub const LIGHT_BLUE: Color = color!(40, 40, 100, 0, 0, 0, 0, false);
    pub const PINK: Color = color!(100, 60, 66, 0, 0, 0, 0, false);
    pub const DARK_PINK: Color = color!(50, 30, 33, 0, 0, 0, 0, false);
    pub const RED: Color = color!(100, 0, 0, 0, 0, 0, 0, false);
    pub const DARK_RED: Color = color!(50, 0, 0, 0, 0, 0, 0, false);
    pub const TAN: Color = color!(80, 67, 15, 0, 0, 0, 0, false);
    // tile colors
    pub const RAINBOW: Color = color!(-70, -70, -70, 170, 170, 170, 0, true);

    pub fn new() -> Self {
        Color { red: 0,
                green: 0,
                blue: 0,
                red_rand: 0,
                green_rand: 0,
                blue_rand: 0,
                rand: 0,
                shimmer: false }
    }
}
