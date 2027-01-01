//! Integration and property tests for schemas, typed columns, and column indexes.

use gd::{
    ColumnConversionError, ColumnConverter, ColumnSelectionError, ColumnSliceError, ColumnSpec,
    ConcurrentTableBuilder, DataType, IndexKeyRef, NullOrder, Schema, SortDirection, Table,
    TableError, UnknownFields, Value, ValueRef, table_debug,
};
use proptest::prelude::*;

fn people_schema() -> Schema {
    Schema::new([
        ColumnSpec::new("id", DataType::U64),
        ColumnSpec::new("name", DataType::String).with_alias("display_name"),
        ColumnSpec::new("score", DataType::I32).nullable(true),
    ])
    .unwrap()
}

#[test]
fn iterators_yield_the_same_cells_as_single_reads_for_every_column_type() {
    let samples = [
        (DataType::Bool, Value::Bool(true)),
        (DataType::I8, Value::I8(-8)),
        (DataType::I16, Value::I16(-16)),
        (DataType::I32, Value::I32(-32)),
        (DataType::I64, Value::I64(-64)),
        (DataType::U8, Value::U8(8)),
        (DataType::U16, Value::U16(16)),
        (DataType::U32, Value::U32(32)),
        (DataType::U64, Value::U64(64)),
        (DataType::F32, Value::F32(3.5)),
        (DataType::F64, Value::F64(6.5)),
        (DataType::String, Value::from("text")),
        (DataType::Bytes, Value::Bytes(Box::from([1_u8, 2, 3]))),
        (DataType::Uuid, Value::Uuid(uuid::Uuid::from_u128(7))),
    ];

    let mut specs = vec![
        ColumnSpec::new("null", DataType::Null).nullable(true),
        ColumnSpec::fixed_string("fixed", 8).nullable(true),
        ColumnSpec::interned_string("interned").nullable(true),
    ];
    let mut present = vec![Value::Null, Value::from("fixed"), Value::from("interned")];

    for (data_type, value) in samples {
        specs.push(ColumnSpec::new(
            format!("required_{data_type:?}"),
            data_type,
        ));
        specs
            .push(ColumnSpec::new(format!("nullable_{data_type:?}"), data_type).nullable(true));
        present.extend([value.clone(), value]);
    }

    let missing: Vec<Value> = specs
        .iter()
        .zip(&present)
        .map(|(spec, value)| {
            if spec.is_nullable() {
                Value::Null
            } else {
                value.clone()
            }
        })
        .collect();

    let rows = [present, missing];
    let mut table = Table::new(Schema::new(specs).unwrap());

    for row in &rows {
        table.push_row_vec(row.clone()).unwrap();
    }

    for (row, expected) in table.rows().zip(&rows) {
        let expected: Vec<_> = expected.iter().map(Value::as_ref).collect();

        assert_eq!(row.iter().collect::<Vec<_>>(), expected);

        let single: Vec<_> = (0..row.len())
            .filter_map(|column| row.get(column))
            .collect();

        assert_eq!(single, expected);
        assert_eq!(row.get(row.len()), None);
    }

    for position in 0..table.column_count() {
        let column = table.column(position).unwrap();
        let expected: Vec<_> = rows
            .iter()
            .map(|row| row[position].as_ref())
            .collect();
        assert_eq!(column.iter().collect::<Vec<_>>(), expected);
        assert_eq!(column.get(table.row_count()), None);
    }

    let reversed: Vec<usize> = (0..table.column_count()).rev().collect();
    let selection = table.select_view(&[1, 0], &reversed).unwrap();

    for (row, source) in selection.rows().zip([&rows[1], &rows[0]]) {
        let expected: Vec<_> = source.iter().rev().map(Value::as_ref).collect();
        assert_eq!(row.iter().collect::<Vec<_>>(), expected);
    }
}

fn parse_u32_converter() -> ColumnConverter {
    ColumnConverter::new("parse-u32", |value| match value {
        ValueRef::String(text) => text
            .parse::<u32>()
            .map(Value::U32)
            .map_err(|error| ColumnConversionError::new(error.to_string())),
        ValueRef::U64(value) => u32::try_from(value)
            .map(Value::U32)
            .map_err(|error| ColumnConversionError::new(error.to_string())),
        _ => Err(ColumnConversionError::new("expected text or u64")),
    })
}

#[test]
fn preserves_schema_rows_names_aliases_and_nulls() {
    let mut table = Table::new(people_schema());
    table
        .push_row([Value::from(7_u64), Value::from("Ada"), Value::from(42_i32)])
        .unwrap();
    table
        .push_row([Value::from(8_u64), Value::from("Grace"), Value::Null])
        .unwrap();

    assert_eq!(table.row_count(), 2);
    assert_eq!(table.column_count(), 3);
    assert_eq!(
        table.cell_named(0, "display_name"),
        Ok(ValueRef::String("Ada"))
    );
    assert_eq!(table.cell_named(1, "score"), Ok(ValueRef::Null));
    assert_eq!(
        table.row(0).unwrap().iter().collect::<Vec<_>>(),
        vec![ValueRef::U64(7), ValueRef::String("Ada"), ValueRef::I32(42)]
    );
}

#[test]
fn schema_converters_apply_atomically_to_all_cell_write_paths() {
    let schema = Schema::new([
        ColumnSpec::new("id", DataType::U32).with_converter(parse_u32_converter()),
        ColumnSpec::new("label", DataType::String),
    ])
    .unwrap();
    let mut table = Table::new(schema);

    table
        .push_row([Value::from("42"), Value::from("first")])
        .unwrap();
    table
        .push_row([Value::U32(7), Value::from("exact-type fast path")])
        .unwrap();

    assert_eq!(table.cell(0, 0), Ok(ValueRef::U32(42)));
    assert_eq!(table.cell(1, 0), Ok(ValueRef::U32(7)));

    table.set_cell(0, 0, Value::U64(99)).unwrap();
    table
        .row_mut(1)
        .unwrap()
        .set_named("id", Value::from("100"))
        .unwrap();

    assert_eq!(table.cell(0, 0), Ok(ValueRef::U32(99)));
    assert_eq!(table.cell(1, 0), Ok(ValueRef::U32(100)));

    assert!(matches!(
        table.push_row([Value::from("invalid"), Value::from("not inserted")]),
        Err(TableError::ConversionFailed {
            column: 0,
            ref converter,
            ..
        }) if converter == "parse-u32"
    ));
    assert_eq!(table.row_count(), 2);
}

#[test]
fn named_converters_work_with_structurally_equal_concurrent_schemas() {
    let table_schema = Schema::new([
        ColumnSpec::new("id", DataType::U32).with_converter(parse_u32_converter())
    ])
    .unwrap();
    let mut table = Table::new(table_schema);

    let builder_schema = Schema::new([
        ColumnSpec::new("id", DataType::U32).with_converter(parse_u32_converter())
    ])
    .unwrap();
    let builder = ConcurrentTableBuilder::new(builder_schema);
    builder.push_row([Value::from("17")]).unwrap();

    assert_eq!(builder.append_to(&mut table), Ok(0..1));
    assert_eq!(table.cell(0, 0), Ok(ValueRef::U32(17)));
}

#[test]
fn table_properties_replace_remove_and_follow_table_copies() {
    let mut table = Table::new(people_schema());
    table
        .push_row([Value::U64(1), Value::from("Ada"), Value::I32(10)])
        .unwrap();

    assert_eq!(table.set_property("source", "sqlite"), None);
    assert_eq!(table.set_property("version", 1_u32), None);
    assert_eq!(table.set_property("version", 2_u32), Some(Value::U32(1)));
    assert_eq!(table.property("source"), Some(ValueRef::String("sqlite")));
    assert_eq!(table.property("version"), Some(ValueRef::U32(2)));
    assert!(table.contains_property("source"));
    assert_eq!(table.properties().len(), 2);

    let mut copy = table.copy_range(0..1).unwrap();

    assert_eq!(copy.property("source"), Some(ValueRef::String("sqlite")));
    assert_eq!(copy.remove_property("version"), Some(Value::U32(2)));
    assert_eq!(copy.property("version"), None);
    assert_eq!(table.property("version"), Some(ValueRef::U32(2)));

    copy.clear_properties();

    assert!(copy.properties().is_empty());
}

#[test]
fn table_debug_helpers_match_gd_row_and_column_diagnostics() {
    let mut table = Table::new(people_schema().with_unknown_fields(UnknownFields::Store));
    table
        .push_row_with_extras(
            [Value::U64(7), Value::from("Ada"), Value::I32(42)],
            [("language", Value::from("COBOL"))],
        )
        .unwrap();
    table
        .push_row([Value::U64(8), Value::from("Grace"), Value::Null])
        .unwrap();

    assert_eq!(table_debug::print(&table), "7, Ada, 42\n8, Grace, null\n");
    assert_eq!(table_debug::print_rows(&table, 1), "7, Ada, 42\n");
    assert_eq!(
        table_debug::print_rows(&table, usize::MAX),
        table_debug::print(&table)
    );
    assert_eq!(table_debug::print_row(&table, 1), "8, Grace, null\n");
    assert_eq!(table_debug::print_row(&table, 2), "Max row is:2\n");
    assert_eq!(
        table_debug::print_column(&table),
        "[(0) id,u64,8] [(1) name (display_name),string,0] [(2) score,i32,4]"
    );
}

