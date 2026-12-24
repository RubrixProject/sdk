use crate::glue::Column;
use bytemuck::TransparentWrapper;
use core::marker::PhantomData;
use game_interface::{
    RowId,
    description::{Kind, TableSpec},
};

/// A struct with `#[table]` above it: one row of a [`Table`].
///
/// - Add `owner` to send only to the row's player, `near` for 32 m or `important` for priority.
/// - `#[table(replicated)]`: players receive the rows. `#[table(saved)]`: saved games contain them.
/// - `#[field(default = 100.0)]` above a field sets the value it has in `Default`, and in rows that
///   were made before the field existed.
/// - Renaming needs one more word, or the old values are lost: `#[field(was = "hp")] health: f32`,
///   and `#[table(was = "Monster")] struct Enemy`. If you rename again, keep the first name.
///
/// # Rows that players see
///
/// A row is shown if one of its fields is marked `position` and another one `look`:
///
/// ```
/// # use sdk::prelude::*;
/// #[table(replicated)]
/// struct Coin {
///     #[field(position)]
///     pos: Vec3,
///     #[field(look, default = Asset::CYLINDER)]
///     look: Asset,
///     #[field(colour, default = Colour(0xffd24a))]
///     colour: Colour,
/// }
/// ```
///
/// | Mark | Field | Without `default` |
/// |---|---|---|
/// | `position` | `Vec3`, in metres. `y` points up | the origin |
/// | `look` | [`Asset`](crate::Asset). `Asset::NONE` hides the row | a block |
/// | `rotation` | `Quat`, or `f32`: the angle around the vertical axis, see [`angle_towards`](crate::angle_towards) | not turned |
/// | `scale` | `f32`, or `Vec3` | 1 |
/// | `colour` | [`Colour`](crate::Colour) | white |
/// | `jump` | `u8` to `u64` | 0 |
///
/// # Rows with a body
///
/// A row with a field marked `body` falls, collides or walks. The engine writes its new place into the same fields
/// before every tick. If you change them, the body follows you.
///
/// | Mark | Field | Without `default` |
/// |---|---|---|
/// | `body` | [`Body`](crate::Body) | [`Body::FREE`](crate::Body::FREE) |
/// | `solid` | [`Asset`](crate::Asset): its solid form, if that is not the one of its look | the form of the look |
/// | `velocity` | `Vec3`, in metres per second. Set `y` to let a character jump | 0 |
/// | `spin` | `Vec3`: turning around this direction, in radians per second | 0 |
/// | `mass` | `f32`, in kilograms | from the size |
/// | `friction`, `bounce` | `f32`, both from 0 to 1 | 0.6 and 0 |
/// | `walk` | `Vec3`: where a character wants to go, and how fast | stands |
/// | `ground` | `bool`: whether a character stands on something. The engine writes it | |
/// | `touch` | `bool`: whether you want to hear what it touches, see [`World::touches`](crate::World::touches) | `true` |
///
/// Without a field marked `rotation`, a body does not turn. With an `f32` it only turns around the vertical axis.
///
/// # Cameras and words
///
/// | Mark | Field | Without `default` |
/// |---|---|---|
/// | `follow` | [`Id`] of the row that a camera looks at | no camera |
/// | `eye` | `Vec3`: the point it looks at, seen from the place of that row | 1.5 m above it |
/// | `distance` | `f32`: how far behind that point the camera is. 0 looks through the eyes of the row | 5 |
/// | `words` | [`Text`](crate::Text): one line on the screen | nothing |
/// | `screen` | `Vec2`: where on the screen, from `(0, 0)` in the upper left corner to `(1, 1)` | the middle |
/// | `size` | `f32`: how high the line is, in parts of the height of the screen | 0.04 |
/// | `player` | `u32`: whose camera or words these are. Without this field, everybody's | 0 |
///
/// Players turn the camera themselves, and [`Input::angle`](crate::Input::angle) tells you where they look.
///
/// # Places that change at once
///
/// Between two ticks, a moving row is shown between its last two places. If it should appear in
/// another place at once, for example after using a portal, change its `jump` number in the same
/// tick. New rows need no such thing.
///
/// A mark on a field that cannot be used for it is an error:
///
/// ```compile_fail
/// # use sdk::prelude::*;
/// #[table]
/// struct Coin {
///     #[field(position)]
///     pos: Vec2,
/// }
/// ```
#[diagnostic::on_unimplemented(message = "`{Self}` is not a table row", note = "write #[table] above the struct")]
pub trait Row: Copy + Default + 'static {
    /// Shared slices of all fields, see [`Table::columns`].
    type Columns<'a>;
    /// Mutable slices of all fields, see [`Table::columns_mut`].
    type ColumnsMut<'a>;
    /// References to the fields of one row, see [`Table::get_mut`].
    type Mut<'a>;

    #[doc(hidden)]
    const NUMBER: u32;
    #[doc(hidden)]
    const SPEC: TableSpec;
    #[doc(hidden)]
    type Data: Default;
    #[doc(hidden)]
    fn push(data: &mut Self::Data, row: Self);
    #[doc(hidden)]
    fn swap_remove(data: &mut Self::Data, row: usize) -> Self;
    #[doc(hidden)]
    fn get(data: &Self::Data, row: usize) -> Self;
    #[doc(hidden)]
    fn get_mut(data: &mut Self::Data, row: usize) -> Self::Mut<'_>;
    #[doc(hidden)]
    fn columns(data: &Self::Data) -> Self::Columns<'_>;
    #[doc(hidden)]
    fn columns_mut(data: &mut Self::Data) -> Self::ColumnsMut<'_>;
    #[doc(hidden)]
    fn column(data: &Self::Data, column: usize) -> &dyn Column;
    #[doc(hidden)]
    fn column_mut(data: &mut Self::Data, column: usize) -> &mut dyn Column;
    /// Makes a column as long as `rows`, with the default of the field.
    #[doc(hidden)]
    fn fill(data: &mut Self::Data, column: usize, rows: usize);
}

