//! Units of four teams wander over a field, chase each other and shoot. Every player controls one
//! unit. Also the test game for speed: start it with the argument `units=5000`.
use sdk::prelude::*;

mod grid;
use grid::Grid;

const WANDER: u8 = 0;
const CHASE: u8 = 1;
const ATTACK: u8 = 2;
const FLEE: u8 = 3;

const TEAMS: u32 = 4;
/// How far a unit sees, in metres.
const SIGHT: f32 = 10.0;
/// Units decide in turns, a part of them in every tick.
const TURNS: usize = 8;

const COLOURS: [Colour; TEAMS as usize] = [Colour(0x3f7fe0), Colour(0xe05a3f), Colour(0x57b84f), Colour(0xf0c040)];

#[table(replicated, saved)]
pub struct Unit {
    #[field(position)]
    pub pos: Vec3,
    pub vel: Vec3,
    /// Direction it looks at, in radians.
    #[field(rotation)]
    pub yaw: f32,
    #[field(look, default = Asset::FIGURE)]
    pub look: Asset,
    #[field(colour)]
    pub colour: Colour,
    #[field(default = 100.0)]
    pub hp: f32,
    pub team: u8,
    pub state: u8,
    pub target: Id<Unit>,
    /// Seconds until a wandering unit turns to the other side.
    pub timer: f32,
    /// Seconds until it can shoot again.
    #[field(default = 0.5)]
    pub cooldown: f32,
    /// Number of the player who controls it, or 0.
    #[field(player)]
    pub player: u32,
}

#[table(replicated)]
pub struct Shot {
    #[field(position)]
    pub pos: Vec3,
    pub vel: Vec3,
    pub team: u8,
    /// Seconds until it disappears.
    #[field(default = 1.5)]
    pub time: f32,
    #[field(look, default = Asset::BALL)]
    pub look: Asset,
    #[field(scale, default = 0.25)]
    pub size: f32,
    #[field(colour)]
    pub colour: Colour,
}

/// What a player sees.
#[table(replicated, owner, important)]
pub struct Camera {
    #[field(player)]
    pub player: u32,
    #[field(follow)]
    pub unit: Id<Unit>,
    #[field(distance, default = 9.0)]
    pub distance: f32,
}

#[table(replicated, saved)]
pub struct Score {
    pub team: u8,
    pub kills: u32,
}

#[table(saved)]
pub struct Field {
    /// The field reaches from `-half` to `half`.
    pub half: f32,
}

#[game]
pub struct Arena {
    units: Table<Unit>,
    shots: Table<Shot>,
    cameras: Table<Camera>,
    scores: Table<Score>,
    field: Table<Field>,
    #[scratch]
    grid: Grid,
    #[scratch]
    hits: Vec<(usize, u8)>,
}

impl Game for Arena {
    fn start(&mut self, world: &mut World) {
        let units = world.argument().strip_prefix("units=").and_then(|n| n.parse().ok()).unwrap_or(200u32);
        // One unit for every 16 square metres.
        let half = (units.max(1) as f32 * 16.0).sqrt() * 0.5;
        self.field.insert(Field { half });
        for team in 0..TEAMS {
            self.scores.insert(Score { team: team as u8, kills: 0 });
        }
        for n in 0..units {
            let random = world.random();
            let timer = random.range(0.0..3.0);
            let yaw = random.range(-3.0..3.0);
            self.units.insert(Unit { timer, yaw, ..new_unit(random, half, (n % TEAMS) as u8) });
        }
    }

    // Units use the private steering grid. Display them from the server.
    fn predict(&mut self, _: &mut World) {}

    fn tick(&mut self, world: &mut World) {
        let half = self.field.columns().half[0];
        self.join_and_leave(world, half);
        let units = self.units.columns();
        self.grid.fill(half, units.pos, units.team);
        self.think(world);
        self.steer(world.dt());
        self.walk(world, half);
        self.shoot(world);
        self.fly(world);
        self.hit(world, half);
    }
}

fn new_unit(random: &mut Random, half: f32, team: u8) -> Unit {
    let pos = vec3(random.range(-half..half), 0.0, random.range(-half..half));
    Unit { pos, team, colour: COLOURS[usize::from(team)], ..Unit::default() }
}

impl Arena {
    /// Gives new players a unit, and removes the units of players who left.
    fn join_and_leave(&mut self, world: &mut World, half: f32) {
        for i in 0..world.players().len() {
            let player = world.players()[i].player;
            if !self.units.columns().player.contains(&player) {
                let team = (player % TEAMS) as u8;
                self.units.insert(Unit { player, ..new_unit(world.random(), half, team) });
            }
        }
        let here = |player: u32| player == 0 || world.players().iter().any(|p| p.player == player);
        if !self.units.columns().player.iter().all(|p| here(*p)) {
            self.units.retain(|u| here(u.player));
        }
        // A unit that was hit is another one now. Keep other camera ids stable.
        self.cameras.retain(|c| world.player(c.player).is_some() && self.units.contains(c.unit));
        for input in world.players() {
            if !self.cameras.columns().player.contains(&input.player)
                && let Some(row) = self.units.columns().player.iter().position(|p| *p == input.player)
            {
                self.cameras.insert(Camera { player: input.player, unit: self.units.ids()[row], ..Camera::default() });
            }
        }
    }