#[test]
fn table_debug_formats_dynamic_scalar_variants() {
    let schema = Schema::new([
        ColumnSpec::new("flag", DataType::Bool),
        ColumnSpec::new("ratio", DataType::F64),
        ColumnSpec::new("payload", DataType::Bytes),
    ])
    .unwrap();

    let mut table = Table::new(schema);
    table
        .push_row([
            Value::Bool(true),
            Value::F64(1.25),
            Value::from(&b"\x00\xff"[..]),
        ])
        .unwrap();

    assert_eq!(table_debug::print(&table), "1, 1.25, 00ff\n");
}

#[test]
fn concurrent_builder_publishes_complete_rows_and_freezes_to_typed_columns() {
    const THREADS: usize = 8;
    const ROWS_PER_THREAD: usize = 500;

    let schema = Schema::new([
        ColumnSpec::new("arg", DataType::U32),
        ColumnSpec::new("result", DataType::U64),
    ])
    .unwrap();
    let builder = ConcurrentTableBuilder::new(schema);

    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            let builder = &builder;
            scope.spawn(move || {
                for offset in 0..ROWS_PER_THREAD {
                    let arg = u32::try_from(thread * ROWS_PER_THREAD + offset).unwrap();
                    builder
                        .push_row([Value::U32(arg), Value::U64(u64::from(arg) * 3)])
                        .unwrap();
                }
            });
        }
    });

    assert_eq!(builder.row_count(), THREADS * ROWS_PER_THREAD);

    let table = builder.into_table();
    let args = table.column(0).unwrap().as_slice::<u32>().unwrap();
    let results = table.column(1).unwrap().as_slice::<u64>().unwrap();
    let mut seen = vec![false; THREADS * ROWS_PER_THREAD];

    for (&arg, &result) in args.iter().zip(results) {
        assert_eq!(result, u64::from(arg) * 3);
        seen[arg as usize] = true;
    }

    assert!(seen.into_iter().all(|value| value));
}

#[test]
fn concurrent_builder_validates_batches_atomically_and_preserves_extras() {
    let schema = people_schema().with_unknown_fields(UnknownFields::Store);
    let builder = ConcurrentTableBuilder::new(schema);

    let range = builder
        .extend_rows([
            [Value::U64(1), Value::from("Ada"), Value::I32(10)],
            [Value::U64(2), Value::from("Grace"), Value::Null],
        ])
        .unwrap();

    assert_eq!(range, 0..2);

    let error = builder
        .extend_rows([
            [Value::U64(3), Value::from("Linus"), Value::I32(30)],
            [Value::I64(4), Value::from("Edsger"), Value::I32(40)],
        ])
        .unwrap_err();

    assert_eq!(
        error,
        TableError::TypeMismatch {
            column: 0,
            expected: DataType::U64,
            actual: DataType::I64,
        }
    );
    assert_eq!(builder.row_count(), 2);

    let extra_row = builder
        .push_row_with_extras(
            [Value::U64(3), Value::from("Margaret"), Value::I32(30)],
            [("language", Value::from("COBOL"))],
        )
        .unwrap();

    assert_eq!(extra_row, 2);

    let table = builder.into_table();

    assert_eq!(table.row_count(), 3);
    assert_eq!(
        table.cell_named(extra_row, "language"),
        Ok(ValueRef::String("COBOL"))
    );
}

#[test]
fn concurrent_builder_appends_to_compatible_existing_table() {
    let schema = Schema::new([
        ColumnSpec::new("arg", DataType::U32),
        ColumnSpec::new("result", DataType::U64),
    ])
    .unwrap()
    .with_unknown_fields(UnknownFields::Store);

    let mut table = Table::new(schema);
    table
        .push_row([Value::U32(1), Value::U64(1)])
        .unwrap();

    // Use a separately constructed but structurally equal schema.
    let builder_schema = Schema::new([
        ColumnSpec::new("arg", DataType::U32),
        ColumnSpec::new("result", DataType::U64),
    ])
    .unwrap()
    .with_unknown_fields(UnknownFields::Store);

    let builder = ConcurrentTableBuilder::new(builder_schema);
    builder
        .push_row([Value::U32(2), Value::U64(4)])
        .unwrap();
    builder
        .push_row_with_extras(
            [Value::U32(3), Value::U64(9)],
            [("label", Value::from("nine"))],
        )
        .unwrap();

    assert_eq!(builder.append_to(&mut table), Ok(1..3));
    assert_eq!(
        table.column(0).unwrap().as_slice::<u32>().unwrap(),
        &[1, 2, 3]
    );
    assert_eq!(
        table.column(1).unwrap().as_slice::<u64>().unwrap(),
        &[1, 4, 9]
    );
    assert_eq!(table.cell_named(2, "label"), Ok(ValueRef::String("nine")));
}

#[test]
fn concurrent_builder_rejects_incompatible_destination_atomically() {
    let builder_schema = Schema::new([ColumnSpec::new("value", DataType::U32)])
        .unwrap()
        .with_unknown_fields(UnknownFields::Store);
    let builder = ConcurrentTableBuilder::new(builder_schema);
    builder.push_row([Value::U32(7)]).unwrap();

    let table_schema = Schema::new([ColumnSpec::new("value", DataType::U32)]).unwrap();
    let mut table = Table::new(table_schema);
    table.push_row([Value::U32(3)]).unwrap();

    assert_eq!(
        builder.append_to(&mut table),
        Err(TableError::SchemaMismatch)
    );
    assert_eq!(table.row_count(), 1);
    assert_eq!(table.cell(0, 0), Ok(ValueRef::U32(3)));
}

#[test]
fn rejects_invalid_rows_atomically() {
    let mut table = Table::new(people_schema());

    assert_eq!(
        table.push_row([Value::from(7_u64)]),
        Err(TableError::RowWidth {
            expected: 3,
            actual: 1,
        })
    );

    assert_eq!(
        table.push_row([Value::from(7_i64), Value::from("Ada"), Value::from(1_i32)]),
        Err(TableError::TypeMismatch {
            column: 0,
            expected: DataType::U64,
            actual: DataType::I64,
        })
    );
    assert_eq!(
        table.push_row([Value::Null, Value::from("Ada"), Value::from(1_i32)]),
        Err(TableError::NullNotAllowed { column: 0 })
    );
    assert_eq!(table.row_count(), 0);
    assert!(table.column(0).unwrap().is_empty());
}

#[test]
fn rejects_duplicate_names_and_aliases() {
    let error = Schema::new([
        ColumnSpec::new("id", DataType::U64).with_alias("key"),
        ColumnSpec::new("key", DataType::String),
    ])
    .unwrap_err();
    assert_eq!(error, TableError::DuplicateColumnName("key".into()));
}

#[test]
fn unknown_row_fields_are_an_explicit_schema_policy() {
    let strict_schema = Schema::new([
        ColumnSpec::new("path", DataType::String),
        ColumnSpec::new("name", DataType::String),
        ColumnSpec::new("size", DataType::U64),
    ])
    .unwrap();

    let mut strict = Table::new(strict_schema.clone());
    let strict_row = strict
        .push_row([
            Value::from("C:\\test\\file.txt"),
            Value::from("file.txt"),
            Value::U64(12_345),
        ])
        .unwrap();

    assert_eq!(
        strict.set_named(strict_row, "path2", "C:\\test\\file2.txt"),
        Err(TableError::ColumnNotFound("path2".into()))
    );

    let open_schema = strict_schema.with_unknown_fields(UnknownFields::Store);

    assert_eq!(open_schema.unknown_fields(), UnknownFields::Store);

    let mut table = Table::new(open_schema);
    let row = table
        .push_row([
            Value::from("C:\\test\\file.txt"),
            Value::from("file.txt"),
            Value::U64(12_345),
        ])
        .unwrap();

    table
        .set_named(row, "path2", "C:\\test\\file2.txt")
        .unwrap();

    assert_eq!(
        table.cell_named(row, "path"),
        Ok(ValueRef::String("C:\\test\\file.txt"))
    );
    assert_eq!(
        table.cell_named(row, "path2"),
        Ok(ValueRef::String("C:\\test\\file2.txt"))
    );

    table
        .set_named(row, "path2", "C:\\test\\updated.txt")
        .unwrap();

    assert_eq!(
        table.row(row).unwrap().get_named("path2"),
        Some(ValueRef::String("C:\\test\\updated.txt"))
    );

    table.set_named(row, "size", 54_u64).unwrap();

    assert_eq!(table.cell_named(row, "size"), Ok(ValueRef::U64(54)));
    assert_eq!(
        table.set_named(row, "size", 54_i64),
        Err(TableError::TypeMismatch {
            column: 2,
            expected: DataType::U64,
            actual: DataType::I64,
        })
    );

    assert_eq!(
        table.push_row_with_extras(
            [
                Value::from("C:\\test\\other.txt"),
                Value::from("other.txt"),
                Value::U64(10),
            ],
            [("path", "not-an-extra")],
        ),
        Err(TableError::ExtraFieldConflictsWithColumn("path".into()))
    );
    assert_eq!(table.row_count(), 1);
    assert!(table.pop_row());
    assert!(table.is_empty());
}

