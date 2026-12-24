//! What a game links against.
//!
//! A game is a struct with [tables](Table) and two functions. `start` runs once, `tick` runs a
//! fixed number of times per second:
//!
//! ```
//! use sdk::prelude::*;
//!
//! #[table(replicated, saved)]
//! struct Coin {
//!     #[field(position)]
//!     pos: Vec3,
//!     #[field(look, default = Asset::CYLINDER)]
//!     look: Asset,
//!     value: u32,
//! }
//!
//! #[game]
//! struct Arena {
//!     coins: Table<Coin>,
//! }
//!
//! impl Game for Arena {
//!     fn start(&mut self, world: &mut World) {
//!         for _ in 0..10 {
//!             let pos = vec3(world.random().range(-5.0..5.0), 0.0, world.random().range(-5.0..5.0));
//!             self.coins.insert(Coin { pos, value: 1, ..Coin::default() });
//!         }
//!     }
//!     fn tick(&mut self, world: &mut World) {
//!         for pos in self.coins.columns_mut().pos {
//!             pos.y += world.dt();
//!         }
//!     }
//! }
//! ```
//!
//! The engine sees the tables after every tick. It shows the rows that have a place and a look,
//! as [`Row`] explains. It saves the tables, sends them to players and keeps them when you change
//! your code, according to the marks `replicated` and `saved`.

mod body;
mod game;
mod input;
mod old;
mod random;
mod table;
mod value;
mod visible;
mod world;

#[doc(hidden)]
pub mod glue;
pub mod native;

pub use body::{Body, Found, Hit, Touch};
pub use game::Game;
pub use input::{Button, Input};
pub use old::{Old, OldTable};
pub use random::Random;
pub use sdk_macros::{game, table};
pub use table::{Id, Row, Rows, Table};
pub use value::{Asset, Text, Value, effects, sounds};
pub use visible::{Colour, angle_towards, direction_at};
pub use world::{Cast, Message, World};

/// Vectors and rotations. Their functions give the same result on every computer.
pub use glam;

/// Everything a game usually needs: `use sdk::prelude::*;`
pub mod prelude {
    pub use crate::{
        Asset, Body, Button, Cast, Colour, Found, Game, Hit, Id, Input, Message, Old, Random, Row, Table, Text, Touch,
        World, angle_towards, direction_at, effects, game, log, sounds, table, warn,
    };
    pub use glam::{Quat, Vec2, Vec3, quat, vec2, vec3};
}

/// Writes a line for the author of the game, like `println!`.
#[macro_export]
macro_rules! log {
    ($($text:tt)*) => { $crate::glue::log($crate::glue::Level::Info, ::core::format_args!($($text)*)) };
}

/// Like [`log!`], for something that is wrong but does not stop the game.
#[macro_export]
macro_rules! warn {
    ($($text:tt)*) => { $crate::glue::log($crate::glue::Level::Warning, ::core::format_args!($($text)*)) };
}
