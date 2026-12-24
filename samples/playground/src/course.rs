//! Where everything stands. The course begins in front of the start and goes along `-z`: stairs, two gaps, a slope,
//! a room with a narrow door, a moving floor, a lift, and a slide back to the ground.

use crate::{Coin, Part, Thing, Transport};
use sdk::prelude::*;

/// Everybody begins here, and looks along `-z`.
pub const START: Vec3 = vec3(0.0, 0.0, 5.0);

const STONE: Colour = Colour(0xb9b2a5);
const SAND: Colour = Colour(0xd9b97a);
const WALL: Colour = Colour(0x8fa3b5);
const DOOR: Colour = Colour(0xc8553d);
const LIFT: Colour = Colour(0x4f9d8f);
const SLIDE: Colour = Colour(0x9fd3e8);

/// Coins float so high above the floor.
const CHEST: f32 = 0.9;

/// Fixed parts, given by two corners.
#[rustfmt::skip]
const BLOCKS: [(Vec3, Vec3, Colour); 15] = [
    // After the stairs, with gaps of 2 and 2.5 metres in between.
    (vec3( -2.0, 0.0, -14.0), vec3(  2.0,  2.0, -10.0), STONE),
    (vec3( -2.0, 0.0, -19.0), vec3(  2.0,  2.0, -16.0), STONE),
    (vec3( -2.0, 0.0, -25.0), vec3(  2.0,  2.0, -21.5), STONE),
    // The room at the end of the slope. Its walls leave a gap of one metre for the door.
    (vec3( -3.0, 0.0, -39.0), vec3(  6.0,  4.0, -33.0), STONE),
    (vec3( -3.0, 4.0, -39.0), vec3( -2.7,  6.6, -33.0), WALL),
    (vec3( -2.7, 4.0, -39.0), vec3(  3.0,  6.6, -38.7), WALL),
    (vec3( -2.7, 4.0, -33.3), vec3( -2.0,  6.6, -33.0), WALL),
    (vec3(  2.0, 4.0, -33.3), vec3(  3.0,  6.6, -33.0), WALL),
    (vec3(  3.0, 4.0, -39.0), vec3(  3.3,  6.6, -36.5), WALL),
    (vec3(  3.0, 4.0, -35.5), vec3(  3.3,  6.6, -33.0), WALL),
    // Between the moving floor and the lift.
    (vec3( 19.0, 0.0, -39.0), vec3( 23.0,  4.0, -33.0), STONE),
    // The tower, and rails that nobody jumps over by mistake.
    (vec3( 26.4, 0.0, -39.0), vec3( 31.0, 10.0, -33.0), STONE),
    (vec3( 26.4, 10.0, -39.0), vec3( 31.0, 11.0, -38.8), WALL),
    (vec3( 30.8, 10.0, -38.8), vec3( 31.0, 11.0, -33.0), WALL),
    // Something to climb in the yard.
    (vec3(  9.0, 0.0,  2.0), vec3( 12.0,  1.0,   5.0), SAND),
];

const STAIRS: usize = 10;

pub fn parts() -> impl Iterator<Item = Part> {
    let block = |(low, high, colour): (Vec3, Vec3, Colour)| {
        let (low, high) = (low.min(high), low.max(high));
        Part { pos: (low + high) / 2.0, size: high - low, colour, ..Part::default() }
    };
    // Every step is 20 cm higher and 40 cm deeper than the last one.
    let stair = move |n: usize| {
        let near = -6.0 - n as f32 * 0.4;
        block((vec3(-2.0, 0.0, near), vec3(2.0, (n + 1) as f32 * 0.2, near - 0.4), SAND))
    };
    // From the third platform up to the room, and from the tower down to the ground. Wedges rise towards -z.
    let slope = Part {
        pos: vec3(0.0, 3.0, -29.0),
        size: vec3(4.0, 2.0, 8.0),
        look: Asset::WEDGE,
        colour: SAND,
        ..Part::default()
    };
    let under = block((vec3(-2.0, 0.0, -25.0), vec3(2.0, 2.0, -33.0), STONE));
    // Too steep to stand on.
    let slide = Part {
        pos: vec3(28.7, 5.0, -29.5),
        size: vec3(4.6, 10.0, 7.0),
        look: Asset::WEDGE,
        colour: SLIDE,
        ..Part::default()
    };
    BLOCKS.into_iter().map(block).chain((0..STAIRS).map(stair)).chain([slope, under, slide])
}