fn custom_file_field_workload_uses_open_schema() {
    let schema = Schema::new([
        ColumnSpec::new("path", DataType::String),
        ColumnSpec::new("name", DataType::String),
        ColumnSpec::new("size", DataType::U64),
    ])
    .unwrap()
    .with_unknown_fields(UnknownFields::Store);

    let mut files = Table::new(schema);

    for row_index in 0..100_usize {
        files
            .push_row_with_extras(
                [
                    Value::from("C:\\data\\files\\entry.bin"),
                    Value::from("entry.bin"),
                    Value::U64(1_000 + row_index as u64),
                ],
                [
                    (
                        "custom_file_category",
                        Value::from(if row_index % 2 == 0 {
                            "binary"
                        } else {
                            "text"
                        }),
                    ),
                    (
                        "custom_file_region",
                        Value::from(if row_index % 3 == 0 {
                            "north"
                        } else {
                            "south"
                        }),
                    ),
                ],
            )
            .unwrap();
    }

    for row_index in 0..100_usize {
        assert_eq!(
            files.cell_named(row_index, "custom_file_category"),
            Ok(ValueRef::String(if row_index % 2 == 0 {
                "binary"
            } else {
                "text"
            }))
        );

        assert_eq!(
            files.cell_named(row_index, "custom_file_region"),
            Ok(ValueRef::String(if row_index % 3 == 0 {
                "north"
            } else {
                "south"
            }))
        );
    }
}

fn custom_user_field_workload_uses_open_schema() {
    let schema = Schema::new([
        ColumnSpec::new("user_id", DataType::U64),
        ColumnSpec::new("username", DataType::String),
        ColumnSpec::new("email", DataType::String),
    ])
    .unwrap()
    .with_unknown_fields(UnknownFields::Store);

    let mut users = Table::new(schema);

    for row_index in 0..100_usize {
        users
            .push_row_with_extras(
                [
                    Value::U64(10_000 + row_index as u64),
                    Value::from("demo-user"),
                    Value::from("demo@example.com"),
                ],
                [
                    (
                        "custom_user_tier",
                        Value::from(if row_index % 4 == 0 {
                            "gold"
                        } else {
                            "standard"
                        }),
                    ),
                    (
                        "custom_user_channel",
                        Value::from(if row_index % 5 == 0 {
                            "partner"
                        } else {
                            "direct"
                        }),
                    ),
                ],
            )
            .unwrap();
    }

    for row_index in 0..100_usize {
        assert_eq!(
            users.cell_named(row_index, "custom_user_tier"),
            Ok(ValueRef::String(if row_index % 4 == 0 {
                "gold"
            } else {
                "standard"
            }))
        );

        assert_eq!(
            users.cell_named(row_index, "custom_user_channel"),
            Ok(ValueRef::String(if row_index % 5 == 0 {
                "partner"
            } else {
                "direct"
            }))
        );
    }
}

fn custom_metric_field_workload_uses_open_schema() {
    let schema = Schema::new([
        ColumnSpec::new("service", DataType::String),
        ColumnSpec::new("epoch", DataType::U64),
        ColumnSpec::new("requests", DataType::U64),
    ])
    .unwrap()
    .with_unknown_fields(UnknownFields::Store);

    let mut metrics = Table::new(schema);

    for row_index in 0..100_usize {
        metrics
            .push_row_with_extras(
                [
                    Value::from("api-service"),
                    Value::U64(1_700_000_000 + row_index as u64),
                    Value::U64(500 + row_index as u64),
                ],
                [
                    (
                        "custom_metric_bucket",
                        Value::from(if row_index % 10 < 5 {
                            "low"
                        } else {
                            "high"
                        }),
                    ),
                    (
                        "custom_metric_window",
                        Value::from(if row_index % 2 == 0 {
                            "day"
                        } else {
                            "night"
                        }),
                    ),
                ],
            )
            .unwrap();
    }

    for row_index in 0..100_usize {
        assert_eq!(
            metrics.cell_named(row_index, "custom_metric_bucket"),
            Ok(ValueRef::String(if row_index % 10 < 5 {
                "low"
            } else {
                "high"
            }))
        );

        assert_eq!(
            metrics.cell_named(row_index, "custom_metric_window"),
            Ok(ValueRef::String(if row_index % 2 == 0 {
                "day"
            } else {
                "night"
            }))
        );
    }
}

#[test]
fn custom_row_field_workloads_use_open_schemas() {
    custom_file_field_workload_uses_open_schema();
    custom_user_field_workload_uses_open_schema();
    custom_metric_field_workload_uses_open_schema();
}

#[test]
fn open_schema_promotes_many_fields_without_changing_lookup_or_update() {
    let schema = Schema::new([ColumnSpec::new("id", DataType::U64)])
        .unwrap()
        .with_unknown_fields(UnknownFields::Store);
    let mut table = Table::new(schema);
    let row = table.push_row([Value::U64(1)]).unwrap();

    for field in 0..100_u64 {
        table
            .set_named(row, &format!("field_{field:03}"), field)
            .unwrap();
    }

    for field in 0..100_u64 {
        assert_eq!(
            table.cell_named(row, &format!("field_{field:03}")),
            Ok(ValueRef::U64(field))
        );
    }

    table.set_named(row, "field_050", 500_u64).unwrap();

    assert_eq!(table.cell_named(row, "field_050"), Ok(ValueRef::U64(500)));
    assert_eq!(table.cell_named(row, "id"), Ok(ValueRef::U64(1)));
}

#[test]
fn column_index_preserves_duplicate_and_null_rows() {
    let mut table = Table::new(people_schema());

    for (id, name, score) in [
        (1, "Ada", Value::I32(10)),
        (2, "Grace", Value::Null),
        (3, "Ada", Value::I32(20)),
    ] {
        table
            .push_row([Value::U64(id), Value::from(name), score])
            .unwrap();
    }

    let names = table.index(1).unwrap();

    assert_eq!(names.rows(IndexKeyRef::from("Ada")), &[0, 2]);
    assert_eq!(names.rows(IndexKeyRef::from("missing")), &[] as &[usize]);

    let scores = table.index(2).unwrap();

    assert_eq!(scores.rows(IndexKeyRef::from(20_i32)), &[2]);
    assert_eq!(scores.null_rows(), &[1]);
}

#[test]
fn sampled_large_low_cardinality_indexes_keep_exact_matches() {
    const ROWS: usize = 24_000;

    let schema = Schema::new([
        ColumnSpec::new("group", DataType::String),
        ColumnSpec::new("bucket", DataType::U64),
    ])
    .unwrap();
    let mut table = Table::with_capacity(schema, ROWS);

    for row in 0..ROWS {
        table
            .push_row([
                Value::from(format!("group-{}", row % 4)),
                Value::U64(u64::try_from(row % 3).unwrap()),
            ])
            .unwrap();
    }

    let groups = table.index(0).unwrap();

    assert_eq!(groups.rows(IndexKeyRef::from("group-1")).len(), ROWS / 4);

    let composite = table.composite_index([0, 1]).unwrap();

    assert_eq!(composite.distinct_key_count(), 12);
    assert_eq!(
        composite
            .rows([IndexKeyRef::from("group-1"), IndexKeyRef::from(1_u64)])
            .len(),
        ROWS / 12
    );
}

#[test]
fn row_order_is_stable_and_places_nulls_explicitly() {
    let mut table = Table::new(people_schema());

    for (id, name, score) in [
        (1, "first ten", Value::I32(10)),
        (2, "null", Value::Null),
        (3, "twenty", Value::I32(20)),
        (4, "second ten", Value::I32(10)),
    ] {
        table
            .push_row([Value::U64(id), Value::from(name), score])
            .unwrap();
    }

    let ascending = table
        .row_order_named("score", SortDirection::Ascending, NullOrder::Last)
        .unwrap();

    assert_eq!(ascending.positions(), &[0, 3, 2, 1]);
    assert_eq!(
        ascending
            .rows()
            .map(|row| row.get_named("name").unwrap())
            .collect::<Vec<_>>(),
        [
            ValueRef::String("first ten"),
            ValueRef::String("second ten"),
            ValueRef::String("twenty"),
            ValueRef::String("null")
        ]
    );

    let descending = table
        .row_order(2, SortDirection::Descending, NullOrder::First)
        .unwrap();

    assert_eq!(descending.positions(), &[1, 2, 0, 3]);
}

