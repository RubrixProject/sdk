use crate::{Body, Colour};
use bytemuck::{Pod, TransparentWrapper, Zeroable};
use game_interface::{RowId, description::Kind, looks};
use glam::{Quat, Vec2, Vec3};

/// Something a field of a table can hold: numbers, `bool`, vectors, rotations, [`Id`](crate::Id),
/// [`Asset`], [`Colour`], [`Text`] and `[u8; N]`.
#[diagnostic::on_unimplemented(
    message = "a table cannot hold `{Self}`",
    label = "not a type for a table field",
    note = "use numbers, bool, Vec2, Vec3, Quat, Id<Row>, Asset, Colour, Text<N> or [u8; N]. Lists belong into a table of their own"
)]
pub trait Value: Copy + PartialEq + core::fmt::Debug + 'static {
    #[doc(hidden)]
    const KIND: Kind;
    /// For row ids: the number of their table.
    #[doc(hidden)]
    const OF: u32 = 0;
    /// The values as the engine reads them.
    #[doc(hidden)]
    fn bytes(values: &[Self]) -> &[u8];
    /// Reads one value. Bytes that are no valid value become zero.
    #[doc(hidden)]
    fn read(bytes: &[u8]) -> Self;
}

macro_rules! plain {
    ($($t:ty: $kind:ident),*) => {$(
        impl Value for $t {
            const KIND: Kind = Kind::$kind;
            fn bytes(values: &[Self]) -> &[u8] {
                bytemuck::cast_slice(values)
            }
            fn read(bytes: &[u8]) -> Self {
                bytemuck::pod_read_unaligned(bytes)
            }
        }
    )*};
}
plain!(u8: U8, i8: I8, u16: U16, i16: I16, u32: U32, i32: I32, u64: U64, i64: I64, f32: F32, f64: F64);
plain!(Vec2: Vec2, Vec3: Vec3, Quat: Quat, RowId: Row, Asset: Asset, Colour: U32, Body: U8);

impl Value for bool {
    const KIND: Kind = Kind::Bool;
    fn bytes(values: &[Self]) -> &[u8] {
        bytemuck::cast_slice(values)
    }
    fn read(bytes: &[u8]) -> Self {
        bytes[0] == 1
    }
}

impl<const N: usize> Value for [u8; N] {
    const KIND: Kind = Kind::Bytes;
    fn bytes(values: &[Self]) -> &[u8] {
        values.as_flattened()
    }
    fn read(bytes: &[u8]) -> Self {
        core::array::from_fn(|i| bytes[i])
    }
}

/// Number of a model, sound or other asset. The default is "none".
///
/// The named ones are models that every engine has. All fit into a cube of one metre around their
/// origin, except the capsule and the figure. What points to the front looks along `-z`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Pod, Zeroable)]
pub struct Asset(pub u64);

impl Asset {
    pub const NONE: Asset = Asset(0);
    pub const BLOCK: Asset = Asset(looks::BLOCK);
    /// A ramp that rises towards the front.
    pub const WEDGE: Asset = Asset(looks::WEDGE);
    pub const BALL: Asset = Asset(looks::BALL);
    pub const CYLINDER: Asset = Asset(looks::CYLINDER);
    /// Two metres tall.
    pub const CAPSULE: Asset = Asset(looks::CAPSULE);
    pub const CONE: Asset = Asset(looks::CONE);
    /// Flat, seen from above.
    pub const PLANE: Asset = Asset(looks::PLANE);
    /// A person, 1.8 metres tall, whose origin is between the feet.
    pub const FIGURE: Asset = Asset(looks::FIGURE);

    /// An asset of your game. You choose the numbers.
    pub const fn own(number: u32) -> Asset {
        Asset(looks::FIRST_OWN + number as u64)
    }
}

/// Sounds that every engine has, for [`World::play_sound`](crate::World::play_sound).
pub mod sounds {
    use super::Asset;
    use game_interface::sounds as numbers;

    pub const TAP: Asset = Asset(numbers::TAP);
    pub const THUD: Asset = Asset(numbers::THUD);
    pub const JUMP: Asset = Asset(numbers::JUMP);
    pub const LAND: Asset = Asset(numbers::LAND);
    pub const COIN: Asset = Asset(numbers::COIN);
    pub const THROW: Asset = Asset(numbers::THROW);
    pub const CRASH: Asset = Asset(numbers::CRASH);
    pub const WIN: Asset = Asset(numbers::WIN);
}

/// Effects that every engine has, for [`World::show_effect`](crate::World::show_effect).
pub mod effects {
    use super::Asset;
    use game_interface::effects as numbers;

    pub const SPARKS: Asset = Asset(numbers::SPARKS);
    pub const DUST: Asset = Asset(numbers::DUST);
    pub const SMOKE: Asset = Asset(numbers::SMOKE);
    pub const GLITTER: Asset = Asset(numbers::GLITTER);
}

/// Text with up to `N` bytes, for names and short messages in a table.
///
/// ```
/// let name: sdk::Text<8> = "Zoë the Great".into();
/// assert_eq!(name.as_str(), "Zoë the"); // cut off after 8 bytes, never inside a character
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, TransparentWrapper)]
#[repr(transparent)]
pub struct Text<const N: usize>([u8; N]);

impl<const N: usize> Value for Text<N> {
    const KIND: Kind = Kind::Text;
    fn bytes(values: &[Self]) -> &[u8] {
        Text::peel_slice(values).as_flattened()
    }
    fn read(bytes: &[u8]) -> Self {
        core::str::from_utf8(bytes).unwrap_or("").into()
    }
}

impl<const N: usize> Text<N> {
    pub const EMPTY: Text<N> = Text([0; N]);

    pub fn as_str(&self) -> &str {
        let end = self.0.iter().position(|b| *b == 0).unwrap_or(N);
        core::str::from_utf8(&self.0[..end]).unwrap_or("")
    }
}
impl<const N: usize> From<&str> for Text<N> {
    fn from(text: &str) -> Self {
        let text = text.split('\0').next().unwrap_or("");
        let mut end = text.len().min(N);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let mut bytes = [0; N];
        bytes[..end].copy_from_slice(&text.as_bytes()[..end]);
        Text(bytes)
    }
}
impl<const N: usize> Default for Text<N> {
    fn default() -> Self {
        Text::EMPTY
    }
}
impl<const N: usize> core::fmt::Debug for Text<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.as_str().fmt(f)
    }
}
impl<const N: usize> core::fmt::Display for Text<N> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}
