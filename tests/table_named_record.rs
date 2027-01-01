//! Inline record layouts, schema validation and row-local extras.

use std::sync::Arc;

use gd::{
    ColumnSpec, DataType, NamedRecord, NamedRecordTable, RecordWithExtras, Schema, TableError,
    UnknownFields, ValueRef,
};

#[derive(Clone, Debug)]
struct Point([i32; 4]);

impl NamedRecord for Point {
    const FIELD_COUNT: usize = 4;

    fn field(&self, column: usize) -> Option<ValueRef<'_>> {
        self.0.get(column).copied().map(ValueRef::I32)
    }
}

fn schema() -> Schema {
    Schema::new([
        ColumnSpec::new("x", DataType::I32).with_alias("first"),
        ColumnSpec::new("y", DataType::I32),
        ColumnSpec::new("z", DataType::I32),
        ColumnSpec::new("w", DataType::I32),
    ])
    .unwrap()
}

type OpenPoint = RecordWithExtras<Point>;

#[test]
fn one_schema_handle_and_one_buffer_for_both_layouts() {
    let header = size_of::<Arc<Schema>>() + size_of::<Vec<Point>>();

    assert_eq!(size_of::<NamedRecordTable<Point>>(), header);
    assert_eq!(size_of::<NamedRecordTable<OpenPoint>>(), header);
    assert_eq!(size_of::<Point>(), 16);
    assert_eq!(size_of::<OpenPoint>(), 16 + size_of::<usize>());

    let schema = Arc::new(schema());
    let mut table = NamedRecordTable::with_capacity(Arc::clone(&schema), 3).unwrap();

    for x in 0..3 {
        table.push(Point([x, 1, 2, 3])).unwrap();
    }

    assert_eq!(size_of_val(table.as_slice()), 3 * 16);

    let mut copy = table.clone();

    assert!(Arc::ptr_eq(&schema, &copy.schema_arc()));

    copy.as_mut_slice()[2].0[0] = 9;

    assert_eq!(copy.cell_named(2, "first"), Ok(ValueRef::I32(9)));
    assert_eq!(table.cell_named(2, "x"), Ok(ValueRef::I32(2)));
    assert_eq!(table.cell(2, 3), Ok(ValueRef::I32(3)));
    assert_eq!(
        table.cell(2, 4),
        Err(TableError::ColumnOutOfBounds {
            column: 4,
            column_count: 4
        })
    );

    assert_eq!(
        table.cell_named(3, "x"),
        Err(TableError::RowOutOfBounds {
            row: 3,
            row_count: 3
        })
    );
    assert_eq!(
        table.cell_named(0, "q"),
        Err(TableError::ColumnNotFound("q".into()))
    );
}

#[test]
fn constructor_requires_matching_width_and_extras_policy() {
    let one = Schema::new([ColumnSpec::new("x", DataType::I32)]).unwrap();

    assert!(matches!(
        NamedRecordTable::<Point>::new(one),
        Err(TableError::RowWidth {
            expected: 1,
            actual: 4
        })
    ));
    assert!(matches!(
        NamedRecordTable::<OpenPoint>::new(schema()),
        Err(TableError::SchemaMismatch)
    ));
    assert!(matches!(
        NamedRecordTable::<Point>::new(schema().with_unknown_fields(UnknownFields::Store)),
        Err(TableError::SchemaMismatch)
    ));
}

struct Reading {
    score: Option<i32>,
    label: String,
}

impl NamedRecord for Reading {
    const FIELD_COUNT: usize = 2;

    fn field(&self, column: usize) -> Option<ValueRef<'_>> {
        match column {
            0 => Some(self.score.map_or(ValueRef::Null, ValueRef::I32)),
            1 => Some(ValueRef::String(&self.label)),
            _ => None,
        }
    }
}