#[test]
fn floating_order_uses_total_cmp() {
    let schema = Schema::new([ColumnSpec::new("value", DataType::F64).nullable(true)]).unwrap();
    let mut table = Table::new(schema);

    for value in [
        Value::F64(f64::NAN),
        Value::F64(-0.0),
        Value::F64(0.0),
        Value::Null,
    ] {
        table.push_row([value]).unwrap();
    }

    let order = table
        .row_order(0, SortDirection::Ascending, NullOrder::Last)
        .unwrap();

    assert_eq!(order.positions(), &[1, 2, 0, 3]);
}

#[test]
fn required_fixed_width_columns_expose_typed_slices() {
    let mut table = Table::new(people_schema());
    table
        .push_row([Value::U64(7), Value::from("Ada"), Value::I32(42)])
        .unwrap();
    table
        .push_row([Value::U64(8), Value::from("Grace"), Value::Null])
        .unwrap();

    assert_eq!(
        table.column_named("id").unwrap().as_slice::<u64>(),
        Ok(&[7, 8][..])
    );
    assert_eq!(
        table.column_named("id").unwrap().as_slice::<i64>(),
        Err(ColumnSliceError::TypeMismatch {
            expected: DataType::I64,
            actual: DataType::U64,
        })
    );
    assert_eq!(
        table.column_named("score").unwrap().as_slice::<i32>(),
        Err(ColumnSliceError::Nullable {
            data_type: DataType::I32,
        })
    );
}

#[test]
fn nullable_fixed_width_columns_expose_typed_slices() {
    // Option-backed types borrow `&mut [Option<T>]`; numeric types borrow `NullableValuesMut`.
    macro_rules! write_rows {
        (option, $values:ident, $value:ident) => {
            $values[0] = None;
            $values[1] = Some($value);
        };
        (numeric, $values:ident, $value:ident) => {
            assert!($values.set(0, None));
            assert!($values.set(1, Some($value)));
            assert!(!$values.set(2, None));
        };
    }

    macro_rules! check {
        ($kind:ident, $type:ty, $variant:ident, $value:expr) => {{
            let value: $type = $value;
            let schema =
                Schema::new([ColumnSpec::new("value", DataType::$variant).nullable(true)])
                    .unwrap();
            let mut table = Table::new(schema);
            assert!(
                table
                    .column(0)
                    .unwrap()
                    .as_nullable_slice::<$type>()
                    .unwrap()
                    .is_empty()
            );
            let (_, [column]) = table.columns_io([], [0]).unwrap();
            assert!(
                column
                    .as_nullable_mut_slice::<$type>()
                    .unwrap()
                    .is_empty()
            );
            table.push_row([Value::$variant(value)]).unwrap();
            table.push_row([Value::Null]).unwrap();
            assert_eq!(
                table
                    .column(0)
                    .unwrap()
                    .as_nullable_slice::<$type>()
                    .unwrap()
                    .to_vec(),
                vec![Some(value), None],
            );
            let (_, [column]) = table.columns_io([], [0]).unwrap();
            #[allow(unused_mut)]
            let mut values = column.as_nullable_mut_slice::<$type>().unwrap();
            write_rows!($kind, values, value);
            assert_eq!(table.cell(0, 0), Ok(ValueRef::Null));
            assert_eq!(table.cell(1, 0), Ok(ValueRef::$variant(value)));
        }};
    }

    check!(option, bool, Bool, true);
    check!(numeric, i8, I8, -8);
    check!(numeric, i16, I16, -16);
    check!(numeric, i32, I32, -32);
    check!(numeric, i64, I64, -64);
    check!(numeric, u8, U8, 8);
    check!(numeric, u16, U16, 16);
    check!(numeric, u32, U32, 32);
    check!(numeric, u64, U64, 64);
    check!(numeric, f32, F32, 1.25);
    check!(numeric, f64, F64, 2.5);
    check!(option, uuid::Uuid, Uuid, uuid::Uuid::from_u128(42));
}

#[test]
fn nullable_slices_check_type_and_schema_nullability() {
    let schema = Schema::new([
        ColumnSpec::new("required", DataType::I64),
        ColumnSpec::new("nullable", DataType::I64).nullable(true),
        ColumnSpec::new("null", DataType::Null),
    ])
    .unwrap();

    let mut table = Table::new(schema);
    table
        .push_row([Value::I64(1), Value::I64(2), Value::Null])
        .unwrap();

    assert_eq!(
        table.column(0).unwrap().as_nullable_slice::<i64>(),
        Err(ColumnSliceError::Required {
            data_type: DataType::I64
        }),
    );

    // Nullable storage stays nullable even when every value is populated.
    assert_eq!(
        table.column(1).unwrap().as_slice::<i64>(),
        Err(ColumnSliceError::Nullable {
            data_type: DataType::I64
        }),
    );

    for column in [0, 1] {
        let expected = ColumnSliceError::TypeMismatch {
            expected: DataType::U64,
            actual: DataType::I64,
        };

        assert_eq!(
            table
                .column(column)
                .unwrap()
                .as_nullable_slice::<u64>(),
            Err(expected)
        );

        let (_, [view]) = table.columns_io([], [column]).unwrap();

        assert_eq!(view.as_nullable_mut_slice::<u64>(), Err(expected));
    }

    let (_, [required]) = table.columns_io([], [0]).unwrap();

    assert_eq!(
        required.as_nullable_mut_slice::<i64>(),
        Err(ColumnSliceError::Required {
            data_type: DataType::I64
        }),
    );
    assert_eq!(
        table.column(2).unwrap().as_nullable_slice::<i64>(),
        Err(ColumnSliceError::TypeMismatch {
            expected: DataType::I64,
            actual: DataType::Null
        }),
    );
}

#[test]
fn nullable_bulk_transform_preserves_nulls_and_tombstones() {
    let schema = Schema::new([
        ColumnSpec::new("amount", DataType::I64).nullable(true),
        ColumnSpec::new("result", DataType::I64).nullable(true),
    ])
    .unwrap();
    let mut table = Table::new(schema);

    for amount in [Value::I64(3), Value::Null, Value::I64(9)] {
        table.push_row([amount, Value::Null]).unwrap();
    }

    table.tombstone_row(2).unwrap();
    let ([amounts], [results]) = table.columns_io([0], [1]).unwrap();
    let amounts = amounts.as_nullable_slice::<i64>().unwrap();
    let mut results = results.as_nullable_mut_slice::<i64>().unwrap();

    for (row, amount) in amounts.iter().enumerate() {
        assert!(results.set(row, amount.map(|value| value * 2)));
    }

    assert_eq!(
        table
            .column(1)
            .unwrap()
            .as_nullable_slice::<i64>()
            .unwrap(),
        &[Some(6), None, Some(18)]
    );
    assert_eq!(table.row_count(), 3);
    assert_eq!(table.live_row_count(), 2);
    assert!(table.is_tombstoned(2).unwrap());
}

#[test]
fn distinct_required_columns_support_typed_bulk_transforms() {
    let schema = Schema::new([
        ColumnSpec::new("arg", DataType::U32),
        ColumnSpec::new("result", DataType::U32),
    ])
    .unwrap();
    let mut table = Table::new(schema);
    table
        .push_row([Value::U32(7), Value::U32(0)])
        .unwrap();
    table
        .push_row([Value::U32(11), Value::U32(0)])
        .unwrap();

    let (source, target) = table.column_pair_mut(0, 1).unwrap();
    let source = source.as_slice::<u32>().unwrap();
    let target = target.as_mut_slice::<u32>().unwrap();

    for (source, target) in source.iter().zip(target) {
        *target = source * 2;
    }

    assert_eq!(
        table
            .column_named("result")
            .unwrap()
            .as_slice::<u32>(),
        Ok(&[14, 22][..])
    );

    let (source, target) = table.column_pair_mut(1, 0).unwrap();
    let source = source.as_slice::<u32>().unwrap();
    let target = target.as_mut_slice::<u32>().unwrap();

    for (source, target) in source.iter().zip(target) {
        *target = source + 1;
    }

    assert_eq!(
        table.column_named("arg").unwrap().as_slice::<u32>(),
        Ok(&[15, 23][..])
    );

    let (_, target) = table.column_pair_mut(0, 1).unwrap();

    assert_eq!(
        target.as_mut_slice::<i32>(),
        Err(ColumnSliceError::TypeMismatch {
            expected: DataType::I32,
            actual: DataType::U32,
        })
    );
    assert!(table.column_pair_mut(0, 0).is_none());
    assert!(table.column_pair_mut(0, 2).is_none());
}

