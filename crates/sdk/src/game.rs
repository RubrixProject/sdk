use crate::{Old, World, glue::Tables};

/// The rules of a game. `#[game]` above the struct does the rest.
///
/// Every field of the struct is a [`Table`](crate::Table). Something the game can rebuild at any
/// time, such as a search grid, may be another type with `#[scratch]` above it. When you change
/// your code while the game runs, tables stay and scratch fields start with their default value.
///
/// The same inputs must give the same game. So take time and random numbers from [`World`], and do
/// not let the order of a `HashMap` decide anything.
pub trait Game: Tables + Default + 'static {
    /// Runs once, when a new game begins. Fill the tables here.
    fn start(&mut self, world: &mut World);

    /// Runs for every step. Read inputs, change tables, send commands.
    fn tick(&mut self, world: &mut World);

    /// Predict local movement from the visible tables. Only the local player's character
    /// is shown from this calculation. For games that need private state in their main
    /// tick, call just the movement rules here. Replays discard commands.
    fn predict(&mut self, world: &mut World) {
        self.tick(world);
    }

    /// Runs instead of `start` when the tables come from another version of your code.
    ///
    /// The tables are already filled: fields with the same name kept their values, new fields have
    /// their default. Only do here what that cannot know, for example calculate a new field from a
    /// removed one, or rebuild `#[scratch]` fields.
    fn migrate(&mut self, old: &Old<'_>, world: &mut World) {
        let _ = (old, world);
    }
}