pub fn transports() -> [Transport; 3] {
    [
        // The door disappears in the wall next to it.
        Transport {
            size: vec3(0.16, 2.5, 1.0),
            from: vec3(3.15, 5.25, -36.0),
            to: vec3(3.15, 5.25, -37.05),
            seconds: 0.5,
            door: true,
            colour: DOOR,
            ..Transport::default()
        },
        Transport {
            size: vec3(3.0, 0.4, 3.0),
            from: vec3(7.7, 3.8, -36.0),
            to: vec3(17.3, 3.8, -36.0),
            seconds: 5.0,
            colour: LIFT,
            ..Transport::default()
        },
        Transport {
            size: vec3(3.0, 0.4, 3.0),
            from: vec3(24.7, 3.8, -36.0),
            to: vec3(24.7, 9.8, -36.0),
            seconds: 4.0,
            colour: LIFT,
            ..Transport::default()
        },
    ]
}

/// Most of them lie on the way, some need a jump, and three are in the yard.
#[rustfmt::skip]
pub const COINS: [Vec3; 14] = [
    vec3(  0.0,  1.0 + CHEST,  -8.0),
    vec3(  0.0,  2.0 + CHEST, -12.0),
    vec3(  0.0,  3.0 + CHEST, -15.0),
    vec3(  0.0,  3.0 + CHEST, -20.2),
    vec3(  0.0,  3.0 + CHEST, -29.0),
    vec3( -1.5,  4.0 + CHEST, -37.5),
    vec3(  4.8,  4.0 + CHEST, -36.0),
    vec3( 21.0,  4.0 + CHEST, -34.5),
    vec3( 24.7,  7.5 + CHEST, -36.0),
    vec3( 29.5, 10.0 + CHEST, -37.5),
    vec3( 28.7,         CHEST, -24.0),
    vec3( 10.5,  1.0 + CHEST,   3.5),
    vec3(-13.0,         CHEST, -12.0),
    vec3( -9.0,         CHEST,   8.0),
];

pub fn coin(pos: Vec3) -> Coin {
    Coin { pos, ..Coin::default() }
}

const CRATES: [Colour; 4] = [Colour(0xb98450), Colour(0xa8703f), Colour(0xcb9a62), Colour(0x96653a)];
const BALLS: [Colour; 5] = [Colour(0xe05a3f), Colour(0x3f7fe0), Colour(0xf0c040), Colour(0x57b84f), Colour(0x9b5fc0)];

fn crate_at(pos: Vec3, size: f32, n: usize) -> Thing {
    Thing { pos, size: Vec3::splat(size), colour: CRATES[n % CRATES.len()], ..Thing::default() }
}

pub fn ball(pos: Vec3, size: f32, n: usize) -> Thing {
    let colour = BALLS[n % BALLS.len()];
    // They weigh so little that one can kick them.
    let mass = 40.0 * size * size * size;
    Thing { pos, size: Vec3::splat(size), look: Asset::BALL, colour, mass, bounce: 0.6, ..Thing::default() }
}

/// What lies around in the yard: a pyramid of crates, balls, and a few pins to knock over.
pub fn yard(mut add: impl FnMut(Thing)) {
    let mut n = 0;
    for floor in 0..4usize {
        let side = 4 - floor;
        for place in 0..side * side {
            let at = |n: usize| (n as f32 - (side - 1) as f32 / 2.0) * 0.85;
            let pos = vec3(-10.0 + at(place % side), 0.4 + floor as f32 * 0.8, -6.0 + at(place / side));
            add(crate_at(pos, 0.8, n));
            n += 1;
        }
    }
    for n in 0..8 {
        let pos = vec3(7.0 + (n % 4) as f32 * 1.2, 0.5, -6.0 - (n / 4) as f32 * 1.2);
        add(ball(pos, [0.5, 0.8, 0.6, 1.0][n % 4], n));
    }
    for n in 0..6 {
        let pos = vec3(-4.0 - (n % 3) as f32 * 0.7, 0.6, 3.0 + (n / 3) as f32 * 0.7);
        let size = vec3(0.35, 1.2, 0.35);
        let colour = BALLS[n % BALLS.len()];
        add(Thing { pos, size, look: Asset::CYLINDER, colour, mass: 5.0, ..Thing::default() });
    }
}

/// Many more things on both sides of the course: three of ten keep hopping, and the others lie on piles.
pub fn more(count: usize, mut add: impl FnMut(Thing)) {
    let hopping = count * 3 / 10;
    for n in 0..hopping {
        let pos = vec3(-36.0 + (n % 15) as f32 * 1.6, 1.0, -36.0 + (n / 15) as f32 * 1.4);
        let thing = if n % 2 == 0 { ball(pos, 0.6, n) } else { crate_at(pos, 0.6, n) };
        add(Thing { hops: true, touch: false, ..thing });
    }
    for n in 0..count - hopping {
        let (pile, floor) = (n / 5, n % 5);
        let pos = vec3(-36.0 + (pile % 14) as f32 * 1.8, 0.4 + floor as f32 * 0.8, 14.0 + (pile / 14) as f32 * 1.8);
        add(Thing { touch: false, ..crate_at(pos, 0.8, n) });
    }
}
