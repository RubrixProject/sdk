//! The smallest possible game: it counts its ticks.
use sdk::prelude::*;

#[table(saved)]
pub struct Counter {
    pub value: u32,
}

#[game]
pub struct Count {
    counters: Table<Counter>,
}

impl Game for Count {
    fn start(&mut self, _world: &mut World) {
        self.counters.insert(Counter { value: 0 });
    }
    fn tick(&mut self, _world: &mut World) {
        for value in self.counters.columns_mut().value {
            *value += 1;
        }
    }
}
