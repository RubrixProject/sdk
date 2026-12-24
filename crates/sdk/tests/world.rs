//! What a game asks the engine, and what it hears from it.
#![allow(clippy::unwrap_used)]

use bytemuck::Zeroable;
use game_interface::{
    command::Command,
    description::{Kind, Role},
    inbox::{self, Inbox, RowOf, Step},
    records::{Records, append},
};
use sdk::{glue::Call, glue::Tables, native::Instance, prelude::*};

#[table]
struct Crate {
    #[field(position)]
    pos: Vec3,
    #[field(body)]
    body: Body,
    #[field(velocity)]
    speed: Vec3,
    #[field(touch)]
    touch: bool,
}

#[table]
struct Person {
    #[field(position)]
    pos: Vec3,
    #[field(ground)]
    stands: bool,
    #[field(friction)]
    friction: f32,
}

#[table]
struct View {
    #[field(follow)]
    who: Id<Person>,
    #[field(eye)]
    eye: Vec3,
    #[field(words)]
    text: Text<20>,
    #[field(screen)]
    place: Vec2,
}

/// Writes down what it hears.
#[game(ticks = 60)]
struct Listener {
    crates: Table<Crate>,
    people: Table<Person>,
    views: Table<View>,
    #[scratch]
    heard: Vec<String>,
}

impl Game for Listener {
    fn start(&mut self, _: &mut World) {
        self.crates.insert(Crate::default());
        self.people.insert(Person::default());
    }
    fn tick(&mut self, world: &mut World) {
        self.heard.clear();
        for hit in world.hits() {
            let (a, b) = (hit.row::<Crate>(), hit.row::<Person>());
            self.heard.push(format!("hit {} {} {a:?} {b:?}", hit.number, hit.distance));
        }
        for found in world.found() {
            let (a, b) = (found.rows::<Crate>().count(), found.rows::<Person>().collect::<Vec<_>>());
            self.heard.push(format!("found {} {a} {b:?}", found.number));
        }
        for touch in world.touches() {
            let (a, b) = (touch.row::<Crate>(), touch.other::<Person>());
            self.heard.push(format!("touch {} {a:?} {b:?}", touch.begins));
        }
        for input in world.players() {
            self.heard.push(format!("jump {} {}", input.holds(Button::JUMP), input.presses(Button::JUMP)));
        }
        let me = self.crates.ids()[0];
        world.cast(Cast::ball(0.5, Vec3::Y, Vec3::NEG_Y * 3.0).past(me).number(7));
        world.look_around(8, Vec3::ZERO, 2.0, 10);
    }
}

fn call(game: &mut Instance<Listener>, call: Call, inbox: &Inbox) {
    let mut list = Vec::new();
    append(&mut list, inbox::kinds::STEP, &[bytemuck::bytes_of(&Step { seconds: 0.05, ..Step::zeroed() })]);
    list.extend_from_slice(inbox.as_bytes());
    game.reserve(list.len()).copy_from_slice(&list);
    game.call(call, list.len());
}

#[test]
fn questions_leave_and_answers_arrive() {
    let mut game = Instance::<Listener>::default();
    call(&mut game, Call::Start, &Inbox::new());
    let (first, person) = (game.table(0).ids()[0], game.table(1).ids()[0]);
    let [crates, people] = [0, 1].map(|n| Listener::SPECS[n].number);

    let mut inbox = Inbox::new();
    inbox.input(inbox::Input { buttons: 1, ..Default::default() });
    let speed = Listener::SPECS[0].columns.iter().find(|c| c.role == Some(Role::Velocity)).unwrap();
    inbox.changes(crates, speed.number, Kind::Vec3, &[first], bytemuck::bytes_of(&[1.0f32, 2.0, 3.0]));
    let hit = inbox::Hit { row: person, table: people, number: 7, hit: 1, distance: 1.5, ..Default::default() };
    inbox.hit(&hit);
    inbox.hit(&inbox::Hit { number: 9, ..Default::default() });
    let rows = [(first, crates), (person, people)].map(|(row, table)| RowOf { row, table, reserved: 0 });
    inbox.found(8, &rows);
    inbox.touch(&inbox::Touch { row: first, table: crates, begins: 1, ..Default::default() });
    call(&mut game, Call::Tick, &inbox);
    assert_eq!(game.game().crates.columns().speed, [vec3(1.0, 2.0, 3.0)]);
    let wanted = ["hit 7 1.5 None Some(0#1)", "found 8 1 [0#1]", "touch true Some(0#1) None", "jump true true"];
    assert_eq!(game.game().heard, wanted, "a question that hit nothing is not listed");

    let asked: Vec<_> = Records::new(game.commands()).map(|r| Command::read(&r.unwrap()).unwrap()).collect();
    let [Command::Cast(cast), Command::Near(near)] = asked[..] else { panic!("{asked:?}") };
    assert_eq!((cast.number, cast.except, cast.except_table, cast.radius), (7, first, crates, 0.5));
    assert_eq!((cast.start, cast.way), ([0.0, 1.0, 0.0], [0.0, -3.0, 0.0]));
    assert_eq!((near.number, near.most, near.radius), (8, 10, 2.0));

    let mut inbox = Inbox::new();
    inbox.input(inbox::Input { buttons: 1, ..Default::default() });
    call(&mut game, Call::Tick, &inbox);
    assert_eq!(game.game().heard, ["jump true false"], "answers count for one tick, and a button goes down once");
}

/// What a game does not say has a useful value, and row ids name their table.
#[test]
fn marks_have_defaults_and_names() {
    assert_eq!((Crate::default().body, Crate::default().touch), (Body::FREE, true));
    assert_eq!((Person::default().friction, Person::default().stands), (0.6, false));
    assert_eq!((View::default().eye, View::default().place), (vec3(0.0, 1.5, 0.0), vec2(0.5, 0.5)));
    assert_eq!((Listener::TICKS, Listener::SPECS[2].columns[0].of), (60, Listener::SPECS[1].number));
}