#[test]
fn column_io_selection_validates_aliasing_and_preserves_order() {
    let schema = Schema::new([
        ColumnSpec::new("left", DataType::U32),
        ColumnSpec::new("right", DataType::U32),
        ColumnSpec::new("sum", DataType::U32),
        ColumnSpec::new("product", DataType::U32),
    ])
    .unwrap();

    let mut table = Table::new(schema);
    table
        .push_row([Value::U32(2), Value::U32(3), Value::U32(0), Value::U32(0)])
        .unwrap();
    table
        .push_row([Value::U32(5), Value::U32(7), Value::U32(0), Value::U32(0)])
        .unwrap();

    let ([left, right], [sum, product]) = table.columns_io([0, 1], [2, 3]).unwrap();
    let left = left.as_slice::<u32>().unwrap();
    let right = right.as_slice::<u32>().unwrap();
    let sum = sum.as_mut_slice::<u32>().unwrap();
    let product = product.as_mut_slice::<u32>().unwrap();

    for (((left, right), sum), product) in left
        .iter()
        .zip(right)
        .zip(&mut *sum)
        .zip(&mut *product)
    {
        *sum = left + right;
        *product = left * right;
    }

    assert_eq!(sum, &[5, 12]);
    assert_eq!(product, &[6, 35]);

    let ([first, repeated], []) = table.columns_io([1, 1], []).unwrap();

    assert!(std::ptr::eq(
        first.as_slice::<u32>().unwrap(),
        repeated.as_slice::<u32>().unwrap()
    ));

    assert_eq!(
        table.columns_io([0], [0]).unwrap_err(),
        ColumnSelectionError::InputOutputOverlap { column: 0 }
    );
    assert_eq!(
        table.columns_io([], [2, 2]).unwrap_err(),
        ColumnSelectionError::DuplicateOutput { column: 2 }
    );
    assert_eq!(
        table.columns_io([4], []).unwrap_err(),
        ColumnSelectionError::ColumnOutOfBounds {
            column: 4,
            column_count: 4,
        }
    );
}

#[test]
fn column_io_follows_the_requested_order_across_gaps_and_repeats() {
    let schema =
        Schema::new((0..8).map(|column| ColumnSpec::new(format!("c{column}"), DataType::I64)))
            .unwrap();
    let mut table = Table::new(schema);
    table
        .push_row([0, 1, 2, 3, 4, 5, 6, 7].map(Value::I64))
        .unwrap();

    let (inputs, outputs) = table.columns_io([6, 1, 6, 3], [7, 0, 4]).unwrap();

    assert_eq!(
        inputs.map(|column| column.as_slice::<i64>().unwrap()[0]),
        [6, 1, 6, 3]
    );

    for output in outputs {
        output.as_mut_slice::<i64>().unwrap()[0] *= 10;
    }

    let row: Vec<_> = table.row(0).unwrap().iter().collect();

    assert_eq!(row, [0, 1, 2, 3, 40, 5, 6, 70].map(ValueRef::I64));

    // The bounds of every input are checked before any output.
    assert_eq!(
        table.columns_io([9], [0, 0]).unwrap_err(),
        ColumnSelectionError::ColumnOutOfBounds {
            column: 9,
            column_count: 8
        }
    );
}

#[test]
fn for_each_value_matches_column_iteration() {
    let mut table = Table::new(people_schema());
    table
        .push_row([Value::U64(7), Value::from("Ada"), Value::I32(42)])
        .unwrap();
    table
        .push_row([Value::U64(8), Value::from("Grace"), Value::Null])
        .unwrap();

    for column in 0..table.column_count() {
        let column = table.column(column).unwrap();
        let expected = column.iter().collect::<Vec<_>>();
        let mut visited = Vec::new();
        column.for_each_value(|value| visited.push(value));

        assert_eq!(visited, expected);
    }
}

#[test]
fn typed_slices_use_standard_map_filter_and_fold_operations() {
    let schema = Schema::new([ColumnSpec::new("count", DataType::I64)]).unwrap();
    let mut table = Table::new(schema);

    for value in [1_i64, 10, 20, 5] {
        table.push_row([Value::I64(value)]).unwrap();
    }

    let values = table
        .column_named("count")
        .unwrap()
        .as_slice::<i64>()
        .unwrap();

    assert_eq!(
        values
            .iter()
            .map(|value| value * 2)
            .collect::<Vec<_>>(),
        [2, 20, 40, 10]
    );
    assert_eq!(
        values
            .iter()
            .copied()
            .filter(|value| *value >= 10)
            .collect::<Vec<_>>(),
        [10, 20]
    );

    assert_eq!(
        values
            .iter()
            .enumerate()
            .filter_map(|(row, value)| (*value >= 10).then_some(row))
            .collect::<Vec<_>>(),
        [1, 2]
    );
    assert_eq!(
        values
            .iter()
            .copied()
            .fold(0_i64, i64::saturating_add),
        36
    );
}

#[test]
fn mutable_row_reads_and_replaces_fixed_and_extra_values() {
    let schema = people_schema().with_unknown_fields(UnknownFields::Store);
    let mut table = Table::new(schema);
    table
        .push_row([Value::U64(7), Value::from("Ada"), Value::I32(42)])
        .unwrap();

    let mut row = table.row_mut(0).unwrap();

    assert_eq!(row.position(), 0);
    assert_eq!(row.len(), 3);
    assert!(!row.is_empty());
    assert_eq!(row.get(0), Some(ValueRef::U64(7)));
    assert_eq!(row.get_named("display_name"), Some(ValueRef::String("Ada")));

    row.set(0, Value::U64(8)).unwrap();
    row.set_named("name", "Grace").unwrap();
    row.set_named("language", "COBOL").unwrap();

    assert_eq!(row.get_named("language"), Some(ValueRef::String("COBOL")));
    assert_eq!(
        row.set(0, Value::I64(8)),
        Err(TableError::TypeMismatch {
            column: 0,
            expected: DataType::U64,
            actual: DataType::I64,
        })
    );

    assert_eq!(table.cell_named(0, "id"), Ok(ValueRef::U64(8)));
    assert_eq!(table.cell_named(0, "name"), Ok(ValueRef::String("Grace")));
    assert_eq!(
        table.cell_named(0, "language"),
        Ok(ValueRef::String("COBOL"))
    );
    assert!(table.row_mut(1).is_none());
}

#[test]
fn mutable_row_views_can_cross_scoped_threads() {
    fn assert_send_sync<T: Send + Sync>(_: &T) {}

    let schema = Schema::new([
        ColumnSpec::new("amount", DataType::I64).nullable(true),
        ColumnSpec::fixed_string("name", 16),
        ColumnSpec::interned_string("kind"),
    ])
    .unwrap()
    .with_unknown_fields(UnknownFields::Store);

    let mut table = Table::new(schema);
    table
        .push_row([Value::Null, "Ada".into(), "shared".into()])
        .unwrap();

    let mut row = table.row_mut(0).unwrap();
    assert_send_sync(&row);
    std::thread::scope(|scope| {
        scope.spawn(move || {
            row.set(0, Value::I64(7)).unwrap();
            row.set_named("name", "Grace").unwrap();
            row.set_named("worker", "table").unwrap();
        });
    });

    assert_eq!(table.cell(0, 0), Ok(ValueRef::I64(7)));
    assert_eq!(table.cell(0, 1), Ok(ValueRef::String("Grace")));
    assert_eq!(table.cell_named(0, "worker"), Ok(ValueRef::String("table")));

    let mut rows = table.rows_mut();
    let mut row = rows.row_mut(0).unwrap();
    std::thread::scope(|scope| {
        scope.spawn(move || {
            row.set(0, Value::Null).unwrap();
            row.set_named("kind", "changed").unwrap();
            row.set_named("worker", "range").unwrap();
        });
    });

    assert_eq!(table.cell(0, 0), Ok(ValueRef::Null));
    assert_eq!(table.cell(0, 2), Ok(ValueRef::String("changed")));
    assert_eq!(table.cell_named(0, "worker"), Ok(ValueRef::String("range")));
}

#[test]
fn split_mutable_rows_can_run_on_scoped_threads() {
    let schema = Schema::new([
        ColumnSpec::new("arg", DataType::U32),
        ColumnSpec::new("result", DataType::U32),
    ])
    .unwrap()
    .with_unknown_fields(UnknownFields::Store);

    let mut table = Table::with_capacity(schema, 100);

    for arg in 0_u32..100 {
        table
            .push_row([Value::U32(arg), Value::U32(0)])
            .unwrap();
    }

    let (left, right) = table.rows_mut().split_at(40);

    assert_eq!((left.start(), left.len()), (0, 40));
    assert_eq!((right.start(), right.len()), (40, 60));

    std::thread::scope(|scope| {
        scope.spawn(move || {
            left.for_each(|mut row| {
                let ValueRef::U32(arg) = row.get(0).unwrap() else {
                    unreachable!()
                };

                row.set(1, Value::U32(arg * 2)).unwrap();
                row.set_named("partition", "left").unwrap();
            });
        });
        scope.spawn(move || {
            right.for_each(|mut row| {
                let ValueRef::U32(arg) = row.get_named("arg").unwrap() else {
                    unreachable!()
                };

                row.set_named("result", arg * 3).unwrap();
                row.set_named("partition", "right").unwrap();
            });
        });
    });

    for row in 0..100 {
        let multiplier = if row < 40 {
            2
        } else {
            3
        };

        assert_eq!(
            table.cell_named(row, "result"),
            Ok(ValueRef::U32(u32::try_from(row).unwrap() * multiplier))
        );
        assert_eq!(
            table.cell_named(row, "partition"),
            Ok(ValueRef::String(if row < 40 {
                "left"
            } else {
                "right"
            }))
        );
    }
}

