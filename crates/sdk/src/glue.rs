//! Between the macros, the engine and the game. Not for authors, and changes without notice.

use crate::{Game, Old, OldTable, Value, World};
use game_interface::{
    RowId,
    inbox::{self, Changes},
    records::Records,
};

pub use crate::visible::roles;
pub use game_interface::{
    Level,
    description::{ColumnSpec, Kind, TableSpec, encode, encoded_len, marks},
};

/// The permanent number of a table or field, made from its first name (FNV-1a).
///
/// Names stay the same when fields are added, removed or moved, so nobody has to number them.
pub const fn number_of(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let (mut hash, mut i) = (0x811c_9dc5u32, 0);
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u32).wrapping_mul(0x0100_0193);
        i += 1;
    }
    if hash == 0 { 1 } else { hash }
}

/// One column, whatever its type.
pub trait Column {
    fn bytes(&self) -> &[u8];
    /// Replaces everything. Leaves the column empty if the length does not fit.
    fn load(&mut self, bytes: &[u8]);
    fn set(&mut self, row: usize, value: &[u8]);
}

impl<V: Value> Column for Vec<V> {
    fn bytes(&self) -> &[u8] {
        V::bytes(self)
    }
    fn load(&mut self, bytes: &[u8]) {
        self.clear();
        self.extend(bytes.chunks_exact(size_of::<V>()).map(V::read));
    }
    fn set(&mut self, row: usize, value: &[u8]) {
        self[row] = V::read(value);
    }
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a table",
    label = "the engine cannot keep this",
    note = "store it in a Table, or write #[scratch] above the field if the game can rebuild it at any time"
)]
pub trait AnyTable {
    const SPEC: TableSpec;
}
pub const fn must_be_a_table<T: AnyTable>() {}

/// One table, whatever its rows.
pub trait DynTable {
    fn ids(&self) -> &[RowId];
    fn generation(&self) -> u32;
    fn column(&self, column: usize) -> &dyn Column;
    /// Sets one value. Does nothing if the row is gone.
    fn change(&mut self, column: usize, id: RowId, value: &[u8]);
    /// Replaces all rows with those of an old table.
    fn load(&mut self, old: &OldTable<'_>);
}

/// Written by `#[game]`.
pub trait Tables {
    /// Ticks per second.
    const TICKS: u32;
    const SPECS: &'static [TableSpec];
    fn table(&self, index: usize) -> &dyn DynTable;
    fn table_mut(&mut self, index: usize) -> &mut dyn DynTable;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Start,
    Tick,
    Migrate,
}

/// One call of the game, the same for modules and normal programs.
pub fn run<G: Game>(game: &mut G, world: &mut World, call: Call, inbox: &[u8]) {
    world.receive(inbox);
    match call {
        Call::Start => game.start(world),
        Call::Tick => {
            for record in Records::new(inbox).flatten().filter(|r| r.kind == inbox::kinds::CHANGES) {
                apply(game, record.payload);
            }
            if world.local.is_some() {
                game.predict(world);
            } else {
                game.tick(world);
            }
        }
        Call::Migrate => {
            let old = Old::new(inbox);
            for (index, spec) in G::SPECS.iter().enumerate() {
                if let Some(table) = old.number(spec.number) {
                    game.table_mut(index).load(&table);
                }
            }
            if world.local.is_none() {
                game.migrate(&old, world);
            }
        }
    }
}

/// Values that the engine changed, such as positions of physics bodies.
fn apply<G: Game>(game: &mut G, payload: &[u8]) -> Option<()> {
    let (head, rest) = payload.split_at_checked(size_of::<Changes>())?;
    let head: Changes = bytemuck::pod_read_unaligned(head);
    let table = G::SPECS.iter().position(|t| t.number == head.table)?;
    let fits = |c: &ColumnSpec| c.number == head.column && c.kind as u16 == head.kind && c.size == head.size;
    let column = G::SPECS[table].columns.iter().position(fits)?;
    let (ids, values) = rest.split_at_checked(head.count as usize * size_of::<RowId>())?;
    let table = game.table_mut(table);
    for (id, value) in ids.as_chunks::<{ size_of::<RowId>() }>().0.iter().zip(values.chunks_exact(head.size as usize)) {
        table.change(column, RowId(u64::from_le_bytes(*id)), value);
    }
    Some(())
}

/// Lines longer than this are cut off by the engine anyway.
#[cfg(not(target_arch = "wasm32"))]
pub fn log(level: Level, text: core::fmt::Arguments<'_>) {
    eprintln!("{level:?}: {text}");
}

#[cfg(target_arch = "wasm32")]
pub use module::{Slot, log};

/// The part that only a WebAssembly module needs. The only place in the SDK with `unsafe`.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code)]
mod module {
    use super::*;
    use core::cell::RefCell;
    use game_interface::live::{LiveColumn, LiveTable, Outbox};

