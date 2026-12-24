//! The second version of the village, with every kind of change.
use sdk::prelude::*;

// The table has a new name, so it needs its first one, or everybody would be gone.
#[table(replicated, saved, was = "Villager")]
pub struct Person {
    pub pos: Vec3,
    /// Was a whole number. All of them fit into f32, so the engine converts them.
    pub health: f32,
    /// Has a new name and a larger type.
    #[field(was = "gold")]
    pub coins: u64,
    /// New. Everybody starts with the default.
    #[field(default = 0.25)]
    pub hunger: f32,
    /// Longer than before.
    pub name: Text<16>,
    /// Was a number of quarters. The engine cannot know how to turn that into a vector, so
    /// `migrate` does it.
    pub direction: Vec2,
    // `mood` is gone, but `migrate` can still read it.
}

#[table(replicated, saved)]
pub struct House {
    pub pos: Vec3,
    pub owner: Id<Person>,
}

#[table(replicated)]
pub struct Tree {
    pub pos: Vec3,
}

#[game]
pub struct Village {
    people: Table<Person>,
    houses: Table<House>,
    trees: Table<Tree>,
    /// Not a table, so it is empty after a reload and has to be made again.
    #[scratch]
    hungry: Vec<Id<Person>>,
}

impl Game for Village {
    fn start(&mut self, _world: &mut World) {
        self.trees.insert(Tree { pos: Vec3::ZERO });
    }

    fn migrate(&mut self, old: &Old<'_>, world: &mut World) {
        let Some(villagers) = old.table("Villager") else { return };
        let person = self.people.columns_mut();
        if let Some(quarters) = villagers.column::<i16>("direction") {
            for (new, old) in person.direction.iter_mut().zip(quarters) {
                *new = Vec2::from_angle(f32::from(old) * core::f32::consts::FRAC_PI_2);
            }
        }
        if let Some(moods) = villagers.column::<f32>("mood") {
            for (hunger, mood) in person.hunger.iter_mut().zip(moods) {
                *hunger += 1.0 - mood;
            }
        }
        self.trees.insert(Tree { pos: Vec3::X });
        log!("{} people moved over in tick {}", self.people.len(), world.tick());
    }

    fn tick(&mut self, _world: &mut World) {
        let person = self.people.columns_mut();
        for (hunger, health) in person.hunger.iter_mut().zip(person.health) {
            *hunger += 0.01;
            if *hunger > 1.0 {
                *health -= 0.125;
            }
        }
        self.hungry.clear();
        self.hungry.extend(self.people.iter().filter(|(_, p)| p.hunger > 1.0).map(|(id, _)| id));
    }
}