    /// Some units look for the nearest enemy and decide what to do.
    fn think(&mut self, world: &World) {
        let (rows, unit) = self.units.split();
        let first = world.tick() as usize % TURNS;
        for i in (first..rows.len()).step_by(TURNS) {
            let (pos, team) = (unit.pos[i], unit.team[i]);
            let mut nearest = (None, SIGHT * SIGHT);
            self.grid.around(pos.x, pos.z, SIGHT, |other| {
                let (dx, dz) = (other.x - pos.x, other.z - pos.z);
                let distance = dx * dx + dz * dz;
                if other.team != team && distance < nearest.1 {
                    nearest = (Some(other.row as usize), distance);
                }
            });
            unit.timer[i] -= world.dt() * TURNS as f32;
            match nearest {
                (Some(enemy), distance) => {
                    unit.target[i] = rows.id(enemy);
                    unit.state[i] = match distance {
                        _ if unit.hp[i] < 25.0 => FLEE,
                        d if d < 6.0 * 6.0 => ATTACK,
                        _ => CHASE,
                    };
                }
                (None, _) => {
                    unit.target[i] = Id::NONE;
                    unit.state[i] = WANDER;
                    if unit.timer[i] <= 0.0 {
                        unit.timer[i] = 3.0;
                    }
                }
            }
        }
    }

    /// Changes velocities: towards the goal of the unit, and away from units that are too close.
    fn steer(&mut self, dt: f32) {
        let (rows, unit) = self.units.split();
        for i in 0..rows.len() {
            let (pos, vel) = (unit.pos[i], unit.vel[i]);
            let to_target = rows.find(unit.target[i]).map(|t| (unit.pos[t] - pos).normalize_or_zero());
            let goal = match (unit.state[i], to_target) {
                (CHASE, Some(to)) => to * 4.0,
                (ATTACK, Some(to)) => vec3(to.z, 0.0, -to.x) * 1.5, // around it
                (FLEE, Some(to)) => to * -5.0,
                _ => {
                    let turn = if unit.timer[i] > 1.5 { 0.05 } else { -0.03 };
                    direction_at(unit.yaw[i] + turn) * 2.0
                }
            };
            let mut push = Vec2::ZERO;
            self.grid.around(pos.x, pos.z, 1.5, |other| {
                let away = vec2(pos.x - other.x, pos.z - other.z);
                let distance = away.length_squared();
                if other.row as usize != i && distance < 1.5 * 1.5 {
                    push += away / (distance + 0.1);
                }
            });
            let change = goal + vec3(push.x, 0.0, push.y) * 2.0 - vel;
            unit.vel[i] = vel + change.clamp_length_max(30.0 * dt); // at most 30 m/s²
        }
    }

    fn walk(&mut self, world: &World, half: f32) {
        let unit = self.units.columns_mut();
        for input in world.players() {
            if let Some(i) = unit.player.iter().position(|p| *p == input.player) {
                unit.vel[i] = input.walk() * 5.0;
            }
        }
        let dt = world.dt();
        for ((pos, vel), yaw) in unit.pos.iter_mut().zip(unit.vel).zip(unit.yaw) {
            *pos = (*pos + *vel * dt).clamp(vec3(-half, 0.0, -half), vec3(half, 50.0, half));
            if vel.x * vel.x + vel.z * vel.z > 0.01 {
                *yaw = angle_towards(*vel);
            }
        }
    }

    fn shoot(&mut self, world: &mut World) {
        let (rows, unit) = self.units.split();
        for i in 0..rows.len() {
            unit.cooldown[i] -= world.dt();
            if unit.cooldown[i] > 0.0 {
                continue;
            }
            let direction = if unit.player[i] != 0 {
                let pressed = world.players().iter().any(|p| p.player == unit.player[i] && p.holds(Button::FIRST));
                pressed.then(|| direction_at(unit.yaw[i]))
            } else if unit.state[i] == ATTACK {
                rows.find(unit.target[i]).map(|t| (unit.pos[t] - unit.pos[i]).normalize_or_zero())
            } else {
                None
            };
            if let Some(direction) = direction {
                unit.cooldown[i] = 1.0;
                let pos = unit.pos[i] + vec3(0.0, 1.0, 0.0);
                let (vel, team, colour) = (direction * 20.0, unit.team[i], unit.colour[i]);
                self.shots.insert(Shot { pos, vel, team, colour, ..Shot::default() });
                world.play_sound(sounds::THROW, pos, 0.5);
            }
        }
    }

    /// Moves the shots and collects what they hit.
    fn fly(&mut self, world: &World) {
        self.hits.clear();
        for i in (0..self.shots.len()).rev() {
            let shot = self.shots.columns_mut();
            shot.pos[i] += shot.vel[i] * world.dt();
            shot.time[i] -= world.dt();
            let (pos, team, over) = (shot.pos[i], shot.team[i], shot.time[i] <= 0.0);
            let mut hit = None;
            if !over {
                self.grid.around(pos.x, pos.z, 0.7, |unit| {
                    let (dx, dz) = (unit.x - pos.x, unit.z - pos.z);
                    if hit.is_none() && unit.team != team && dx * dx + dz * dz < 0.7 * 0.7 {
                        hit = Some(unit.row as usize);
                    }
                });
                self.hits.extend(hit.map(|row| (row, team)));
            }
            if over || hit.is_some() {
                self.shots.remove_row(i);
            }
        }
    }

    /// Hurts the units that were hit. A dead one comes back somewhere else.
    fn hit(&mut self, world: &mut World, half: f32) {
        for (row, by) in self.hits.drain(..) {
            let unit = self.units.columns_mut();
            let before = unit.hp[row];
            unit.hp[row] = before - 12.0;
            if before > 0.0 && unit.hp[row] <= 0.0 {
                self.scores.columns_mut().kills[usize::from(by)] += 1;
                world.show_effect(effects::SPARKS, unit.pos[row], 1.0);
            }
        }
        for row in (0..self.units.len()).rev() {
            if self.units.columns().hp[row] <= 0.0 {
                let dead = self.units.remove_row(row);
                let new = new_unit(world.random(), half, dead.team);
                self.units.insert(Unit { player: dead.player, ..new });
            }
        }
    }
}
