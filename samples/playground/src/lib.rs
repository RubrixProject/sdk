//! People walk, jump and climb through a course, collect coins, and push and throw what lies around. When the last coin
//! is found, a line on the screen says how long it took.
//!
//! W A S D or the left stick walks, Shift runs, Space jumps. E takes the thing in front of you and puts it down, the
//! left mouse button throws it, or a ball if you hold nothing. The right one looks through the eyes of the figure and
//! back, and 1 starts again.
//!
//! The argument `bodies=1000` puts so many more things into the yard, for measurements.
use sdk::prelude::*;

mod course;

const WALK: f32 = 4.0;
const RUN: f32 = 7.0;
/// Upwards, in metres per second. Enough for a height of 1.5 metres.
const JUMP: f32 = 5.5;
/// Whoever presses the button a moment too early jumps too, so many seconds later at most.
const EARLY: f32 = 0.1;
const THROW: f32 = 14.0;
/// Things are held so far in front of the eyes.
const REACH: f32 = 1.5;
const EYES: Vec3 = vec3(0.0, 1.6, 0.0);
/// A camera behind somebody looks over their head, so that they do not hide what is in front of them.
const OVER_HEAD: Vec3 = vec3(0.0, 2.3, 0.0);
/// The oldest thrown ball disappears when there are more.
const MOST_BALLS: usize = 60;

const PEOPLE: [Colour; 4] = [Colour(0xf28c38), Colour(0x4c9be8), Colour(0x7bc950), Colour(0xd46bc4)];

#[table(replicated, important, saved)]
pub struct Person {
    #[field(position)]
    pub pos: Vec3,
    #[field(rotation)]
    pub angle: f32,
    #[field(look, default = Asset::FIGURE)]
    pub look: Asset,
    #[field(colour)]
    pub colour: Colour,
    #[field(body, default = Body::CHARACTER)]
    pub body: Body,
    #[field(velocity)]
    pub speed: Vec3,
    #[field(walk)]
    pub walk: Vec3,
    #[field(ground)]
    pub stands: bool,
    #[field(jump)]
    pub jumps: u8,
    #[field(player)]
    pub player: u32,
    pub coins: u32,
    pub holds: Id<Thing>,
    /// Seconds for which the wish to jump is still valid.
    pub wish: f32,
    /// Speed of falling before this tick, to know how hard the ground was.
    pub fell: f32,
    /// Metres since the last footstep.
    pub way: f32,
    /// Looks through the eyes of the figure.
    pub inside: bool,
}

/// A part of the course that never moves.
#[table(replicated)]
pub struct Part {
    #[field(position)]
    pub pos: Vec3,
    #[field(scale)]
    pub size: Vec3,
    #[field(look)]
    pub look: Asset,
    #[field(colour)]
    pub colour: Colour,
    #[field(body, default = Body::RESTS)]
    pub body: Body,
}

/// A floor that goes back and forth, or a door that opens when somebody is near.
#[table(replicated)]
pub struct Transport {
    #[field(position)]
    pub pos: Vec3,
    #[field(scale)]
    pub size: Vec3,
    #[field(look)]
    pub look: Asset,
    #[field(colour)]
    pub colour: Colour,
    #[field(body, default = Body::MOVED)]
    pub body: Body,
    pub from: Vec3,
    pub to: Vec3,
    /// For the way in one direction.
    pub seconds: f32,
    pub door: bool,
    /// How far it is: 0 at `from` and 1 at `to`.
    pub part: f32,
}

/// Something to push, carry and throw.
#[table(replicated, saved)]
pub struct Thing {
    #[field(position)]
    pub pos: Vec3,
    #[field(rotation)]
    pub turn: Quat,
    #[field(scale)]
    pub size: Vec3,
    #[field(look)]
    pub look: Asset,
    #[field(colour)]
    pub colour: Colour,
    #[field(body)]
    pub body: Body,
    #[field(velocity)]
    pub speed: Vec3,
    #[field(spin)]
    pub spin: Vec3,
    #[field(mass, default = 20.0)]
    pub mass: f32,
    #[field(bounce)]
    pub bounce: f32,
    #[field(touch)]
    pub touch: bool,
    /// The tick in which somebody made and threw it, or 0.
    pub thrown: u64,
    /// Jumps whenever it comes to rest.
    pub hops: bool,
}

