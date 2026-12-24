//! Runs a game inside a normal program, without WebAssembly and without a sandbox.
//!
//! Only for games you trust, which means your own: for tests, for comparing speeds, and later for
//! publishing a game as a program of its own. It works with the same inbox and the same tables as
//! the module does.

use crate::{
    Game, World,
    glue::{Call, DynTable},
};

/// One running game.
pub struct Instance<G> {
    game: G,
    world: World,
    inbox: Vec<u64>, // whole u64, because records start at multiples of 8
}

impl<G: Game> Default for Instance<G> {
    fn default() -> Self {
        Instance { game: G::default(), world: World::new(), inbox: Vec::new() }
    }
}

impl<G: Game> Instance<G> {
    /// Room for the next inbox. Its old content is gone.
    pub fn reserve(&mut self, bytes: usize) -> &mut [u8] {
        self.inbox.resize(bytes.div_ceil(8), 0);
        &mut bytemuck::cast_slice_mut(&mut self.inbox)[..bytes]
    }
    /// Runs one function of the game with the inbox that was written before.
    pub fn call(&mut self, call: Call, bytes: usize) {
        let inbox = &bytemuck::cast_slice(&self.inbox)[..bytes];
        crate::glue::run(&mut self.game, &mut self.world, call, inbox);
    }
    /// The commands of the last call, as records.
    pub fn commands(&self) -> &[u8] {
        self.world.commands()
    }
    pub fn table(&self, index: usize) -> &dyn DynTable {
        self.game.table(index)
    }
    pub fn table_count(&self) -> usize {
        G::SPECS.len()
    }
    /// What the engine reads from the section of a module.
    pub fn game(&self) -> &G {
        &self.game
    }
}
