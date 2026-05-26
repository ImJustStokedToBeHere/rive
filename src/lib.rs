#![cfg_attr(debug_assertions,
            allow(dead_code, unused_imports, unused_variables, unused_assignments))]
#![feature(iter_collect_into,
           unboxed_closures,
           fn_traits,
           ip,
           trait_alias,
           addr_parse_ascii,
           btree_cursors,
           result_option_map_or_default,
           string_into_chars,
           trim_prefix_suffix,
           map_try_insert,
           reentrant_lock,
           hasher_prefixfree_extras,
           const_trait_impl,
           associated_type_defaults)]

// pub mod bencode;
pub mod display;
pub mod dungeon;
pub mod engine;
pub mod grid;
pub mod item;
pub mod macros;
pub mod math;
pub mod recording;
pub mod utils;

pub type ShortInt = i16;