/// Names one row of a [`Table<T>`] for as long as the game runs. After the row is removed, the id
/// finds nothing. The default is an id of no row.
#[derive(TransparentWrapper)]
#[repr(transparent)]
#[transparent(RowId)]
pub struct Id<T>(RowId, PhantomData<fn() -> T>);

impl<T> Id<T> {
    /// An id that never finds a row.
    pub const NONE: Id<T> = Id(RowId::NONE, PhantomData);

    pub fn is_none(self) -> bool {
        self.0.is_none()
    }
    /// The engine names rows together with the number of their table.
    pub(crate) fn of(table: u32, row: RowId) -> Option<Id<T>>
    where
        T: Row,
    {
        (table == T::NUMBER && !row.is_none()).then_some(Id(row, PhantomData))
    }
    pub(crate) fn raw(self) -> RowId {
        self.0
    }
    /// A small number that no other row of the table has at this moment.
    pub fn slot(self) -> usize {
        self.0.slot() as usize
    }
}
// Written out, because derive would ask for the same abilities of T.
impl<T> Clone for Id<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Id<T> {}
impl<T> Default for Id<T> {
    fn default() -> Self {
        Id::NONE
    }
}
impl<T> PartialEq for Id<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl<T> Eq for Id<T> {}
impl<T> core::hash::Hash for Id<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
impl<T> core::fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.is_none() { f.write_str("none") } else { write!(f, "{}#{}", self.0.slot(), self.0.generation()) }
    }
}
impl<T: Row> crate::Value for Id<T> {
    const KIND: Kind = Kind::Row;
    const OF: u32 = T::NUMBER;
    fn bytes(values: &[Self]) -> &[u8] {
        bytemuck::cast_slice(TransparentWrapper::peel_slice(values))
    }
    fn read(bytes: &[u8]) -> Self {
        Id(bytemuck::pod_read_unaligned(bytes), PhantomData)
    }
}

const GONE: u32 = u32::MAX;

/// Rows of the same type, stored field by field. The engine reads them after every tick.
///
/// Rows have no fixed place: removing one moves the last row into the gap. Keep an [`Id`] to find
/// a row again.
pub struct Table<T: Row> {
    data: T::Data,
    ids: Vec<RowId>,
    /// slot -> row, or [`GONE`]
    rows: Vec<u32>,
    free: Vec<u32>,
    generation: u32,
}

impl<T: Row> Default for Table<T> {
    fn default() -> Self {
        Table { data: T::Data::default(), ids: Vec::new(), rows: Vec::new(), free: Vec::new(), generation: 0 }
    }
}

impl<T: Row> Table<T> {
    pub fn len(&self) -> usize {
        self.ids.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// Adds a row and gives it a new id.
    pub fn insert(&mut self, row: T) -> Id<T> {
        let slot = self.free.pop().unwrap_or_else(|| {
            self.rows.push(GONE);
            (self.rows.len() - 1) as u32
        });
        // After four billion rows the count starts again, and leaves out the zero.
        self.generation = self.generation.checked_add(1).unwrap_or(1);
        let id = RowId::new(slot, self.generation);
        self.rows[slot as usize] = self.ids.len() as u32;
        self.ids.push(id);
        T::push(&mut self.data, row);
        Id(id, PhantomData)
    }
    /// Removes a row, if it is still there. The last row takes its place.
    pub fn remove(&mut self, id: Id<T>) -> Option<T> {
        self.row(id).map(|row| self.remove_row(row))
    }
    /// Removes the row at this place. The last row takes its place.
    ///
    /// # Panics
    /// If `row` is not smaller than `len()`.
    pub fn remove_row(&mut self, row: usize) -> T {
        let id = self.ids.swap_remove(row);
        self.rows[id.slot() as usize] = GONE;
        self.free.push(id.slot());
        if let Some(moved) = self.ids.get(row) {
            self.rows[moved.slot() as usize] = row as u32;
        }
        T::swap_remove(&mut self.data, row)
    }
    /// Removes all rows for which `keep` is false.
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        for row in (0..self.len()).rev() {
            if !keep(&T::get(&self.data, row)) {
                self.remove_row(row);
            }
        }
    }
    pub fn clear(&mut self) {
        self.retain(|_| false);
    }

