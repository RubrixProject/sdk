//! Does on request what a game must not do. Only for tests of the engine.
//!
//! The argument says what and when: `loop in start`, `panic in tick 5`, `grow in migrate`.
//! A player can ask too: the button with the number of a fault.
//!
//! `odd things` fills a table with things that cannot be shown, and `odd things 1000000` with as
//! many rows. `huge things 1000` puts as many walls behind each other, and each of them fills the
//! whole picture. The game itself does nothing wrong then.
//!
//! `storm of bodies 1000000` makes so many of them with absurd sizes, places and speeds. `storm of wishes 100000` asks
//! that many questions in every tick, wants as many sounds and effects, and fills the screen with words.
use bytemuck::TransparentWrapper;
use game_interface::RowId;
use sdk::prelude::*;

const FAULTS: [(&str, fn()); 6] =
    [("loop", endless), ("panic", give_up), ("recurse", dig), ("grow", eat), ("flood", talk), ("abort", stop)];

#[table(saved)]
pub struct Plan {
    pub fault: u8,
    pub in_migrate: bool,
    pub tick: u64,
}

/// Pressing one of these causes the fault with the same place in the list.
const BUTTONS: [Button; 6] = [Button::ONE, Button::TWO, Button::THREE, Button::FOUR, Button::FIRST, Button::SECOND];

/// All numbers are equal after every complete tick. If they are not, a half-finished tick got out.
#[table(saved)]
pub struct Number {
    pub value: u32,
}

/// Something to show, with every mark.
#[table]
pub struct Thing {
    #[field(position)]
    pub place: Vec3,
    #[field(rotation)]
    pub turn: Quat,
    #[field(scale)]
    pub size: Vec3,
    #[field(look)]
    pub look: Asset,
    #[field(colour)]
    pub colour: Colour,
    #[field(jump)]
    pub jumps: u8,
}

/// Something with a body, and every mark of one.
#[table]
pub struct Stone {
    #[field(position)]
    pub place: Vec3,
    #[field(rotation)]
    pub turn: Quat,
    #[field(scale)]
    pub size: Vec3,
    #[field(look)]
    pub look: Asset,
    #[field(body)]
    pub body: Body,
    #[field(velocity)]
    pub speed: Vec3,
    #[field(spin)]
    pub spin: Vec3,
    #[field(walk)]
    pub walk: Vec3,
    #[field(mass)]
    pub mass: f32,
    #[field(friction)]
    pub friction: f32,
    #[field(bounce)]
    pub bounce: f32,
    #[field(touch)]
    pub touch: bool,
}

#[table]
pub struct Shout {
    #[field(words)]
    pub words: Text<64>,
    #[field(screen)]
    pub place: Vec2,
    #[field(size)]
    pub size: f32,
}

#[table]
pub struct Eyes {
    #[field(follow)]
    pub stone: Id<Stone>,
    #[field(distance)]
    pub distance: f32,
}

/// One row: how many wishes there are in every tick.
#[table]
pub struct Storm {
    pub wishes: u32,
}

#[game]
pub struct Faulty {
    plan: Table<Plan>,
    numbers: Table<Number>,
    things: Table<Thing>,
    stones: Table<Stone>,
    shouts: Table<Shout>,
    eyes: Table<Eyes>,
    storm: Table<Storm>,
}

