use crate::{Asset, Found, Hit, Id, Input, Random, Row, Touch};
use game_interface::{
    RowId,
    command::{self, Effect, End, Near, Sound},
    inbox::{self, RowOf, Step},
    records::{self, Records},
};
use glam::Vec3;

/// A question: what is in the way from here to there? See [`World::cast`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cast {
    number: u32,
    start: Vec3,
    way: Vec3,
    radius: f32,
    except: (u32, RowId),
}

impl Cast {
    /// Along a thin line. `way` is direction and length.
    pub fn ray(start: Vec3, way: Vec3) -> Cast {
        Cast::ball(0.0, start, way)
    }
    /// With a ball of this radius that moves along the way.
    pub fn ball(radius: f32, start: Vec3, way: Vec3) -> Cast {
        Cast { number: 0, start, way, radius, except: (0, RowId::NONE) }
    }
    /// Does not notice this row. Usually the one from which the line starts.
    pub fn past<T: Row>(self, row: Id<T>) -> Cast {
        Cast { except: (T::NUMBER, row.raw()), ..self }
    }
    /// Comes back in [`Hit::number`], so that you know which question was answered.
    pub fn number(self, number: u32) -> Cast {
        Cast { number, ..self }
    }
}

/// A request on the server or an event on a client. The engine supplies the player number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Message(command::Message);

impl Message {
    /// The number chosen by the game for this kind of message.
    pub fn kind(self) -> u16 {
        self.0.kind
    }
    /// Sender of a request or recipient of an event.
    pub fn player(self) -> u32 {
        self.0.player
    }
    /// Read exactly the bytes sent by the other side.
    pub fn data(&self) -> &[u8] {
        &self.0.data[..usize::from(self.0.bytes).min(32)]
    }
}

/// The door to everything outside the game: time, random numbers, players, and commands.
///
/// Commands are collected and carried out after the tick. Nothing here waits for the engine.
pub struct World {
    step: Step,
    argument: String,
    random: Random,
    players: Vec<Input>,
    hits: Vec<Hit>,
    found: Vec<Found>,
    touches: Vec<Touch>,
    /// The buttons of the players in the last tick.
    before: Vec<(u32, u32)>,
    commands: Vec<u8>,
    messages: Vec<Message>,
    pub(crate) local: Option<u32>,
}

impl World {
    /// Number of the current tick. 0 in `start`, 1 in the first tick.
    pub fn tick(&self) -> u64 {
        self.step.tick
    }
    /// Length of one tick in seconds. Multiply speeds with it.
    #[inline]
    pub fn dt(&self) -> f32 {
        self.step.seconds
    }
    /// Seconds since the game began.
    pub fn time(&self) -> f64 {
        self.step.tick as f64 * f64::from(self.step.seconds)
    }
    /// Random numbers, new in every tick.
    pub fn random(&mut self) -> &mut Random {
        &mut self.random
    }
    /// A text given by whoever started the game, for example the name of a map. Only in `start`,
    /// and empty otherwise: keep what you need in a table.
    pub fn argument(&self) -> &str {
        &self.argument
    }
    /// The players in the game with what they are doing, sorted by player number.
    pub fn players(&self) -> &[Input] {
        &self.players
    }

    /// During prediction, the player using this client. For example
    /// `world.local_player().is_some_and(|p| p.presses(Button::TWO))`.
    pub fn local_player(&self) -> Option<Input> {
        self.player(self.local?)
    }

    /// What one player is doing. `None` if they are not in the game.
    pub fn player(&self, number: u32) -> Option<Input> {
        self.players.iter().copied().find(|p| p.player == number)
    }

    /// Incoming requests in `tick` on the server, events in `predict` on the client.
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// Allow requests of one type next tick. For instance `world.accept(1, 2, 5)`
    /// allows five two-byte requests per player per second. Check the content in your game.
    pub fn accept(&mut self, kind: u16, bytes: u16, per_second: u16) {
        self.command(command::kinds::ACCEPT, &command::Accept { kind, bytes, per_second, reserved: 0 });
    }

    /// Send a request from prediction. For example `world.request(1, &[7])`.
    pub fn request(&mut self, kind: u16, data: &[u8]) -> bool {
        self.send(command::kinds::REQUEST, 0, kind, data)
    }
    /// Send an event to a player, or to everyone with `world.event(0, 1, &[])`.
    pub fn event(&mut self, player: u32, kind: u16, data: &[u8]) -> bool {
        self.send(command::kinds::EVENT, player, kind, data)
    }
    fn send(&mut self, command: u16, player: u32, kind: u16, data: &[u8]) -> bool {
        if kind == 0 || data.len() > 32 {
            return false;
        }
        let mut m = command::Message { player, kind, bytes: data.len() as u16, ..Default::default() };
        m.data[..data.len()].copy_from_slice(data);
        self.command(command, &m);
        true
    }