#[table(replicated, saved)]
pub struct Coin {
    #[field(position)]
    pub pos: Vec3,
    #[field(rotation)]
    pub turn: Quat,
    #[field(scale, default = vec3(0.5, 0.07, 0.5))]
    pub size: Vec3,
    #[field(look, default = Asset::CYLINDER)]
    pub look: Asset,
    #[field(colour, default = Colour(0xffc928))]
    pub colour: Colour,
    #[field(body, default = Body::ZONE)]
    pub body: Body,
    #[field(touch)]
    pub touch: bool,
}

#[table(replicated, owner, important)]
pub struct Camera {
    #[field(player)]
    pub player: u32,
    #[field(follow)]
    pub person: Id<Person>,
    #[field(eye)]
    pub eye: Vec3,
    #[field(distance)]
    pub distance: f32,
}

#[table(replicated)]
pub struct Line {
    #[field(words)]
    pub words: Text<64>,
    #[field(screen)]
    pub place: Vec2,
    #[field(size)]
    pub size: f32,
    #[field(colour)]
    pub colour: Colour,
}

/// One row: the round that is being played.
#[table(replicated, saved)]
pub struct Round {
    /// The tick in which it began.
    pub began: u64,
    /// The tick in which the last coin was found, or 0.
    pub ended: u64,
}

#[game(ticks = 60)]
pub struct Playground {
    people: Table<Person>,
    parts: Table<Part>,
    transports: Table<Transport>,
    things: Table<Thing>,
    coins: Table<Coin>,
    cameras: Table<Camera>,
    lines: Table<Line>,
    rounds: Table<Round>,
}

impl Game for Playground {
    fn start(&mut self, world: &mut World) {
        course::parts().for_each(|part| _ = self.parts.insert(part));
        for transport in course::transports() {
            self.transports.insert(Transport { pos: transport.from, ..transport });
        }
        let more = world.argument().strip_prefix("bodies=").and_then(|n| n.parse().ok()).unwrap_or(0);
        course::more(more, |thing| _ = self.things.insert(thing));
        self.rounds.insert(Round::default());
        self.begin(world);
    }

    fn tick(&mut self, world: &mut World) {
        self.join_and_leave(world);
        world.accept(1, 0, 2);
        for i in 0..world.messages().len() {
            let request = world.messages()[i];
            if request.kind() == 1
                && let Some(row) = self.people.columns().player.iter().position(|p| *p == request.player())
            {
                let colours = self.people.columns_mut().colour;
                let old = PEOPLE.iter().position(|c| *c == colours[row]).unwrap_or_default();
                colours[row] = PEOPLE[(old + 1) % PEOPLE.len()];
                world.event(request.player(), 1, &[]);
            }
        }
        // Only the first player may restart everybody's round.
        if world.player(1).is_some_and(|p| p.presses(Button::ONE)) {
            self.begin(world);
        }
        self.walk(world);
        self.hold_and_throw(world);
        self.move_transports(world);
        self.move_things(world);
        self.collect(world);
        self.look(world);
        self.write(world);
    }

    fn predict(&mut self, world: &mut World) {
        self.walk(world);
        self.move_transports(world);
        let Some(local) = world.local_player() else { return };
        if local.presses(Button::TWO) {
            world.request(1, &[]);
        }
        if world.messages().iter().any(|m| m.kind() == 1)
            && let Some(row) = self.people.columns().player.iter().position(|p| *p == local.player)
        {
            world.show_effect(effects::GLITTER, self.people.columns().pos[row] + EYES, 0.5);
        }
    }
}

impl Playground {
    /// Puts everything back to its place.
    fn begin(&mut self, world: &World) {
        self.rounds.columns_mut().began[0] = world.tick();
        self.rounds.columns_mut().ended[0] = 0;
        self.coins.clear();
        for pos in course::COINS {
            self.coins.insert(course::coin(pos));
        }
        self.things.retain(|thing| !thing.touch);
        course::yard(|thing| _ = self.things.insert(thing));
        let people = self.people.columns_mut();
        for row in 0..people.pos.len() {
            people.pos[row] = beginning(people.player[row]);
            people.speed[row] = Vec3::ZERO;
            people.jumps[row] = people.jumps[row].wrapping_add(1);
            people.coins[row] = 0;
        }
    }