#[cfg(feature = "rayon")]
#[test]
fn parallel_column_projection_supports_multiple_inputs_and_outputs() {
    use rayon::prelude::*;

    let schema = Schema::new([
        ColumnSpec::new("arg", DataType::U32),
        ColumnSpec::new("scale", DataType::U32),
        ColumnSpec::new("bias", DataType::U32),
        ColumnSpec::new("result", DataType::U32),
        ColumnSpec::new("even", DataType::Bool),
    ])
    .unwrap();

    let mut table = Table::with_capacity(schema, 10_000);

    for arg in 0_u32..10_000 {
        table
            .push_row([
                Value::U32(arg),
                Value::U32(3),
                Value::U32(1),
                Value::U32(0),
                Value::Bool(false),
            ])
            .unwrap();
    }

    let ([args, scales, biases], [results, even]) =
        table.columns_io([0, 1, 2], [3, 4]).unwrap();
    let args = args.as_slice::<u32>().unwrap();
    let scales = scales.as_slice::<u32>().unwrap();
    let biases = biases.as_slice::<u32>().unwrap();
    let results = results.as_mut_slice::<u32>().unwrap();
    let even = even.as_mut_slice::<bool>().unwrap();

    (args, scales, biases, results, even)
        .into_par_iter()
        .for_each(|(&arg, &scale, &bias, result, even)| {
            *result = arg.saturating_mul(scale).saturating_add(bias);
            *even = *result % 2 == 0;
        });

    for arg in [0_u32, 1, 12, 9_999] {
        let expected = arg * 3 + 1;

        assert_eq!(table.cell(arg as usize, 3), Ok(ValueRef::U32(expected)));
        assert_eq!(
            table.cell(arg as usize, 4),
            Ok(ValueRef::Bool(expected % 2 == 0))
        );
    }
}

#[cfg(feature = "rayon")]
#[test]
fn parallel_mutable_rows_transform_fixed_columns() {
    let schema = Schema::new([
        ColumnSpec::new("arg", DataType::U32),
        ColumnSpec::new("result", DataType::U32),
    ])
    .unwrap();
    let mut table = Table::with_capacity(schema, 10_000);

    for arg in 0_u32..10_000 {
        table
            .push_row([Value::U32(arg), Value::U32(0)])
            .unwrap();
    }

    table.par_for_each_row_mut(256, |mut row| {
        let ValueRef::U32(arg) = row.get(0).unwrap() else {
            unreachable!()
        };

        row.set(1, Value::U32(arg.saturating_mul(arg)))
            .unwrap();
    });

    for arg in [0_u32, 1, 12, 9_999] {
        assert_eq!(
            table.cell(arg as usize, 1),
            Ok(ValueRef::U32(arg.saturating_mul(arg)))
        );
    }
}

#[test]
fn tombstoned_rows_retain_payload_and_physical_positions() {
    let mut table = Table::new(people_schema());

    for (id, name, score) in [
        (1, "Ada", Value::I32(10)),
        (2, "Grace", Value::I32(20)),
        (3, "Linus", Value::I32(30)),
    ] {
        table
            .push_row([Value::U64(id), Value::from(name), score])
            .unwrap();
    }

    assert!(table.tombstone_row(1).unwrap());
    assert!(!table.tombstone_row(1).unwrap());
    assert_eq!(table.row_count(), 3);
    assert_eq!(table.live_row_count(), 2);
    assert_eq!(table.tombstone_count(), 1);
    assert_eq!(table.is_tombstoned(1), Ok(true));
    assert_eq!(table.tombstoned_rows().collect::<Vec<_>>(), [1]);

    // Tombstoning is metadata only: the retained payload stays readable and
    // writable at the same physical position.
    assert_eq!(table.cell_named(1, "name"), Ok(ValueRef::String("Grace")));

    table.set_cell(1, 2, Value::I32(21)).unwrap();

    assert_eq!(table.cell(1, 2), Ok(ValueRef::I32(21)));

    // Physical iteration includes the tombstone; live iteration skips it.
    assert_eq!(table.rows().len(), 3);
    assert_eq!(
        table
            .rows()
            .map(|row| (row.position(), row.is_tombstoned()))
            .collect::<Vec<_>>(),
        [(0, false), (1, true), (2, false)]
    );
    assert_eq!(
        table
            .live_rows()
            .map(gd::Row::position)
            .collect::<Vec<_>>(),
        [0, 2]
    );

    assert!(table.restore_row(1).unwrap());
    assert!(!table.restore_row(1).unwrap());
    assert_eq!(table.live_row_count(), 3);
    assert_eq!(table.tombstone_count(), 0);
    assert_eq!(table.is_tombstoned(1), Ok(false));
    assert_eq!(table.tombstoned_rows().next(), None);

    assert_eq!(
        table.tombstone_row(3),
        Err(TableError::RowOutOfBounds {
            row: 3,
            row_count: 3
        })
    );

    assert_eq!(
        table.restore_row(3),
        Err(TableError::RowOutOfBounds {
            row: 3,
            row_count: 3
        })
    );

    assert_eq!(
        table.is_tombstoned(3),
        Err(TableError::RowOutOfBounds {
            row: 3,
            row_count: 3
        })
    );
}

#[test]
fn restore_all_rows_clears_every_tombstone() {
    let mut table = Table::new(people_schema());

    for id in 0_u64..4 {
        table
            .push_row([Value::U64(id), Value::from("row"), Value::Null])
            .unwrap();
    }

    table.tombstone_row(0).unwrap();
    table.tombstone_row(2).unwrap();

    assert_eq!(table.tombstone_count(), 2);
    assert_eq!(table.restore_all_rows(), 2);
    assert_eq!(table.tombstone_count(), 0);
    assert_eq!(table.live_row_count(), 4);
    assert_eq!(table.restore_all_rows(), 0);
}

#[test]
fn tombstone_flags_travel_with_copied_rows() {
    let mut table = Table::new(people_schema());

    for id in 0_u64..4 {
        table
            .push_row([Value::U64(id), Value::from("row"), Value::Null])
            .unwrap();
    }

    table.tombstone_row(1).unwrap();
    table.tombstone_row(3).unwrap();

    let range = table.copy_range(1..4).unwrap();

    assert_eq!(range.row_count(), 3);
    assert_eq!(
        range.is_tombstoned(0),
        Ok(true),
        "range copies the following row's tombstone"
    );
    assert_eq!(range.is_tombstoned(1), Ok(false));
    assert_eq!(range.is_tombstoned(2), Ok(true));
    assert_eq!(range.tombstone_count(), 2);

    let selected = table.copy_rows(&[3, 1]).unwrap();

    assert_eq!(selected.is_tombstoned(0), Ok(true));
    assert_eq!(selected.is_tombstoned(1), Ok(true));
    assert_eq!(selected.tombstone_count(), 2);

    let live = table.copy_rows(&[0, 2]).unwrap();

    assert_eq!(live.tombstone_count(), 0);
    assert_eq!(live.tombstoned_rows().next(), None);
}

#[test]
fn popping_a_tombstoned_row_releases_its_flag() {
    let mut table = Table::new(people_schema());

    for id in 0_u64..3 {
        table
            .push_row([Value::U64(id), Value::from("row"), Value::Null])
            .unwrap();
    }

    table.tombstone_row(2).unwrap();
    table.tombstone_row(0).unwrap();

    assert_eq!(table.tombstone_count(), 2);

    assert!(table.pop_row());
    assert_eq!(table.row_count(), 2);
    assert_eq!(table.tombstone_count(), 1);
    assert_eq!(table.live_row_count(), 1);
}

#[test]
fn indexes_and_live_ordering_skip_tombstoned_rows() {
    let mut table = Table::new(people_schema());

    for (id, name, score) in [
        (1, "Ada", Value::I32(10)),
        (2, "Grace", Value::Null),
        (3, "Ada", Value::I32(30)),
        (4, "Linus", Value::Null),
    ] {
        table
            .push_row([Value::U64(id), Value::from(name), score])
            .unwrap();
    }

    table.tombstone_row(1).unwrap();

    let names = table.index(1).unwrap();

    assert_eq!(names.rows(IndexKeyRef::from("Ada")), &[0, 2]);
    assert_eq!(names.tombstoned_rows(), &[1]);
    assert_eq!(names.distinct_key_count(), 2);

    let scores = table.index(2).unwrap();

    assert_eq!(scores.null_rows(), &[3]);
    assert_eq!(scores.tombstoned_rows(), &[1]);

    let order = table
        .row_order_named("id", SortDirection::Ascending, NullOrder::Last)
        .unwrap();

    assert_eq!(order.positions(), &[0, 1, 2, 3]);
    assert_eq!(
        order
            .live_rows()
            .map(gd::Row::position)
            .collect::<Vec<_>>(),
        [0, 2, 3]
    );
}