#[test]
fn validates_borrowed_fields_on_push_and_after_direct_edits() {
    let schema = |score| Schema::new([score, ColumnSpec::fixed_string("label", 2)]).unwrap();
    let reading = |score, label: &str| Reading {
        score,
        label: label.into(),
    };
    let mut table = NamedRecordTable::new(schema(
        ColumnSpec::new("score", DataType::I32).nullable(true),
    ))
    .unwrap();

    assert_eq!(table.push(reading(None, "ö")), Ok(0));
    assert_eq!(table.cell(0, 0), Ok(ValueRef::Null));
    assert_eq!(table.cell_named(0, "label"), Ok(ValueRef::String("ö")));

    let too_long = TableError::StringTooLong {
        column: 1,
        capacity: 2,
        actual: 3,
    };

    assert_eq!(table.push(reading(Some(1), "öl")), Err(too_long.clone()));
    assert_eq!(table.row_count(), 1);

    table.as_mut_slice()[0].label.push('l');

    assert_eq!(table.cell(0, 1), Err(too_long));

    let mut strict =
        NamedRecordTable::new(schema(ColumnSpec::new("score", DataType::U32))).unwrap();

    assert_eq!(
        strict.push(reading(None, "")),
        Err(TableError::NullNotAllowed { column: 0 })
    );
    assert_eq!(
        strict.push(reading(Some(2), "")),
        Err(TableError::TypeMismatch {
            column: 0,
            expected: DataType::U32,
            actual: DataType::I32
        })
    );
    assert_eq!(strict.row_count(), 0);
}

#[test]
fn extras_move_with_records_and_clone_independently() {
    let mut table =
        NamedRecordTable::new(schema().with_unknown_fields(UnknownFields::Store)).unwrap();
    table.push(OpenPoint::new(Point([0; 4]))).unwrap();
    table
        .push_with_extras(Point([1; 4]), [("a", 0), ("a", 1)])
        .unwrap();

    assert_eq!(table.as_slice()[0].extras().count(), 0);
    assert_eq!(
        table.cell_named(0, "a"),
        Err(TableError::ColumnNotFound("a".into()))
    );
    assert_eq!(table.cell_named(1, "a"), Ok(ValueRef::I32(1)));

    for name in ["b", "c", "d", "e"] {
        table.set_extra(1, name, 5).unwrap();
    }

    table.as_mut_slice().swap(0, 1);

    assert_eq!(table.as_slice()[0].extras().count(), 5);
    assert_eq!(table.cell_named(0, "first"), Ok(ValueRef::I32(1)));
    assert_eq!(table.cell_named(0, "e"), Ok(ValueRef::I32(5)));

    let copy = table.clone();
    table.set_extra(0, "a", "new").unwrap();

    assert_eq!(copy.cell_named(0, "a"), Ok(ValueRef::I32(1)));
    assert_eq!(table.cell_named(0, "a"), Ok(ValueRef::String("new")));

    table.set_extra(1, "b", 6).unwrap();

    assert_eq!(table.cell_named(1, "b"), Ok(ValueRef::I32(6)));
}

#[test]
fn rejects_shadowing_even_when_copying_between_schemas() {
    let mut table =
        NamedRecordTable::new(schema().with_unknown_fields(UnknownFields::Store)).unwrap();
    table.push(OpenPoint::new(Point([0; 4]))).unwrap();

    for name in ["x", "first"] {
        let conflict = TableError::ExtraFieldConflictsWithColumn(name.into());

        assert_eq!(table.set_extra(0, name, 1), Err(conflict.clone()));
        assert_eq!(
            table.push_with_extras(Point([2; 4]), [("ok", 1), (name, 2)]),
            Err(conflict)
        );
    }

    assert_eq!(
        table.set_extra(1, "ok", 2),
        Err(TableError::RowOutOfBounds {
            row: 1,
            row_count: 1
        })
    );
    assert_eq!(table.row_count(), 1);
    assert_eq!(table.as_slice()[0].extras().count(), 0);

    table.set_extra(0, "other", 1).unwrap();
    let other =
        Schema::new(["a", "b", "c", "other"].map(|name| ColumnSpec::new(name, DataType::I32)))
            .unwrap();
    let mut dest =
        NamedRecordTable::new(other.with_unknown_fields(UnknownFields::Store)).unwrap();

    assert_eq!(
        dest.push(table.as_slice()[0].clone()),
        Err(TableError::ExtraFieldConflictsWithColumn("other".into()))
    );
    assert_eq!(dest.row_count(), 0);
}