    fn join_and_leave(&mut self, world: &World) {
        for input in world.players() {
            if !self.people.columns().player.contains(&input.player) {
                let (player, pos) = (input.player, beginning(input.player));
                let colour = PEOPLE[player as usize % PEOPLE.len()];
                let person = self.people.insert(Person { player, pos, colour, ..Person::default() });
                self.cameras.insert(Camera { player, person, eye: OVER_HEAD, distance: 5.0 });
            }
        }
        if self.people.len() > world.players().len() {
            self.people.retain(|person| world.player(person.player).is_some());
            self.cameras.retain(|camera| world.player(camera.player).is_some());
        }
    }

    fn walk(&mut self, world: &mut World) {
        let dt = world.dt();
        let person = self.people.columns_mut();
        for i in 0..person.pos.len() {
            let Some(input) = world.player(person.player[i]) else { continue };
            person.angle[i] = input.angle();
            person.walk[i] = input.walk() * if input.holds(Button::RUN) { RUN } else { WALK };

            person.wish[i] = if input.presses(Button::JUMP) { EARLY } else { (person.wish[i] - dt).max(0.0) };
            if person.stands[i] && person.wish[i] > 0.0 {
                person.wish[i] = 0.0;
                person.speed[i].y += JUMP;
                world.play_sound(sounds::JUMP, person.pos[i], 0.6);
            }

            if person.stands[i] {
                if person.fell[i] > 3.0 {
                    world.play_sound(sounds::LAND, person.pos[i], (person.fell[i] / 10.0).min(1.0));
                    world.show_effect(effects::DUST, person.pos[i], (person.fell[i] / 8.0).min(1.5));
                }
                person.way[i] += input.walk().length() * person.speed[i].length() * dt;
                if person.way[i] > 2.2 {
                    person.way[i] = 0.0;
                    world.play_sound(sounds::TAP, person.pos[i], 0.25);
                }
            }
            person.fell[i] = if person.stands[i] { 0.0 } else { -person.speed[i].y };
        }
    }

    fn hold_and_throw(&mut self, world: &mut World) {
        // The answer to the question of the last tick: what is near the hands of whom?
        for found in world.found() {
            let thing = found.rows::<Thing>().find(|id| !self.people.columns().holds.contains(id)).unwrap_or(Id::NONE);
            if let Some(i) = self.people.columns().player.iter().position(|p| *p == found.number) {
                self.people.columns_mut().holds[i] = thing;
            }
        }
        for i in 0..self.people.len() {
            let person = self.people.columns_mut();
            let Some(input) = world.player(person.player[i]) else { continue };
            let eyes = person.pos[i] + EYES;
            let hands = eyes + input.look() * REACH;
            let held = self.things.row(person.holds[i]);
            if input.presses(Button::USE) {
                person.holds[i] = Id::NONE;
                if held.is_none() {
                    world.look_around(input.player, hands, 0.8, 8);
                }
            }
            if input.presses(Button::FIRST) {
                let speed = person.speed[i] + input.look() * THROW;
                person.holds[i] = Id::NONE;
                if let Some(row) = held {
                    self.things.columns_mut().speed[row] = speed;
                } else {
                    let ball = course::ball(eyes + input.look() * 0.7, 0.4, world.tick() as usize);
                    self.things.insert(Thing { speed, thrown: world.tick(), ..ball });
                    self.remove_old_balls();
                }
                world.play_sound(sounds::THROW, hands, 0.6);
            } else if let Some(row) = held {
                let thing = self.things.columns_mut();
                let missing = hands - thing.pos[row];
                if missing.length() > 2.5 {
                    person.holds[i] = Id::NONE; // Something is in between.
                } else {
                    thing.speed[row] = person.speed[i] + (missing * 15.0).clamp_length_max(12.0);
                    thing.spin[row] = Vec3::ZERO;
                }
            }
        }
    }

    fn remove_old_balls(&mut self) {
        let thrown = self.things.columns().thrown;
        if thrown.iter().filter(|tick| **tick > 0).count() > MOST_BALLS {
            let oldest = (0..thrown.len()).filter(|row| thrown[*row] > 0).min_by_key(|row| thrown[*row]);
            oldest.map(|row| self.things.remove_row(row));
        }
    }

    fn move_transports(&mut self, world: &World) {
        let people = self.people.columns().pos;
        let it = self.transports.columns_mut();
        for i in 0..it.pos.len() {
            if it.door[i] {
                let near = people.iter().any(|pos| pos.distance(it.from[i]) < 3.0);
                let step = world.dt() / it.seconds[i];
                it.part[i] = (it.part[i] + if near { step } else { -step }).clamp(0.0, 1.0);
            } else {
                // Forth and back, with a rest at both ends.
                let way = (world.time() / f64::from(it.seconds[i])) as f32 % 2.0;
                let way = (way.min(2.0 - way) * 1.4 - 0.2).clamp(0.0, 1.0);
                it.part[i] = way * way * (3.0 - 2.0 * way);
            }
            it.pos[i] = it.from[i].lerp(it.to[i], it.part[i]);
        }
    }

