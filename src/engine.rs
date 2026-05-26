use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;

use bitflags::bitflags;

use crate::bit;
use crate::display::ScreenDisplayBuffer;
use crate::display::ScreenDisplaybuffer;
use crate::item::ItemId;
use crate::math::RandGen;
use crate::math::RngCtx;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Hash)]
pub struct Version {
    pub major: i32,
    pub minor: i32,
    pub patch: i32
}

impl Default for Version {
    fn default() -> Self {
        Self { major: Default::default(),
               minor: Default::default(),
               patch: Default::default() }
    }
}

impl Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, Clone)]
pub struct GameplayModifiers {
    // deepest level in dungeon
    pub deepest_level: u8,
    // exit portal level first appears in
    pub exit_portal_level: u8,
    // scaling factor for depth-dependent features compared to plain 26 lvl dungeon
    pub depth_accelerator: u8,
    // min level in which resurrection and commutation altars appear
    pub min_altar_lvl: u8,
    // min level in which lava first appears
    pub min_lava_lvl: u8,
    // min level brimstone first appears
    pub min_brimstone_lvl: u8,
    // min lvl monster mutations start occuring at
    pub min_mutation_lvl: u8,
    // monster out of depth chance
    pub monster_out_of_depth_chance: u8,
    // extra items per lvl
    pub extra_items_per_lvl: u8,
    // lvl when gold generation begins to increase; is based on the amount of gold already generated
    pub gold_adjust_start_lvl: u8,
    // scaling factor for limiting number of machines generated so far, this is compared against the
    // current lvl depth
    pub machines_per_level_decrease_factor: u8,
    // offset for limiting number of machines generated so far
    pub machines_per_level_decrease_offset: u8,
    // scaling factor for incre
    pub machines_per_lvl_increase_factor: u8,
    // deepest lvl for bonus machine generation chance
    pub max_bonus_machine_gen_lvl: u8,
    // deepest lvl machines will be generated at
    pub max_machine_gen_lvl: u8,
    // player magical transference factor; this formula is (enchant lvl/magic_transference_factor);
    // used for healing and other over-time effects
    pub magic_transference_factor: u8,
    // on-hit hallucination duration
    pub on_hit_hallucination_duration: u8,
    // on-hit weaken duration
    pub on_hit_weaken_duration: u8,
    // on-hit mercy heal duration
    pub on_hit_mercy_heal_duration: u8,
    // on-hit mercy heal percentage
    pub on_hit_mercy_heal_percent: u8,
    // range min fall damage
    pub range_min_fall_damage: u8,
    // range max fall damage
    pub range_max_fall_damage: u8,
    // kills until weapon identified
    pub weapon_kills_to_auto_ident: u8,
    // turns to armor identified
    pub turns_to_armor_ident: u8,
    // turns to ring identified
    pub turns_to_ring_ident: u8
}

