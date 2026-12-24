//! What a row does in the world of physics, and what the engine tells about it.

use bytemuck::{Pod, Zeroable};
use game_interface::{
    RowId, bodies,
    inbox::{self, RowOf},
};
use glam::Vec3;

use crate::{Id, Row};

/// How a row takes part in physics, for a field marked `body`. The default is [`Body::FREE`].
///
/// ```
/// use sdk::prelude::*;
///
/// #[table]
/// struct Crate {
///     #[field(position)]
///     pos: Vec3,
///     #[field(rotation)]
///     turn: Quat,
///     #[field(look)]
///     look: Asset,
///     #[field(body)]
///     body: Body,
///     #[field(velocity)]
///     speed: Vec3,
/// }
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Pod, Zeroable)]
pub struct Body(pub u8);

impl Body {
    /// The row has no body.
    pub const NONE: Body = Body(bodies::NONE);
    /// Stays where it is, and stops everything else: walls and floors.
    pub const RESTS: Body = Body(bodies::RESTS);
    /// Goes where the game puts it, and takes along or pushes away what is in its way: lifts and doors.
    pub const MOVED: Body = Body(bodies::MOVED);
    /// Falls, rolls and collides.
    pub const FREE: Body = Body(bodies::FREE);
    /// Stands upright and walks where the field marked `walk` says. Climbs stairs by itself.
    pub const CHARACTER: Body = Body(bodies::CHARACTER);
    /// Notices what is inside, and stops nothing. Needs a field marked `touch`.
    pub const ZONE: Body = Body(bodies::ZONE);
}
impl Default for Body {
    fn default() -> Self {
        Body::FREE
    }
}

/// What was in the way of [`World::cast_ray`](crate::World::cast_ray) or [`World::cast_ball`](crate::World::cast_ball).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The number that you gave to the question.
    pub number: u32,
    /// Metres from the start.
    pub distance: f32,
    pub point: Vec3,
    /// Away from the surface.
    pub normal: Vec3,
    row: RowId,
    table: u32,
}

impl Hit {
    pub(crate) fn new(hit: &inbox::Hit) -> Option<Hit> {
        (hit.hit != 0).then(|| Hit {
            number: hit.number,
            distance: hit.distance,
            point: hit.point.into(),
            normal: hit.normal.into(),
            row: hit.row,
            table: hit.table,
        })
    }
    /// The row that was hit, if it is one of this table: `if let Some(crate) = hit.row::<Crate>()`.
    pub fn row<T: Row>(&self) -> Option<Id<T>> {
        Id::of(self.table, self.row)
    }
}

/// Rows near a point, the nearest first. The answer to [`World::look_around`](crate::World::look_around).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    /// The number that you gave to the question.
    pub number: u32,
    pub(crate) rows: Vec<RowOf>,
}

impl Found {
    /// All rows of one table: `for coin in found.rows::<Coin>()`.
    pub fn rows<T: Row>(&self) -> impl Iterator<Item = Id<T>> + '_ {
        self.rows.iter().filter_map(|r| Id::of(r.table, r.row))
    }
}

/// A row with a field marked `touch` began or stopped touching something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// False if it ended.
    pub begins: bool,
    /// How fast the two came together, in metres per second. 0 for zones.
    pub speed: f32,
    pub point: Vec3,
    /// Towards the row that asked.
    pub normal: Vec3,
    row: (u32, RowId),
    other: (u32, RowId),
}

impl Touch {
    pub(crate) fn new(t: &inbox::Touch) -> Touch {
        Touch {
            begins: t.begins != 0,
            speed: t.speed,
            point: t.point.into(),
            normal: t.normal.into(),
            row: (t.table, t.row),
            other: (t.other_table, t.other),
        }
    }
    /// The row with the field marked `touch`, if it is one of this table.
    pub fn row<T: Row>(&self) -> Option<Id<T>> {
        Id::of(self.row.0, self.row.1)
    }
    /// What it touches, if that is a row of this table.
    pub fn other<T: Row>(&self) -> Option<Id<T>> {
        Id::of(self.other.0, self.other.1)
    }
}