    mod engine {
        #[link(wasm_import_module = "engine")]
        unsafe extern "C" {
            pub safe fn log(level: u32, text: u32, bytes: u32);
            pub safe fn panic(text: u32, bytes: u32);
        }
    }

    fn address<T: ?Sized>(of: *const T) -> u32 {
        of.cast::<u8>().addr() as u32
    }

    pub fn log(level: Level, text: core::fmt::Arguments<'_>) {
        let text = text.to_string();
        engine::log(level as u32, address(text.as_str()), text.len() as u32);
    }

    struct Running<G> {
        game: G,
        world: World,
        inbox: Vec<u64>,
        tables: Vec<LiveTable>,
        columns: Vec<LiveColumn>,
        outbox: Outbox,
    }

    /// Holds the game of a module.
    pub struct Slot<G>(RefCell<Option<Box<Running<G>>>>);

    // SAFETY: a module has one thread. The engine refuses modules that use the threads proposal.
    unsafe impl<G> Sync for Slot<G> {}

    impl<G: Game> Slot<G> {
        #[allow(clippy::new_without_default)]
        pub const fn new() -> Slot<G> {
            Slot(RefCell::new(None))
        }
        fn with<R>(&self, work: impl FnOnce(&mut Running<G>) -> R) -> R {
            let mut slot = self.0.borrow_mut();
            work(slot.get_or_insert_with(|| {
                std::panic::set_hook(Box::new(|info| {
                    let text = info.to_string();
                    engine::panic(address(text.as_str()), text.len() as u32);
                }));
                Box::new(Running {
                    game: G::default(),
                    world: World::new(),
                    inbox: Vec::new(),
                    tables: Vec::new(),
                    columns: Vec::new(),
                    outbox: Outbox::default(),
                })
            }))
        }
        pub fn reserve(&self, bytes: u32) -> u32 {
            self.with(|r| {
                r.inbox.resize((bytes as usize).div_ceil(8), 0);
                address(r.inbox.as_slice())
            })
        }
        pub fn call(&self, call: Call, bytes: u32) -> u32 {
            self.with(|r| {
                run(&mut r.game, &mut r.world, call, &bytemuck::cast_slice(&r.inbox)[..bytes as usize]);
                r.publish();
                address(&r.outbox)
            })
        }
    }

    impl<G: Game> Running<G> {
        /// Writes down where everything is now.
        fn publish(&mut self) {
            self.tables.clear();
            self.columns.clear();
            for (index, spec) in G::SPECS.iter().enumerate() {
                let table = self.game.table(index);
                for (column, spec) in spec.columns.iter().enumerate() {
                    let values = address(table.column(column).bytes());
                    self.columns.push(LiveColumn { values, stride: spec.size.into() });
                }
                self.tables.push(LiveTable {
                    rows: table.ids().len() as u32,
                    generation: table.generation(),
                    ids: address(table.ids()),
                    columns: 0, // the list may still move
                    column_count: spec.columns.len() as u32,
                });
            }
            let mut columns = address(self.columns.as_slice());
            for table in &mut self.tables {
                table.columns = columns;
                columns += table.column_count * size_of::<LiveColumn>() as u32;
            }
            let commands = self.world.commands();
            self.outbox = Outbox {
                tables: address(self.tables.as_slice()),
                table_count: self.tables.len() as u32,
                commands: address(commands),
                command_bytes: commands.len() as u32,
            };
        }
    }
}
