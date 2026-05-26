#[macro_export]
macro_rules! bit {
    ($N: literal) => {
        1 << $N
    };
}

#[macro_export]
macro_rules! color {
    ($N1: literal, $N2: literal, $N3: literal, $N4: literal, $N5: literal, $N6: literal, $N7: literal, $N8: literal) => {
        Color { red: $N1,
                green: $N2,
                blue: $N3,
                red_rand: $N4,
                green_rand: $N5,
                blue_rand: $N6,
                rand: $N7,
                shimmer: $N8 }
    };
}

#[macro_export]
macro_rules! rgb {
    ($N1: literal, $N2: literal, $N3: literal) => {
        Color { red: $N1,
                green: $N2,
                blue: $N3,
                red_rand: 0,
                green_rand: 0,
                blue_rand: 0,
                rand: 0,
                shimmer: false }
    };
}

#[macro_export]
macro_rules! ifthen {
    ($B: expr, $THEN: expr, $ELSE: expr) => {
        if $B { $THEN } else { $ELSE }
    };
}

// Source - https://stackoverflow.com/a
// Posted by Veedrac, modified by community. See post 'Timeline' for change history
// Retrieved 2026-01-14, License - CC BY-SA 4.0
#[macro_export]
macro_rules! fn_name {
    () => {{
        fn f() {}
        fn type_name_of<T>(_: T) -> &'static str {
            std::any::type_name::<T>()
        }
        let name = type_name_of(f);
        name.strip_suffix("::f").unwrap()
    }};
}

#[macro_export]
macro_rules! tile_blueprint {
    ($TILETYPE: expr, $GLYPH: expr, $FORE: expr, $BACK: expr, $DRAW: expr, $IGNITE_CHANCE: expr, 
        $ACT: expr, $DISCO: expr, $PROMO: expr, $PROMO_CHANCE: expr,
    $GLOW_LIGHT: expr, $TERR_FLAGS: expr, $MECH_FLAGS: expr, $DESC: literal, $FLAV: literal) => {
        ($TILETYPE,
         TileTypeBlueprint { glyph: $GLYPH,
                             fore: $FORE,
                             back: $BACK,
                             draw_prio: $DRAW,
                             ignition_chance: $IGNITE_CHANCE,
                             activation_effect_type: $ACT,
                             discovered_effect_type: $DISCO,
                             promotion_spawn_type: $PROMO,
                             promote_chance: $PROMO_CHANCE,
                             glow_light: $GLOW_LIGHT,
                             terr_flags: $TERR_FLAGS,
                             terr_mech_flags: $MECH_FLAGS,
                             desc: $DESC,
                             flavor_txt: $FLAV })
    };
}

pub use bit;
pub use color;
pub use fn_name;
pub use ifthen;
pub use rgb;
