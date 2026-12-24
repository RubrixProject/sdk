//! The first version again, with tables and fields in another order, and faster gold.
//! Nothing is lost: names decide, not places.
use sdk::prelude::*;

#[table]
pub struct Rumour {
    pub age: u32,
}

#[table(replicated, saved)]
pub struct House {
    pub owner: Id<Villager>,
    pub pos: Vec3,
}

#[table(replicated, saved)]
pub struct Villager {
    pub name: Text<8>,
    pub direction: i16,
    pub mood: f32,
    pub gold: u32,
    pub health: u8,
    pub pos: Vec3,
}

#[game]
pub struct Village {
    rumours: Table<Rumour>,
    houses: Table<House>,
    villagers: Table<Villager>,
}

impl Game for Village {
    fn start(&mut self, _world: &mut World) {}
    fn tick(&mut self, _world: &mut World) {
        for gold in self.villagers.columns_mut().gold {
            *gold += 100;
        }
    }
}
