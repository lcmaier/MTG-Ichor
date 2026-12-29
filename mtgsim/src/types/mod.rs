/// Declares an enum of unit variants with a `COUNT` counted off the same
/// list, so a new variant moves the count with no second edit. Stable Rust
/// has no variant count (`std::mem::variant_count` is nightly-only).
///
/// `counted_enum! { pub enum Light { Red, Amber, Green, } }` expands to that
/// enum as written, plus `impl Light { pub const COUNT: usize = [Light::Red,
/// Light::Amber, Light::Green].len(); }`, which the compiler evaluates to 3,
/// and `ALL`, those variants in declaration order. Each variant needs its
/// trailing comma, and may carry doc comments.
///
/// Defined here, above the `mod` lines, so every module in `types` has it in
/// scope: a `macro_rules!` is visible only after its definition.
macro_rules! counted_enum {
    ($(#[$attr:meta])* $vis:vis enum $name:ident { $($(#[$variant_attr:meta])* $variant:ident,)+ }) => {
        $(#[$attr])*
        $vis enum $name {
            $($(#[$variant_attr])* $variant,)+
        }

        impl $name {
            /// How many variants there are.
            pub const COUNT: usize = [$($name::$variant),+].len();
            /// Every variant, in declaration order.
            pub const ALL: [$name; $name::COUNT] = [$($name::$variant),+];
        }
    };
}
pub(crate) use counted_enum;

pub mod ids;
pub mod colors;
pub mod mana;
pub mod card_types;
pub mod zones;
pub mod keywords;
pub mod keyword_actions;
pub mod costs;
pub mod counters;
pub mod effects;
pub mod replacement;
pub mod restriction;
pub mod cost_modification;
pub mod triggers;
pub mod history;