impl Default for GameplayModifiers {
    fn default() -> Self {
        Self { deepest_level: Default::default(),
               exit_portal_level: Default::default(),
               depth_accelerator: Default::default(),
               min_altar_lvl: Default::default(),
               min_lava_lvl: Default::default(),
               min_brimstone_lvl: Default::default(),
               min_mutation_lvl: Default::default(),
               monster_out_of_depth_chance: Default::default(),
               extra_items_per_lvl: Default::default(),
               gold_adjust_start_lvl: Default::default(),
               machines_per_level_decrease_factor: Default::default(),
               machines_per_level_decrease_offset: Default::default(),
               machines_per_lvl_increase_factor: Default::default(),
               max_bonus_machine_gen_lvl: Default::default(),
               max_machine_gen_lvl: Default::default(),
               magic_transference_factor: Default::default(),
               on_hit_hallucination_duration: Default::default(),
               on_hit_weaken_duration: Default::default(),
               on_hit_mercy_heal_duration: Default::default(),
               on_hit_mercy_heal_percent: Default::default(),
               range_min_fall_damage: Default::default(),
               range_max_fall_damage: Default::default(),
               weapon_kills_to_auto_ident: Default::default(),
               turns_to_armor_ident: Default::default(),
               turns_to_ring_ident: Default::default() }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum GameMode {
    #[default]
    Normal,
    Wizard,
    Ez
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RingBonusStats {
    clairvoyance: i16,
    stealth: i16,
    regen: i16,
    light_multiplier: i16,
    awareness_bonus: i16,
    transference: i16,
    wisdom: i16,
    reaping: i16
}

#[derive(Debug, Clone, Default)]
pub struct PlayerCharacter {
    weapon: Option<ItemId>,
    armor: Option<ItemId>,
    left_ring: Option<ItemId>,
    right_ring: Option<ItemId>,
    swapped_in: Option<ItemId>,
    swapped_out: Option<ItemId>,
    ring_bonus: RingBonusStats,
    gold: u32
}

impl PlayerCharacter {
    pub fn new() -> Self {
        Default::default()
    }
}

#[derive(Debug, Clone, Default)]
pub struct PlayerState {
    pub character: PlayerCharacter,
    pub mode: GameMode,
    pub cur_lvl: i16,
    pub deepest_lvl: i16,
    pub turn_num: u32,
    pub disturbed: bool,
    pub game_in_progress: bool,
    pub game_ended: bool,
    pub high_score_saved: bool
}

impl PlayerState {
    pub fn new() -> Self {
        Default::default()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub enum EngineMode {
    #[default]
    PlayerControl,
    Playback
}

pub struct Engine {
    pub mode: EngineMode,
    pub player: Rc<RefCell<PlayerState>>,
    pub ver_str: String,
    pub seed: u64,
    pub gameplay: GameplayModifiers,
    pub rng: Rc<RefCell<RandGen>>,
    pub runtime_flags: RuntimeFlags,
    pub screen_buffer: RefCell<ScreenDisplayBuffer>
}

scoped_tls::scoped_thread_local!(static ENGINE: Engine);

pub fn with_engine<R, F>(f: F) -> R
    where F: FnOnce(&Engine) -> R
{
    ENGINE.with(f)
}

impl Default for Engine {
    fn default() -> Self {
        Self { mode: Default::default(),
               player: Default::default(),
               ver_str: Default::default(),
               seed: Default::default(),
               gameplay: Default::default(),
               runtime_flags: RuntimeFlags::empty(),
               rng: Rc::new(RefCell::new(RandGen::from_seed(None))),
               screen_buffer: ScreenDisplaybuffer::default() }
    }
}

impl Engine {
    pub fn new(ver: String,
               dungeon_seed: u64,
               rng_seed: Option<u64>,
               modifiers: &GameplayModifiers,
               runtime_flags: RuntimeFlags)
               -> Self {
        Self { player: Rc::new(RefCell::new(PlayerState::new())),
               mode: EngineMode::PlayerControl,
               ver_str: ver,
               seed: dungeon_seed,
               rng: Rc::new(RefCell::new(RandGen::from_seed(rng_seed))),
               gameplay: modifiers.clone(),
               screen_buffer: RefCell::new(ScreenDisplayBuffer::default()),
               runtime_flags }
    }

    pub fn get_current_lvl() -> i16 {
        with_engine(|engine| engine.player.borrow().cur_lvl)
    }

    pub fn player_state_handle() -> Rc<RefCell<PlayerState>> {
        with_engine(|engine| engine.player.clone())
    }

    pub fn random_range(min: i64, max: i64) -> i64 {
        with_engine(|engine| engine.rng.borrow_mut().rand_range(min, max))
    }

    pub fn get_rng_ctx() -> [RngCtx; 2] {
        with_engine(|engine| engine.rng.borrow().get_ctx_clone())
    }

    pub fn rand_64() -> u64 {
        with_engine(|engine| engine.rng.borrow_mut().rand_64())
    }

    pub fn random_range_short(min: i16, max: i16) -> i16 {
        with_engine(|engine| engine.rng.borrow_mut().rand_range_short(min, max))
    }

    pub fn runtime_flag_set(mask: RuntimeFlags) -> bool {
        with_engine(|engine| engine.runtime_flags.intersects(mask))
    }

    pub fn create_global_engine_then<R>(f: impl FnOnce() -> R) -> R {
        assert!(
                !ENGINE.is_set(),
                "engine should never be overwritten! \
         Use another thread if you need another engine"
        );
        let engine = Engine::default();
        ENGINE.set(&engine, f)
    }

    pub fn set_global_engine_then<R>(session_globals: &Engine, f: impl FnOnce() -> R) -> R {
        assert!(
                !ENGINE.is_set(),
                "engine should never be overwritten! \
         Use another thread if you need another engine"
        );
        ENGINE.set(session_globals, f)
    }

    /// No source map.
    pub fn create_engine_if_not_set_then<R, F>(f: F) -> R
        where F: FnOnce(&Engine) -> R
    {
        if !ENGINE.is_set() {
            let engine_globals = Engine::default();
            ENGINE.set(&engine_globals, || ENGINE.with(f))
        } else {
            ENGINE.with(f)
        }
    }

    #[inline]
    pub fn with_global_engine<R, F>(f: F) -> R
        where F: FnOnce(&Engine) -> R
    {
        ENGINE.with(f)
    }

    /// Default edition, no source map.
    pub fn create_default_engine_then<R>(f: impl FnOnce() -> R) -> R {
        Self::create_global_engine_then(f)
    }

    pub fn player_state_hnd(&self) -> Rc<RefCell<PlayerState>> {
        self.player.clone()
    }
}

bitflags! {
   pub struct RuntimeFlags : u8 {
        const None = 0;
        const InspectLevelGen = bit!(0);
    }
}