    fn move_things(&mut self, world: &mut World) {
        for touch in world.touches().to_vec() {
            if touch.begins && touch.speed > 1.5 && touch.row::<Thing>().is_some() {
                world.play_sound(sounds::THUD, touch.point, (touch.speed / 12.0).min(1.0));
                if touch.speed > 6.0 {
                    world.show_effect(effects::DUST, touch.point, touch.speed / 12.0);
                }
            }
        }
        let thing = self.things.columns_mut();
        for i in 0..thing.pos.len() {
            if thing.hops[i] && thing.speed[i].length_squared() < 0.05 {
                // A little towards the course, so that they do not all leave.
                let side = (vec3(-25.0, 0.0, -22.0) - thing.pos[i]).clamp_length_max(1.0);
                thing.speed[i] = side + Vec3::Y * 4.0;
            }
        }
    }

    fn collect(&mut self, world: &mut World) {
        let turn =
            Quat::from_rotation_y(world.time() as f32 * 2.0) * Quat::from_rotation_x(core::f32::consts::FRAC_PI_2);
        self.coins.columns_mut().turn.fill(turn);
        for touch in world.touches().to_vec() {
            let (Some(coin), Some(person)) = (touch.row::<Coin>(), touch.other::<Person>()) else { continue };
            let Some(coin) = self.coins.remove(coin) else { continue };
            if let Some(person) = self.people.get_mut(person) {
                *person.coins += 1;
            }
            world.play_sound(sounds::COIN, coin.pos, 0.8);
            world.show_effect(effects::GLITTER, coin.pos, 1.0);
            if self.coins.is_empty() {
                self.rounds.columns_mut().ended[0] = world.tick();
                world.play_sound(sounds::WIN, coin.pos, 1.0);
            }
        }
    }

    fn look(&mut self, world: &World) {
        for input in world.players().iter().filter(|input| input.presses(Button::SECOND)) {
            let person = self.people.columns_mut();
            if let Some(i) = person.player.iter().position(|p| *p == input.player) {
                person.inside[i] = !person.inside[i];
            }
        }
        let camera = self.cameras.columns_mut();
        for (i, &id) in camera.person.iter().enumerate() {
            let Some(person) = self.people.get(id) else { continue };
            let (eye, distance) = if person.inside { (EYES, 0.0) } else { (OVER_HEAD, 5.0) };
            camera.eye[i] = eye;
            camera.distance[i] = distance;
        }
    }

    fn write(&mut self, world: &World) {
        let Round { began, ended } = self.rounds.iter().next().map(|(_, round)| round).unwrap_or_default();
        let found = course::COINS.len() - self.coins.len();
        let end = if ended == 0 { world.tick() } else { ended };
        let tenths = ((end - began) as f32 * world.dt() * 10.0) as u32;
        let time = format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10);
        let mut row = 0;
        let mut write = |words: String, x: f32, y: f32, size: f32, colour: Colour| {
            let words = words.as_str().into();
            if row == self.lines.len() {
                self.lines.insert(Line { words, place: vec2(x, y), size, colour });
            } else {
                let line = self.lines.columns_mut();
                line.words[row] = words;
                line.place[row] = vec2(x, y);
                line.size[row] = size;
                line.colour[row] = colour;
            }
            row += 1;
        };
        write(format!("{found} of {} coins", course::COINS.len()), 0.02, 0.04, 0.04, Colour(0xffd75e));
        if ended != 0 {
            write(format!("You found them all in {time}"), 0.5, 0.35, 0.09, Colour::WHITE);
            write("Press 1 to play again".into(), 0.5, 0.45, 0.045, Colour::WHITE);
        } else {
            write(time, 0.98, 0.04, 0.04, Colour::WHITE);
        }
        while self.lines.len() > row {
            self.lines.remove_row(row);
        }
    }
}

/// People do not begin at the same place.
fn beginning(player: u32) -> Vec3 {
    course::START + vec3((player.saturating_sub(1) % 10) as f32 * 1.2, 0.0, (player / 10 % 10) as f32 * 1.2)
}