#[test]
fn compact_removes_tombstoned_rows_and_maps_positions() {
    let mut table = Table::new(people_schema().with_unknown_fields(UnknownFields::Store));

    for (id, name, score) in [
        (0, "Ada", Value::I32(10)),
        (1, "Grace", Value::Null),
        (2, "Linus", Value::I32(30)),
        (3, "Barbara", Value::Null),
        (4, "Edsger", Value::I32(50)),
    ] {
        table
            .push_row([Value::U64(id), Value::from(name), score])
            .unwrap();
    }

    table
        .set_named(2, "note", "moves with row 2")
        .unwrap();
    table
        .set_named(3, "note", "removed with row 3")
        .unwrap();

    assert_eq!(table.set_property("source", "test"), None);

    table.tombstone_row(1).unwrap();
    table.tombstone_row(3).unwrap();

    let compaction = table.compact();

    assert_eq!(compaction.removed_rows(), &[1, 3]);
    assert_eq!(compaction.removed_count(), 2);
    assert!(!compaction.is_empty());
    assert_eq!(compaction.previous_row_count(), 5);

    let mapped: Vec<_> = (0..6)
        .map(|row| compaction.new_position(row))
        .collect();

    assert_eq!(mapped, [Some(0), None, Some(1), None, Some(2), None]);

    assert_eq!(table.row_count(), 3);
    assert_eq!(table.live_row_count(), 3);
    assert_eq!(table.tombstone_count(), 0);
    assert_eq!(table.tombstoned_rows().next(), None);
    assert_eq!(
        table.column(0).unwrap().as_slice::<u64>().unwrap(),
        &[0, 2, 4]
    );
    assert_eq!(table.cell_named(1, "name"), Ok(ValueRef::String("Linus")));
    assert_eq!(table.cell(1, 2), Ok(ValueRef::I32(30)));
    assert_eq!(
        table.cell_named(1, "note"),
        Ok(ValueRef::String("moves with row 2"))
    );
    assert_eq!(
        table.cell_named(2, "note"),
        Err(TableError::ColumnNotFound("note".into()))
    );
    assert_eq!(table.property("source"), Some(ValueRef::String("test")));

    // The compacted table keeps working as an ordinary table.
    let row = table
        .push_row([Value::U64(5), Value::from("Frances"), Value::Null])
        .unwrap();

    assert_eq!(row, 3);
    assert!(table.tombstone_row(0).unwrap());
    assert_eq!(table.compact().removed_rows(), &[0]);
    assert_eq!(
        table.column(0).unwrap().as_slice::<u64>().unwrap(),
        &[2, 4, 5]
    );
}

#[test]
fn compact_without_tombstones_changes_nothing() {
    let mut table = Table::new(people_schema());

    for id in 0_u64..3 {
        table
            .push_row([Value::U64(id), Value::from("row"), Value::Null])
            .unwrap();
    }

    table.tombstone_row(1).unwrap();
    table.restore_row(1).unwrap();

    let compaction = table.compact();

    assert!(compaction.is_empty());
    assert_eq!(compaction.removed_rows(), &[] as &[usize]);
    assert_eq!(compaction.previous_row_count(), 3);
    assert_eq!(compaction.new_position(2), Some(2));
    assert_eq!(compaction.new_position(3), None);
    assert_eq!(table.row_count(), 3);
    assert_eq!(
        table.column(0).unwrap().as_slice::<u64>().unwrap(),
        &[0, 1, 2]
    );

    let mut empty = Table::new(people_schema());

    assert!(empty.compact().is_empty());
    assert!(empty.is_empty());
}

#[test]
fn compacting_every_row_leaves_an_empty_table() {
    let schema = Schema::new([
        ColumnSpec::new("nothing", DataType::Null),
        ColumnSpec::new("id", DataType::U64),
    ])
    .unwrap();
    let mut table = Table::new(schema);

    for id in 0_u64..4 {
        table.push_row([Value::Null, Value::U64(id)]).unwrap();
    }

    for row in 0..4 {
        table.tombstone_row(row).unwrap();
    }

    let compaction = table.compact();

    assert_eq!(compaction.removed_rows(), &[0, 1, 2, 3]);
    assert!(table.is_empty());
    assert_eq!(table.column(0).unwrap().len(), 0);
    assert_eq!(table.column(1).unwrap().len(), 0);

    table.push_row([Value::Null, Value::U64(9)]).unwrap();

    assert_eq!(table.cell(0, 0), Ok(ValueRef::Null));
    assert_eq!(table.cell(0, 1), Ok(ValueRef::U64(9)));
}

#[test]
fn mutable_row_views_report_tombstoned_status() {
    let mut table = Table::new(people_schema());

    for id in 0_u64..3 {
        table
            .push_row([Value::U64(id), Value::from("row"), Value::Null])
            .unwrap();
    }

    table.tombstone_row(1).unwrap();

    assert!(!table.row_mut(0).unwrap().is_tombstoned());
    assert!(table.row_mut(1).unwrap().is_tombstoned());

    let mut tombstoned_positions = Vec::new();
    table.rows_mut().for_each(|row| {
        if row.is_tombstoned() {
            tombstoned_positions.push(row.position());
        }
    });

    assert_eq!(tombstoned_positions, [1]);
}

