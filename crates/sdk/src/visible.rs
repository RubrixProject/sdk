//! What makes a row visible: a place, a look, a colour, and the direction it faces. And which types fit which mark.

use crate::Asset;
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec2, Vec3, vec2, vec3};

/// A colour as in web pages: `Colour(0xff8800)` is orange. The default is white.
///
/// The colours of a model are multiplied with it. White leaves them as they are, and black makes
/// everything black.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Pod, Zeroable)]
pub struct Colour(pub u32);

impl Colour {
    pub const WHITE: Colour = Colour(0xffffff);
}
impl Default for Colour {
    fn default() -> Self {
        Colour::WHITE
    }
}

/// The angle for a field marked `rotation`, so that a model looks along a direction. Only the
/// horizontal part of the direction counts.
///
/// ```
/// use sdk::prelude::*;
/// let angle = angle_towards(vec3(3.0, 0.5, 0.0));
/// assert!(direction_at(angle).abs_diff_eq(Vec3::X, 1e-6));
/// ```
pub fn angle_towards(direction: Vec3) -> f32 {
    // Not `-direction.z`: the angle of two negative zeros is half a circle.
    vec2(0.0 - direction.z, 0.0 - direction.x).to_angle()
}

/// The direction along which a model with this angle looks. Its length is 1. Angle 0 looks along
/// `-z`, and larger angles turn it to the left.
pub fn direction_at(angle: f32) -> Vec3 {
    let v = Vec2::from_angle(angle);
    vec3(-v.y, 0.0, -v.x)
}

/// The marks of `#[field(...)]` that say what the engine does with a field. Not for authors.
pub mod roles {
    use super::*;
    use crate::{Id, Row, Text};
    use game_interface::{description::Role, usual};

    macro_rules! role {
        ($name:ident, $wrong:literal, $note:literal, $($fits:ty = $start:expr),+) => {
            #[diagnostic::on_unimplemented(message = $wrong, label = "this type does not fit the mark", note = $note)]
            pub trait $name: Sized {
                const ROLE: Role = Role::$name;
                /// What a field has if its author says nothing.
                const START: Self;
            }
            $(impl $name for $fits { const START: $fits = $start; })+
        };
    }
    role!(Position, "`{Self}` is not a position", "a position is a Vec3, in metres", Vec3 = Vec3::ZERO);
    role!(
        Rotation,
        "`{Self}` is not a rotation",
        "a rotation is a Quat, or an f32 with the angle around the vertical axis. `angle_towards` makes one",
        Quat = Quat::IDENTITY,
        f32 = 0.0
    );
    role!(
        Scale,
        "`{Self}` is not a scale",
        "a scale is an f32, or a Vec3 with one number for each direction",
        f32 = 1.0,
        Vec3 = Vec3::ONE
    );
    role!(Look, "`{Self}` is not a look", "a look is an Asset, for example Asset::BALL", Asset = Asset::BLOCK);
    role!(
        Colour,
        "`{Self}` is not a colour",
        "use Colour, for example Colour(0xff8800)",
        super::Colour = super::Colour::WHITE
    );
    role!(
        Jump,
        "`{Self}` cannot count jumps",
        "use u8, u16, u32 or u64, and add 1 with `wrapping_add` when the row jumps to another place",
        u8 = 0,
        u16 = 0,
        u32 = 0,
        u64 = 0
    );
    role!(Body, "`{Self}` is not a body", "use Body, for example Body::RESTS", crate::Body = crate::Body::FREE);
    role!(
        Solid,
        "`{Self}` is not a solid form",
        "a solid form is an Asset, for example Asset::BALL",
        Asset = Asset::NONE
    );
    role!(Velocity, "`{Self}` is not a speed", "a speed is a Vec3, in metres per second", Vec3 = Vec3::ZERO);
    role!(
        Spin,
        "`{Self}` is not a turning speed",
        "a turning speed is a Vec3, in radians per second",
        Vec3 = Vec3::ZERO
    );
    role!(Mass, "`{Self}` is not a mass", "a mass is an f32, in kilograms", f32 = 0.0);
    role!(Friction, "`{Self}` is not a friction", "a friction is an f32 from 0 to 1", f32 = usual::FRICTION);
    role!(Bounce, "`{Self}` cannot say how a row bounces", "use an f32 from 0 to 1", f32 = 0.0);
    role!(Walk, "`{Self}` is not a way to go", "use a Vec3, in metres per second", Vec3 = Vec3::ZERO);
    role!(Ground, "`{Self}` cannot say whether a row stands", "use a bool", bool = false);
    role!(Touch, "`{Self}` cannot say whether you want to hear about touches", "use a bool", bool = true);
    role!(
        Eye,
        "`{Self}` is not a point to look at",
        "use a Vec3, seen from the row",
        Vec3 = Vec3::from_array(usual::EYE)
    );
    role!(Distance, "`{Self}` is not a distance", "a distance is an f32, in metres", f32 = usual::DISTANCE);
    role!(Player, "`{Self}` is not a player", "a player is a u32, as in `Input::player`", u32 = 0);
    role!(Screen, "`{Self}` is not a place on the screen", "use a Vec2 from (0, 0) to (1, 1)", Vec2 = Vec2::splat(0.5));
    role!(
        Size,
        "`{Self}` is not the size of a line",
        "use an f32, in parts of the height of the screen",
        f32 = usual::SIZE
    );

    #[diagnostic::on_unimplemented(
        message = "a camera cannot follow `{Self}`",
        label = "this type does not fit the mark",
        note = "use the Id of a row with a position, for example Id<Person>"
    )]
    pub trait Follow: Sized {
        const ROLE: Role = Role::Follow;
        const START: Self;
    }
    impl<T: Row> Follow for Id<T> {
        const START: Id<T> = Id::NONE;
    }

    #[diagnostic::on_unimplemented(
        message = "`{Self}` cannot hold words for the screen",
        label = "this type does not fit the mark",
        note = "use Text, for example Text<32>"
    )]
    pub trait Words: Sized {
        const ROLE: Role = Role::Words;
        const START: Self;
    }
    impl<const N: usize> Words for Text<N> {
        const START: Text<N> = Text::EMPTY;
    }
}