impl Game for Faulty {
    fn start(&mut self, world: &mut World) {
        for _ in 0..100 {
            self.numbers.insert(Number { value: 0 });
        }
        if let Some(rows) = world.argument().strip_prefix("odd things") {
            let rows = rows.trim().parse().unwrap_or(ODD.len());
            let good = |n| Thing { place: vec3((n % 1000) as f32, 0.0, (n / 1000) as f32), ..Thing::default() };
            (0..rows).for_each(|n| _ = self.things.insert(ODD[n % ODD.len()](good(n), world.random())));
        }
        if let Some(rows) = world.argument().strip_prefix("huge things") {
            // The nearest one is the last, so that no wall hides the next one while they are drawn.
            let wall = |n| Thing { place: vec3(0.0, 0.0, -3000.0 + 0.1 * n as f32), size: WALL, ..Thing::default() };
            (0..rows.trim().parse().unwrap_or(1000)).for_each(|n: u32| _ = self.things.insert(wall(n)));
        }
        if let Some(rows) = world.argument().strip_prefix("storm of bodies") {
            self.eyes.insert(Eyes { distance: f32::MAX, ..Eyes::default() });
            (0..rows.trim().parse().unwrap_or(1000)).for_each(|_: u32| _ = self.stones.insert(stone(world.random())));
        }
        if let Some(wishes) = world.argument().strip_prefix("storm of wishes") {
            let wishes = wishes.trim().parse().unwrap_or(1000);
            self.eyes.insert(Eyes::default());
            (0..100).for_each(|_| _ = self.stones.insert(stone(world.random())));
            (0..2000).for_each(|_| _ = self.shouts.insert(Shout::default()));
            self.storm.insert(Storm { wishes });
        }
        let (what, when) = world.argument().split_once(" in ").unwrap_or(("", ""));
        let Some(fault) = FAULTS.iter().position(|(name, _)| *name == what) else { return };
        if when == "start" {
            FAULTS[fault].1();
        }
        let tick = when.strip_prefix("tick ").and_then(|n| n.parse().ok()).unwrap_or(u64::MAX);
        self.plan.insert(Plan { fault: fault as u8, in_migrate: when == "migrate", tick });
    }

    fn tick(&mut self, world: &mut World) {
        let planned = self.plan.iter().find(|(_, p)| p.tick == world.tick()).map(|(_, p)| usize::from(p.fault));
        let pressed = BUTTONS.iter().position(|b| world.players().iter().any(|p| p.holds(*b)));
        let count = self.numbers.len();
        for (n, value) in self.numbers.columns_mut().value.iter_mut().enumerate() {
            if n == count / 2
                && let Some(fault) = planned.or(pressed)
            {
                FAULTS[fault].1();
            }
            *value += 1;
        }
        self.rage(world);
        if self.things.columns().size.first() == Some(&WALL) {
            return;
        }
        // Everything odd happens to everything, now and then.
        let random = world.random();
        for _ in 0..self.things.len().min(100) {
            let row = random.below(self.things.len() as u32) as usize;
            let odd = ODD[random.below(ODD.len() as u32) as usize];
            let new = odd(self.things.remove_row(row), random);
            let id = self.things.insert(new);
            let other = random.below(self.things.len() as u32) as usize;
            self.things.columns_mut().size[other] = new.size;
            self.things.columns_mut().place[other] = new.place;
            self.things.columns_mut().jumps[other] = random.below(2) as u8;
            if let Some(thing) = self.things.get_mut(id) {
                *thing.look = Asset(random.below(12).into());
            }
        }
    }

    fn migrate(&mut self, _old: &Old<'_>, _world: &mut World) {
        for (_, plan) in self.plan.iter().filter(|(_, p)| p.in_migrate) {
            FAULTS[usize::from(plan.fault)].1();
        }
    }
}

impl Faulty {
    /// Whatever a storm does in a tick.
    fn rage(&mut self, world: &mut World) {
        for _ in 0..self.stones.len().min(100) {
            let row = world.random().below(self.stones.len() as u32) as usize;
            self.stones.remove_row(row);
            self.stones.insert(stone(world.random()));
        }
        for eyes in self.eyes.columns_mut().stone {
            *eyes = invented(world.random());
        }
        let Some((_, storm)) = self.storm.iter().next() else { return };
        if world.tick().is_multiple_of(2) {
            // Now and then the camera is in the middle of it all.
            self.stones.remove_row(0);
            let middle = self.stones.insert(Stone { body: Body::NONE, ..Stone::default() });
            self.eyes.columns_mut().stone.fill(middle);
        }
        for n in 0..storm.wishes {
            let r = world.random();
            let (place, other, size, past) = (anywhere(r), anywhere(r), odd_number(r), invented::<Stone>(r));
            let (sound, effect) = (Asset(r.below(12).into()), Asset(r.below(6).into()));
            world.cast(Cast::ball(size, place, other).past(past).number(n));
            world.look_around(n, place, size, u32::MAX);
            world.play_sound(sound, vec3(r_small(n), 1.0, r_small(n / 7)), 1.0);
            world.show_effect(effect, vec3(r_small(n), 1.0, r_small(n / 11)), if n % 2 == 0 { 1.0 } else { size });
        }
        let shouts = self.shouts.columns_mut();
        for ((words, place), size) in shouts.words.iter_mut().zip(shouts.place).zip(shouts.size) {
            let r = world.random();
            let letters: String = (0..20).filter_map(|_| char::from_u32(r.below(0x3000))).collect();
            *words = letters.as_str().into();
            *place = vec2(r.range(0.0..1.0), r.range(0.0..1.0));
            *size = if r.below(4) == 0 { odd_number(r) } else { r.range(0.01..1.0) };
        }
    }
}