    /// Asks what is in the way. The answer is in [`World::hits`] in the next tick.
    ///
    /// ```
    /// # use sdk::prelude::*;
    /// # fn tick(world: &mut World, eye: Vec3, look: Vec3) {
    /// for hit in world.hits() {
    ///     log!("something is {} m ahead", hit.distance);
    /// }
    /// world.cast(Cast::ray(eye, look * 50.0));
    /// # }
    /// ```
    pub fn cast(&mut self, cast: Cast) {
        let Cast { number, start, way, radius, except: (except_table, except) } = cast;
        let (start, way) = (start.into(), way.into());
        let content = command::Cast { except, except_table, number, start, way, radius, reserved: 0 };
        self.command(command::kinds::CAST, &content);
    }
    /// Asks which rows with a body touch a ball. The answer is in [`World::found`] in the next tick, with the same
    /// number, and has `most` rows at most.
    pub fn look_around(&mut self, number: u32, centre: Vec3, radius: f32, most: u32) {
        self.command(command::kinds::NEAR, &Near { number, most, centre: centre.into(), radius });
    }
    /// Answers to [`World::cast`] in the last tick. A question without an answer has hit nothing.
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }
    /// Answers to [`World::look_around`] in the last tick.
    pub fn found(&self) -> &[Found] {
        &self.found
    }
    /// What rows with a field marked `touch` began or stopped touching since the last tick.
    pub fn touches(&self) -> &[Touch] {
        &self.touches
    }

    /// Plays a sound at a place. `volume` goes from 0 to 1.
    pub fn play_sound(&mut self, sound: Asset, position: Vec3, volume: f32) {
        self.command(command::kinds::SOUND, &Sound { sound: sound.0, position: position.into(), volume });
    }
    /// Shows an effect at a place, such as sparks. 1 is its normal size.
    pub fn show_effect(&mut self, effect: Asset, position: Vec3, scale: f32) {
        self.command(command::kinds::EFFECT, &Effect { effect: effect.0, position: position.into(), scale });
    }
    /// Ends the game after this tick. The code is for whoever started it, 0 is the normal end.
    pub fn end(&mut self, code: u32) {
        self.command(command::kinds::END, &End { code, reserved: 0 });
    }

    fn command(&mut self, kind: u16, content: &impl bytemuck::Pod) {
        records::append(&mut self.commands, kind, &[bytemuck::bytes_of(content)]);
    }

    // ---- For the glue ----

    pub(crate) fn new() -> World {
        let step = Step { tick: 0, seed: 0, seconds: 0.0, reserved: 0 };
        World {
            step,
            argument: String::new(),
            random: Random::new(0),
            players: Vec::new(),
            hits: Vec::new(),
            found: Vec::new(),
            touches: Vec::new(),
            before: Vec::new(),
            commands: Vec::new(),
            messages: Vec::new(),
            local: None,
        }
    }
    pub(crate) fn receive(&mut self, inbox: &[u8]) {
        self.before.clear();
        self.before.extend(self.players.drain(..).map(|p| (p.player, p.buttons())));
        self.hits.clear();
        self.found.clear();
        self.touches.clear();
        self.commands.clear();
        self.local = None;
        self.messages.clear();
        self.argument.clear();
        for record in Records::new(inbox).flatten() {
            match record.kind {
                inbox::kinds::MESSAGE => self.messages.extend(record.read().map(Message)),
                inbox::kinds::PREDICT => self.local = record.read(),
                inbox::kinds::STEP => {
                    if let Some(step) = record.read::<Step>() {
                        self.step = step;
                        self.random = Random::new(step.seed);
                    }
                }
                inbox::kinds::ARGUMENT => self.argument.push_str(core::str::from_utf8(record.payload).unwrap_or("")),
                inbox::kinds::INPUT => {
                    if let Some(input) = record.read::<inbox::Input>() {
                        let before = self.before.iter().find(|(player, _)| *player == input.player);
                        self.players.push(Input::new(&input, before.map_or(0, |(_, buttons)| *buttons)));
                    }
                }
                inbox::kinds::HIT => self.hits.extend(record.read().and_then(|hit| Hit::new(&hit))),
                inbox::kinds::FOUND => {
                    if let Some((head, rows)) = record.payload.split_at_checked(size_of::<inbox::Found>()) {
                        let number = bytemuck::pod_read_unaligned::<inbox::Found>(head).number;
                        let rows = rows.as_chunks::<{ size_of::<RowOf>() }>().0;
                        let rows = rows.iter().map(|row| bytemuck::pod_read_unaligned(row)).collect();
                        self.found.push(Found { number, rows });
                    }
                }
                inbox::kinds::TOUCH => self.touches.extend(record.read().map(|touch| Touch::new(&touch))),
                _ => {}
            }
        }
    }
    pub(crate) fn commands(&self) -> &[u8] {
        &self.commands
    }
}
