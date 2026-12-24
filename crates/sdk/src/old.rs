use crate::{Value, glue::number_of};
use game_interface::{
    RowId,
    description::Kind,
    inbox::{self, OldColumn},
    records::Records,
};

/// The tables of the previous version of the game, for [`Game::migrate`](crate::Game::migrate).
///
/// Names are those the old code used. If a table or field had been renamed with `was`, use the
/// first name.
pub struct Old<'a> {
    list: &'a [u8],
}

impl<'a> Old<'a> {
    pub(crate) fn new(list: &'a [u8]) -> Old<'a> {
        Old { list }
    }
    /// A table by its old name.
    pub fn table(&self, name: &str) -> Option<OldTable<'a>> {
        self.number(number_of(name))
    }
    pub(crate) fn number(&self, number: u32) -> Option<OldTable<'a>> {
        let tables = Records::new(self.list).flatten().filter(|r| r.kind == inbox::kinds::OLD_TABLE);
        tables.filter_map(|r| OldTable::read(r.payload)).find(|t| t.number == number)
    }
}

/// One table of the previous version. Its rows have the same order as in the new table, until you
/// insert or remove rows there.
#[derive(Clone, Copy)]
pub struct OldTable<'a> {
    number: u32,
    pub(crate) generation: u32,
    rows: usize,
    columns: &'a [u8],
    ids: &'a [u8],
    payload: &'a [u8],
}

impl<'a> OldTable<'a> {
    fn read(payload: &'a [u8]) -> Option<OldTable<'a>> {
        let (head, rest) = payload.split_at_checked(size_of::<inbox::OldTable>())?;
        let head: inbox::OldTable = bytemuck::pod_read_unaligned(head);
        let (columns, rest) = rest.split_at_checked(head.columns as usize * size_of::<OldColumn>())?;
        let ids = rest.get(..head.rows as usize * size_of::<RowId>())?;
        Some(OldTable {
            number: head.number,
            generation: head.generation,
            rows: head.rows as usize,
            columns,
            ids,
            payload,
        })
    }
    /// Number of rows.
    pub fn len(&self) -> usize {
        self.rows
    }
    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }
    /// All values of a field by its old name. `None` if there was no such field, or if it had
    /// another type than `V`.
    pub fn column<V: Value>(&self, name: &str) -> Option<impl Iterator<Item = V> + 'a> {
        let size = size_of::<V>();
        Some(self.find(number_of(name), V::KIND, size as u16)?.chunks_exact(size).map(V::read))
    }
    pub(crate) fn row_ids(&self) -> impl Iterator<Item = RowId> + 'a {
        self.ids.as_chunks::<{ size_of::<RowId>() }>().0.iter().map(|id| RowId(u64::from_le_bytes(*id)))
    }
    pub(crate) fn find(&self, number: u32, kind: Kind, size: u16) -> Option<&'a [u8]> {
        let mut columns = self
            .columns
            .as_chunks::<{ size_of::<OldColumn>() }>()
            .0
            .iter()
            .map(|c| bytemuck::pod_read_unaligned::<OldColumn>(c));
        let fits = |c: &OldColumn| c.number == number && c.kind == kind as u16 && c.size == size;
        let found = columns.find(fits)?;
        self.payload.get(found.values as usize..)?.get(..self.rows * size as usize)
    }
}