/// A place in front of the camera.
fn r_small(n: u32) -> f32 {
    (n % 41) as f32 * 0.5 - 10.0
}

/// A row that may never have existed.
fn invented<T>(random: &mut Random) -> Id<T> {
    Id::wrap(RowId::new(random.below(200), random.below(300)))
}

fn odd_number(random: &mut Random) -> f32 {
    const ODD: [f32; 10] = [0.0, -1.0, 1e-40, 1e-6, 0.5, 1.0, 100.0, 1e9, 1e30, f32::MAX];
    ODD[random.below(ODD.len() as u32) as usize]
}

fn anywhere(random: &mut Random) -> Vec3 {
    let far = [1.0, 10.0, 1e4, 1e30][random.below(4) as usize];
    vec3(random.range(-far..far), random.range(-far..far), random.range(-far..far))
}

fn stone(random: &mut Random) -> Stone {
    // Half of them are close together and sound, so that there is something to calculate.
    if random.below(2) == 0 {
        let place = vec3(random.range(-20.0..20.0), random.range(0.0..20.0), random.range(-20.0..20.0));
        return Stone { place, speed: anywhere(random), touch: true, ..Stone::default() };
    }
    Stone {
        place: anywhere(random),
        turn: quat(random.range(-1.0..1.0), 0.0, random.range(-1.0..1.0), 0.1),
        size: vec3(odd_number(random), odd_number(random), odd_number(random)),
        look: Asset(random.below(10).into()),
        body: Body(random.below(8) as u8),
        speed: anywhere(random),
        spin: anywhere(random),
        walk: anywhere(random),
        mass: odd_number(random),
        friction: odd_number(random),
        bounce: odd_number(random),
        touch: random.below(2) == 0,
    }
}

const WALL: Vec3 = vec3(20_000.0, 20_000.0, 0.05);

/// Makes a thing odd. The first two leave it as it should be.
const ODD: [fn(Thing, &mut Random) -> Thing; 16] = [
    |thing, _| thing,
    |thing, random| Thing { place: thing.place + Vec3::Y * random.range(0.0..2.0), ..thing },
    |thing, _| Thing { look: Asset(77), ..thing },
    |thing, _| Thing { look: Asset(u64::MAX), ..thing },
    |thing, _| Thing { look: Asset::own(1), ..thing },
    |thing, _| Thing { look: Asset::NONE, ..thing },
    |thing, _| Thing { size: Vec3::ZERO, ..thing },
    |thing, _| Thing { size: vec3(1.0, -1.0, 1.0), ..thing },
    |thing, _| Thing { size: Vec3::splat(1e30), ..thing },
    |thing, _| Thing { size: Vec3::splat(f32::MAX), ..thing },
    |thing, _| Thing { size: vec3(1e-40, 1.0, 1.0), ..thing },
    |thing, _| Thing { turn: quat(0.0, 0.0, 0.0, 0.0), ..thing },
    |thing, _| Thing { turn: quat(1e30, 1e30, 0.0, 1e30), ..thing },
    |thing, _| Thing { place: Vec3::splat(1e30), ..thing },
    |thing, _| Thing { place: Vec3::splat(f32::MAX), ..thing },
    |thing, random| Thing { colour: Colour(u32::MAX), jumps: random.below(3) as u8, ..thing },
];

fn endless() {
    let mut n = 0u32;
    while core::hint::black_box(n) != 1 {
        n = n.wrapping_add(2);
    }
}
fn give_up() {
    let list = [1, 2, 3];
    let place = core::hint::black_box(7);
    log!("this never appears: {}", list[place]);
}
#[allow(unconditional_recursion)]
fn dig() {
    let room = core::hint::black_box([0u8; 256]);
    dig();
    core::hint::black_box(room);
}
fn eat() {
    let mut all = Vec::new();
    loop {
        all.push(core::hint::black_box(vec![1u8; 1 << 20]));
    }
}
fn talk() {
    for n in 0..200_000 {
        log!("line {n}");
    }
}
fn stop() {
    std::process::abort();
}
