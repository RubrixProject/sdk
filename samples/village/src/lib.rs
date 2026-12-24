//! A small village, first version. `examples/village_2.rs` is the same game after some work on it.
//! Load that one while this one runs, and the villagers keep their lives.
use sdk::prelude::*;

#[table(replicated, saved)]
pub struct Villager {
    pub pos: Vec3,
    pub health: u8,
    pub gold: u32,
    pub mood: f32,
    pub name: Text<8>,
    /// Which way it walks, in quarters of a circle.
    pub direction: i16,
}

#[table(replicated, saved)]
pub struct House {
    pub pos: Vec3,
    pub owner: Id<Villager>,
}

/// Things people tell each other. The second version has none.
#[table]
pub struct Rumour {
    pub age: u32,
}

#[game]
pub struct Village {
    villagers: Table<Villager>,
    houses: Table<House>,
    rumours: Table<Rumour>,
}

impl Game for Village {
    fn start(&mut self, world: &mut World) {
        for n in 0..20u8 {
            let pos = vec3(f32::from(n), 0.0, world.random().range(-5.0..5.0));
            let direction = i16::from(n % 4) - 1;
            let owner = self.villagers.insert(Villager {
                pos,
                health: 100 - n,
                gold: 1000 * u32::from(n),
                mood: 0.5,
                name: Text::from(["Ada", "Ben", "Cleo", "Zoë"][usize::from(n % 4)]),
                direction,
            });
            self.houses.insert(House { pos, owner });
        }
    }

    fn tick(&mut self, world: &mut World) {
        for gold in self.villagers.columns_mut().gold {
            *gold += 1;
        }
        // Every now and then somebody moves away and somebody else arrives.
        if world.tick().is_multiple_of(10) {
            let leaves = world.random().below(self.villagers.len() as u32) as usize;
            self.villagers.remove_row(leaves);
            self.villagers.insert(Villager { health: 77, name: Text::from("New"), ..Villager::default() });
            self.rumours.insert(Rumour { age: world.tick() as u32 });
        }
    }
}