#[test]
fn concurrent_appends_are_live_after_existing_tombstones() {
    let schema = Schema::new([
        ColumnSpec::new("arg", DataType::U32),
        ColumnSpec::new("result", DataType::U64),
    ])
    .unwrap();
    let mut table = Table::new(schema);
    table
        .push_row([Value::U32(0), Value::U64(0)])
        .unwrap();
    table
        .push_row([Value::U32(1), Value::U64(1)])
        .unwrap();
    table.tombstone_row(0).unwrap();

    let builder = ConcurrentTableBuilder::new(table.schema_arc());
    builder
        .push_row([Value::U32(2), Value::U64(4)])
        .unwrap();
    builder
        .push_row([Value::U32(3), Value::U64(9)])
        .unwrap();

    assert_eq!(builder.append_to(&mut table), Ok(2..4));
    assert_eq!(table.row_count(), 4);
    assert_eq!(table.tombstone_count(), 1);
    assert_eq!(table.live_row_count(), 3);
    assert_eq!(table.is_tombstoned(1), Ok(false));
    assert_eq!(table.is_tombstoned(2), Ok(false));
    assert_eq!(table.is_tombstoned(3), Ok(false));
    assert_eq!(
        table
            .live_rows()
            .map(gd::Row::position)
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
}

#[cfg(feature = "rayon")]
#[test]
fn parallel_copies_preserve_tombstone_flags() {
    let mut table = Table::new(people_schema());

    for id in 0_u64..6 {
        table
            .push_row([Value::U64(id), Value::from("row"), Value::Null])
            .unwrap();
    }

    table.tombstone_row(1).unwrap();
    table.tombstone_row(5).unwrap();

    let range = table.par_copy_range(1..6).unwrap();

    assert_eq!(range.is_tombstoned(0), Ok(true));
    assert_eq!(range.is_tombstoned(1), Ok(false));
    assert_eq!(range.is_tombstoned(4), Ok(true));

    let selected = table.par_copy_rows(&[5, 4, 1]).unwrap();

    assert_eq!(selected.is_tombstoned(0), Ok(true));
    assert_eq!(selected.is_tombstoned(1), Ok(false));
    assert_eq!(selected.is_tombstoned(2), Ok(true));
    assert_eq!(selected.tombstone_count(), 2);
}

proptest! {
    #[test]
    fn compact_keeps_exactly_the_live_rows(
        rows in prop::collection::vec((any::<i64>(), any::<bool>()), 0..256)
    ) {
        let schema = Schema::new([
            ColumnSpec::new("value", DataType::I64),
            ColumnSpec::new("maybe", DataType::I64).nullable(true),
        ])
        .unwrap();
        let mut table = Table::new(schema);
        for (row, (value, _)) in rows.iter().enumerate() {
            let maybe = if row % 3 == 0 { Value::Null } else { Value::I64(*value) };
            table.push_row([Value::I64(*value), maybe]).unwrap();
        }
        for (row, (_, tombstoned)) in rows.iter().enumerate() {
            if *tombstoned {
                table.tombstone_row(row).unwrap();
            }
        }
        let before: Vec<_> = table
            .live_rows()
            .map(|row| (row.position(), row.get(0).unwrap(), row.get(1).unwrap()))
            .map(|(position, value, maybe)| (position, value.to_owned(), maybe.to_owned()))
            .collect();

        let compaction = table.compact();

        prop_assert_eq!(table.row_count(), before.len());
        prop_assert_eq!(table.tombstone_count(), 0);
        prop_assert_eq!(compaction.removed_count(), rows.len() - before.len());
        for (new_position, (old_position, value, maybe)) in before.iter().enumerate() {
            prop_assert_eq!(compaction.new_position(*old_position), Some(new_position));
            prop_assert_eq!(table.cell(new_position, 0).unwrap().to_owned(), value.clone());
            prop_assert_eq!(table.cell(new_position, 1).unwrap().to_owned(), maybe.clone());
        }
        for &removed in compaction.removed_rows() {
            prop_assert!(rows[removed].1);
            prop_assert_eq!(compaction.new_position(removed), None);
        }
    }

    #[test]
    fn typed_column_round_trips(values in prop::collection::vec(any::<i64>(), 0..512)) {
        let schema = Schema::new([ColumnSpec::new("value", DataType::I64)]).unwrap();
        let mut table = Table::with_capacity(schema, values.len());
        for value in &values {
            table.push_row([Value::I64(*value)]).unwrap();
        }

        prop_assert_eq!(
            table.column(0).unwrap().as_slice::<i64>().unwrap(),
            values.as_slice()
        );
        let actual: Vec<_> = table
            .column(0)
            .unwrap()
            .iter()
            .map(|value| value.to_i64().unwrap())
            .collect();
        prop_assert_eq!(actual, values);
    }

    #[test]
    fn row_order_matches_stable_slice_sort(values in prop::collection::vec(any::<i64>(), 0..512)) {
        let schema = Schema::new([ColumnSpec::new("value", DataType::I64)]).unwrap();
        let mut table = Table::with_capacity(schema, values.len());
        for value in &values {
            table.push_row([Value::I64(*value)]).unwrap();
        }
        let order = table
            .row_order(0, SortDirection::Ascending, NullOrder::Last)
            .unwrap();
        let mut expected: Vec<_> = (0..values.len()).collect();
        expected.sort_by_key(|position| values[*position]);
        prop_assert_eq!(order.positions(), expected);
    }
}

fn every_type_row(seed: u8) -> Vec<Value> {
    let seed_i64 = i64::from(seed);

    vec![
        Value::Null,
        Value::Bool(seed % 2 == 0),
        Value::I8(i8::try_from(seed).unwrap()),
        Value::I16(i16::from(seed) * 3),
        Value::I32(i32::from(seed) * 5),
        Value::I64(seed_i64 * 7),
        Value::U8(seed),
        Value::U16(u16::from(seed) * 3),
        Value::U32(u32::from(seed) * 5),
        Value::U64(u64::from(seed) * 7),
        Value::F32(f32::from(seed) / 2.0),
        Value::F64(f64::from(seed) / 4.0),
        Value::from(format!("text {seed}").as_str()),
        Value::Bytes(vec![seed; 3].into_boxed_slice()),
        Value::Uuid(uuid::Uuid::from_u128(u128::from(seed))),
        Value::I64(seed_i64),
    ]
}

fn every_type_table() -> Table {
    let types = [
        DataType::Null,
        DataType::Bool,
        DataType::I8,
        DataType::I16,
        DataType::I32,
        DataType::I64,
        DataType::U8,
        DataType::U16,
        DataType::U32,
        DataType::U64,
        DataType::F32,
        DataType::F64,
        DataType::String,
        DataType::Bytes,
        DataType::Uuid,
    ];

    let mut columns: Vec<ColumnSpec> = types
        .iter()
        .enumerate()
        .map(|(position, &data_type)| {
            ColumnSpec::new(format!("c{position}"), data_type).nullable(true)
        })
        .collect();

    columns.push(ColumnSpec::new("required", DataType::I64));
    let mut table = Table::new(Schema::new(columns).unwrap());
    table.push_row_vec(every_type_row(1)).unwrap();
    let mut nulls = vec![Value::Null; 15];
    nulls.push(Value::I64(0));
    table.push_row_vec(nulls).unwrap();
    table.push_row_vec(every_type_row(3)).unwrap();

    table
}

#[test]
fn row_views_read_and_write_every_column_type() {
    let expected = every_type_table();
    let width = expected.column_count();

    // Range-backed views, including after a split, read the same values as `cell`.
    let mut table = every_type_table();
    let (mut left, mut right) = table.rows_mut().split_at(1);

    for (range, offset) in [(&mut left, 0), (&mut right, 1)] {
        for relative in 0..range.len() {
            let row = range.row_mut(relative).unwrap();

            assert_eq!(row.position(), offset + relative);
            assert_eq!(row.len(), width);

            for column in 0..width {
                assert_eq!(
                    row.get(column),
                    Some(expected.cell(offset + relative, column).unwrap())
                );
            }

            assert_eq!(row.get(width), None);
        }

        assert!(range.row_mut(range.len()).is_none());
    }

    // Writes through range-backed and table-backed views reach the same storage.
    table.rows_mut().for_each(|mut row| {
        let replacement = every_type_row(9);

        for (column, value) in replacement.into_iter().enumerate() {
            row.set(column, value).unwrap();
        }

        assert_eq!(
            row.set(width, Value::Null),
            Err(TableError::ColumnOutOfBounds {
                column: width,
                column_count: width,
            })
        );
    });
    let mut row = table.row_mut(1).unwrap();

    for column in 1..width - 1 {
        row.set(column, Value::Null).unwrap();
    }

    assert_eq!(
        row.set(width - 1, Value::Null),
        Err(TableError::NullNotAllowed { column: width - 1 })
    );

    for (position, value) in every_type_row(9).iter().enumerate() {
        assert_eq!(table.cell(0, position), Ok(value.as_ref()));
        assert_eq!(table.cell(2, position), Ok(value.as_ref()));

        let middle = if position == width - 1 {
            value.as_ref()
        } else {
            ValueRef::Null
        };

        assert_eq!(table.cell(1, position), Ok(middle));
    }
}

#[test]
fn nullable_numeric_views_expose_values_and_validity() {
    let schema = Schema::new([
        ColumnSpec::new("f64", DataType::F64).nullable(true),
        ColumnSpec::new("f32", DataType::F32).nullable(true),
        ColumnSpec::new("text", DataType::String).nullable(true),
    ])
    .unwrap();

    let mut table = Table::new(schema);

    // More than one 16-lane chunk, so both the vector body and the tail run.
    for row in 0..37_u16 {
        let value = (row % 3 != 0).then_some(f64::from(row));
        table
            .push_row([
                value.map_or(Value::Null, Value::F64),
                (row % 3 != 0)
                    .then_some(f32::from(row))
                    .map_or(Value::Null, Value::F32),
                Value::Null,
            ])
            .unwrap();
    }

    let expected: f64 = (0..37_u16)
        .filter(|row| row % 3 != 0)
        .map(f64::from)
        .sum();

    // Null slots can hold any placeholder, including NaN; sums must ignore it.
    let (_, [f64s, f32s]) = table.columns_io([], [0, 1]).unwrap();
    let (values, valid) = f64s
        .as_nullable_mut_slice::<f64>()
        .unwrap()
        .into_parts();

    for (value, &valid) in values.iter_mut().zip(valid.iter()) {
        if !valid {
            *value = f64::NAN;
        }
    }

    let (values, valid) = f32s
        .as_nullable_mut_slice::<f32>()
        .unwrap()
        .into_parts();

    for (value, &valid) in values.iter_mut().zip(valid.iter()) {
        if !valid {
            *value = f32::NAN;
        }
    }

    assert_eq!(table.column(0).unwrap().sum_f64().unwrap(), expected);

    let expected_f32: f32 = (0..37_u16)
        .filter(|row| row % 3 != 0)
        .map(f32::from)
        .sum();

    assert_eq!(table.column(1).unwrap().sum_f32().unwrap(), expected_f32);
    assert_eq!(table.cell(0, 0), Ok(ValueRef::Null));
    assert_eq!(table.cell(1, 0), Ok(ValueRef::F64(1.0)));

    // Flipping validity through the view exposes the stored value.
    let (_, [f64s]) = table.columns_io([], [0]).unwrap();
    let (values, valid) = f64s
        .as_nullable_mut_slice::<f64>()
        .unwrap()
        .into_parts();
    values[0] = 0.5;
    valid[0] = true;

    assert_eq!(table.cell(0, 0), Ok(ValueRef::F64(0.5)));

    let view = table
        .column(0)
        .unwrap()
        .as_nullable_slice::<f64>()
        .unwrap();

    assert_eq!(view.len(), 37);
    assert_eq!(view.value(0), Some(0.5));
    assert_eq!(view.value(3), None);
    assert_eq!(view.get(37), None);

    // Option-backed element types keep one `Option` per row.
    let text: &[Option<compact_str::CompactString>] = table
        .column(2)
        .unwrap()
        .as_nullable_slice::<compact_str::CompactString>()
        .unwrap();

    assert!(text.iter().all(Option::is_none));
}
