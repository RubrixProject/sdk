//! Tables compared with a simple model, and everything that keeps rows across versions.
#![allow(clippy::unwrap_used)]

use sdk::{glue::DynTable, prelude::*};
use std::collections::HashMap;

#[table(saved)]
struct Item {
    pos: Vec3,
    #[field(default = 5)]
    count: u16,
    fresh: bool,
    owner: Id<Item>,
    name: Text<12>,
}

#[test]
fn a_table_behaves_like_a_map_from_ids_to_rows() {
    let mut random = Random::new(3);
    let (mut table, mut model) = (Table::<Item>::default(), HashMap::new());
    let (mut known, mut gone) = (Vec::<Id<Item>>::new(), Vec::new());
    for n in 0..5000u32 {
        let any =
            |random: &mut Random, known: &[Id<Item>]| known.get(random.below(known.len() as u32) as usize).copied();
        match random.below(10) {
            0..5 => {
                let row = Item {
                    pos: Vec3::splat(n as f32),
                    count: n as u16,
                    fresh: n % 2 == 0,
                    name: "x".into(),
                    ..Item::default()
                };
                let id = table.insert(row);
                assert!(model.insert(id, row).is_none(), "an id was given twice");
                known.push(id);
            }
            5..8 => {
                if let Some(id) = any(&mut random, &known) {
                    assert_eq!(table.remove(id), model.remove(&id));
                    known.retain(|k| *k != id);
                    gone.push(id);
                }
            }
            _ => {
                if let Some(id) = any(&mut random, &known) {
                    *table.get_mut(id).unwrap().count = 9;
                    model.get_mut(&id).unwrap().count = 9;
                }
            }
        }
        assert_eq!(table.len(), model.len());
    }
    assert!(known.len() > 500 && gone.len() > 500);
    assert!(known.iter().all(|id| table.get(*id) == model.get(id).copied()));
    assert!(gone.iter().all(|id| !table.contains(*id) && table.get(*id).is_none()), "old ids find nothing");
    assert!(table.iter().all(|(id, row)| model[&id] == row));
    assert!(table.ids().iter().enumerate().all(|(row, id)| table.row(*id) == Some(row)));
}

#[test]
fn defaults_come_from_the_attribute() {
    let item = Item::default();
    assert_eq!((item.count, item.fresh, item.owner.is_none(), item.name.as_str()), (5, false, true, ""));
}

#[test]
fn retain_removes_only_what_it_should() {
    let mut table = Table::<Item>::default();
    let ids: Vec<_> = (0..100).map(|count| table.insert(Item { count, ..Item::default() })).collect();
    table.retain(|item| item.count % 3 == 0);
    let left: Vec<_> = ids.iter().filter_map(|id| table.get(*id)).map(|i| i.count).collect();
    assert_eq!(left, (0..100).step_by(3).collect::<Vec<_>>());
}

/// What the engine reads is the memory of the columns themselves.
#[test]
fn the_engine_sees_the_columns_as_bytes() {
    let mut table = Table::<Item>::default();
    table.insert(Item { pos: vec3(1.0, 2.0, 3.0), count: 0x0102, fresh: true, name: "äb".into(), ..Item::default() });
    let bytes = |column| DynTable::column(&table, column).bytes().to_vec();
    assert_eq!(bytes(0), [1.0f32, 2.0, 3.0].iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>());
    assert_eq!((bytes(1), bytes(2), bytes(3)), (vec![2, 1], vec![1], vec![0; 8]));
    assert_eq!(bytes(4), b"\xc3\xa4b\0\0\0\0\0\0\0\0\0");
}

mod names {
    use sdk::{glue::number_of, prelude::*};

    #[table]
    pub struct Before {
        pub hp: f32,
        pub speed: f32,
    }
    #[table(was = "Before")]
    pub struct After {
        pub speed: f32,
        #[field(was = "hp")]
        pub health: f32,
    }

    #[test]
    fn numbers_follow_the_first_name() {
        assert_eq!(After::SPEC.number, Before::SPEC.number);
        assert_eq!((After::SPEC.columns[1].name, After::SPEC.columns[1].number), ("health", number_of("hp")));
        assert_eq!(After::SPEC.columns[0].number, Before::SPEC.columns[1].number);
        // Part of every saved game, so it must never change.
        assert_eq!(number_of("hp"), 0x513ad265);
    }
}

mod marks {
    use sdk::prelude::*;

    #[table]
    pub struct Thing {
        #[field(position)]
        pub pos: Vec3,
        #[field(rotation)]
        pub angle: f32,
        #[field(scale)]
        pub size: Vec3,
        #[field(look)]
        pub look: Asset,
        #[field(colour)]
        pub colour: Colour,
        #[field(jump)]
        pub jumps: u8,
        pub speed: Vec3,
    }

    #[test]
    fn marked_fields_tell_the_engine_their_role() {
        let roles: Vec<_> = Thing::SPEC.columns.iter().map(|c| format!("{:?}", c.role)).collect();
        let expected = ["Position", "Rotation", "Scale", "Look", "Colour", "Jump"].map(|r| format!("Some({r})"));
        assert_eq!(roles[..6], expected);
        assert_eq!(roles[6], "None");
    }

    /// Whoever only sets a position sees a white block.
    #[test]
    fn rows_can_be_seen_from_the_start() {
        let thing = Thing::default();
        assert_eq!((thing.look, thing.size, thing.colour), (Asset::BLOCK, Vec3::ONE, Colour(0xffffff)));
        assert!(Asset::own(0).0 > Asset::FIGURE.0);
    }

    #[test]
    fn angles_and_directions_belong_together() {
        for n in 0..100 {
            let angle = n as f32 * 0.06 - 3.0;
            let ahead = Quat::from_rotation_y(angle) * Vec3::NEG_Z;
            assert!(direction_at(angle).abs_diff_eq(ahead, 1e-5), "{angle}");
            assert!((angle_towards(ahead * 3.0 + Vec3::Y) - angle).abs() < 1e-5, "{angle}");
        }
        assert_eq!((angle_towards(Vec3::ZERO), angle_towards(Vec3::NEG_Z)), (0.0, 0.0));
    }
}

#[test]
fn random_numbers_stay_in_their_range_and_repeat() {
    let (mut a, mut b) = (Random::new(9), Random::new(9));
    let mut sum = 0.0;
    for _ in 0..10_000 {
        let v = a.range(-2.0..3.0);
        assert!((-2.0..3.0).contains(&v) && v == b.range(-2.0..3.0));
        assert!(a.below(7) < 7 && b.below(7) < 7);
        sum += v;
    }
    assert!((sum / 10_000.0 - 0.5).abs() < 0.05);
    assert_eq!(a.below(0), 0);
}