    /// Where the row is now: its place in the slices of [`columns`](Table::columns). `None` if it was removed.
    #[inline]
    pub fn row(&self, id: Id<T>) -> Option<usize> {
        self.rows().find(id)
    }
    fn rows(&self) -> Rows<'_, T> {
        Rows { ids: &self.ids, rows: &self.rows, row: PhantomData }
    }
    pub fn contains(&self, id: Id<T>) -> bool {
        self.row(id).is_some()
    }
    /// A copy of the row, if it is still there.
    pub fn get(&self, id: Id<T>) -> Option<T> {
        self.row(id).map(|row| T::get(&self.data, row))
    }
    /// The fields of the row, to change: `if let Some(u) = units.get_mut(id) { *u.hp -= 1.0 }`
    pub fn get_mut(&mut self, id: Id<T>) -> Option<T::Mut<'_>> {
        self.row(id).map(|row| T::get_mut(&mut self.data, row))
    }
    /// The ids of all rows, in the order of the slices of [`columns`](Table::columns).
    #[inline]
    pub fn ids(&self) -> &[Id<T>] {
        TransparentWrapper::wrap_slice(&self.ids)
    }
    /// Copies of all rows. Convenient; [`columns`](Table::columns) is faster.
    pub fn iter(&self) -> impl Iterator<Item = (Id<T>, T)> + '_ {
        self.ids.iter().enumerate().map(|(row, id)| (Id(*id, PhantomData), T::get(&self.data, row)))
    }

    /// One slice for each field. The fast way through a table.
    #[inline]
    pub fn columns(&self) -> T::Columns<'_> {
        T::columns(&self.data)
    }
    /// One slice for each field, to change: `for hp in units.columns_mut().hp { *hp += 1.0 }`
    #[inline]
    pub fn columns_mut(&mut self) -> T::ColumnsMut<'_> {
        T::columns_mut(&mut self.data)
    }
    /// Like [`columns_mut`](Table::columns_mut), and rows can be found by their id meanwhile:
    ///
    /// ```
    /// # use sdk::prelude::*;
    /// # #[table] struct Unit { pos: Vec3, target: Id<Unit> }
    /// # let mut units = Table::<Unit>::default();
    /// let (rows, unit) = units.split();
    /// for i in 0..rows.len() {
    ///     if let Some(target) = rows.find(unit.target[i]) {
    ///         unit.pos[i] = unit.pos[target];
    ///     }
    /// }
    /// ```
    #[inline]
    pub fn split(&mut self) -> (Rows<'_, T>, T::ColumnsMut<'_>) {
        (Rows { ids: &self.ids, rows: &self.rows, row: PhantomData }, T::columns_mut(&mut self.data))
    }
}

/// Finds rows of a table while its columns are changed. See [`Table::split`].
pub struct Rows<'a, T> {
    ids: &'a [RowId],
    rows: &'a [u32],
    row: PhantomData<T>,
}

impl<T> Rows<'_, T> {
    /// Where the row is now. `None` if it was removed.
    #[inline]
    pub fn find(&self, id: Id<T>) -> Option<usize> {
        let row = *self.rows.get(id.slot())? as usize;
        (self.ids.get(row) == Some(&id.0)).then_some(row)
    }
    /// The id of the row at this place.
    #[inline]
    pub fn id(&self, row: usize) -> Id<T> {
        Id(self.ids[row], PhantomData)
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.ids.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}

impl<T: Row> crate::glue::AnyTable for Table<T> {
    const SPEC: TableSpec = T::SPEC;
}

impl<T: Row> crate::glue::DynTable for Table<T> {
    fn ids(&self) -> &[RowId] {
        &self.ids
    }
    fn generation(&self) -> u32 {
        self.generation
    }
    fn column(&self, column: usize) -> &dyn Column {
        T::column(&self.data, column)
    }
    fn change(&mut self, column: usize, id: RowId, value: &[u8]) {
        if let Some(row) = self.row(Id(id, PhantomData)) {
            T::column_mut(&mut self.data, column).set(row, value);
        }
    }
    fn load(&mut self, old: &crate::OldTable<'_>) {
        self.generation = old.generation;
        self.ids.clear();
        self.ids.extend(old.row_ids());
        let slots = self.ids.iter().map(|id| id.slot() as usize + 1).max().unwrap_or(0);
        self.rows.clear();
        self.rows.resize(slots, GONE);
        for (row, id) in self.ids.iter().enumerate() {
            self.rows[id.slot() as usize] = row as u32;
        }
        self.free.clear();
        self.free.extend((0..slots as u32).rev().filter(|s| self.rows[*s as usize] == GONE));
        for (index, spec) in T::SPEC.columns.iter().enumerate() {
            if let Some(values) = old.find(spec.number, spec.kind, spec.size) {
                T::column_mut(&mut self.data, index).load(values);
            } else {
                T::column_mut(&mut self.data, index).load(&[]);
            }
            T::fill(&mut self.data, index, self.ids.len());
        }
    }
}
