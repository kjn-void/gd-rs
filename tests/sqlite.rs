//! In-memory `SQLite` integration and property tests.

#![cfg(feature = "sqlite")]

use gd::{
    Argument, Arguments, ColumnSpec, DataType, Schema, SqliteDatabase, SqliteError, Value,
    ValueRef,
};
use proptest::prelude::*;
use uuid::Uuid;

fn positional(values: impl IntoIterator<Item = Value>) -> Arguments {
    values
        .into_iter()
        .map(Argument::positional)
        .collect::<Arguments>()
}

#[test]
fn positional_values_round_trip_through_an_inferred_table() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    database
        .execute_batch(
            "CREATE TABLE item(id INTEGER, name TEXT, payload BLOB, score REAL, note TEXT)",
        )
        .unwrap();
    database
        .execute(
            "INSERT INTO item VALUES (?1, ?2, ?3, ?4, ?5)",
            &positional([
                Value::I64(7),
                Value::from("café"),
                Value::from(vec![0_u8, 1, 255]),
                Value::F64(1.5),
                Value::Null,
            ]),
        )
        .unwrap();

    let table = database
        .query_table(
            "SELECT id, name, payload, score, note FROM item",
            &Arguments::new(),
        )
        .unwrap();

    assert_eq!(table.row_count(), 1);
    assert_eq!(table.schema().column(0).unwrap().data_type(), DataType::I64);
    assert_eq!(
        table.schema().column(4).unwrap().data_type(),
        DataType::Null
    );

    let row = table.row(0).unwrap();

    assert_eq!(row.get_named("id"), Some(ValueRef::I64(7)));
    assert_eq!(row.get_named("name"), Some(ValueRef::String("café")));
    assert_eq!(
        row.get_named("payload"),
        Some(ValueRef::Bytes(&[0, 1, 255]))
    );
    assert_eq!(row.get_named("score"), Some(ValueRef::F64(1.5)));
    assert_eq!(row.get_named("note"), Some(ValueRef::Null));
}

#[test]
fn named_parameter_policy_is_lossless_and_explicit() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    database
        .execute_batch("CREATE TABLE item(id INTEGER, name TEXT)")
        .unwrap();
    let mut arguments = Arguments::new();
    arguments.push_named("id", 3_i64);
    arguments.push_named("name", "alpha");

    assert_eq!(
        database
            .execute("INSERT INTO item VALUES (:id, @name)", &arguments)
            .unwrap(),
        1
    );

    let mut duplicate = arguments.clone();
    duplicate.push_named("id", 4_i64);

    assert!(matches!(
        database.execute("INSERT INTO item VALUES (:id, :name)", &duplicate),
        Err(SqliteError::DuplicateParameter(_))
    ));

    let mut missing = Arguments::new();
    missing.push_named("id", 1_i64);

    assert!(matches!(
        database.execute("INSERT INTO item VALUES (:id, :name)", &missing),
        Err(SqliteError::MissingParameter(_))
    ));

    let mut extra = arguments;
    extra.push_named("unused", 1_i64);

    assert!(matches!(
        database.execute("INSERT INTO item VALUES (:id, :name)", &extra),
        Err(SqliteError::UnknownParameter(_))
    ));
}

#[test]
fn parameter_modes_and_integer_range_are_checked() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    let mut mixed = Arguments::new();
    mixed.push_named("value", 1_i64);
    mixed.push_positional(2_i64);

    assert!(matches!(
        database.query_table("SELECT :value, ?2", &mixed),
        Err(SqliteError::MixedStatementParameters | SqliteError::MixedArguments)
    ));

    assert!(matches!(
        database.query_table("SELECT ?1", &positional([Value::U64(u64::MAX)])),
        Err(SqliteError::UnsignedOutOfRange { value: u64::MAX })
    ));
    assert!(matches!(
        database.query_table("SELECT ?1, ?2", &positional([Value::I64(1)])),
        Err(SqliteError::ParameterCount {
            expected: 2,
            actual: 1
        })
    ));
}

#[test]
fn execute_rejects_row_returning_statements_before_any_write() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    database
        .execute_batch("CREATE TABLE item(id INTEGER)")
        .unwrap();

    assert!(matches!(
        database.execute(
            "INSERT INTO item VALUES (1) RETURNING id",
            &Arguments::new()
        ),
        Err(SqliteError::ExecuteReturnedResults)
    ));
    assert!(matches!(
        database.execute("SELECT id FROM item WHERE 0", &Arguments::new()),
        Err(SqliteError::ExecuteReturnedResults)
    ));

    let table = database
        .query_table("SELECT count(*) FROM item", &Arguments::new())
        .unwrap();

    assert_eq!(table.cell(0, 0), Ok(ValueRef::I64(0)));
}

#[test]
fn explicit_schema_converts_bool_unsigned_float_and_uuid() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    let uuid = Uuid::parse_str("12345678-1234-5678-9abc-def012345678").unwrap();
    let schema = Schema::new([
        ColumnSpec::new("enabled", DataType::Bool),
        ColumnSpec::new("count", DataType::U32),
        ColumnSpec::new("ratio", DataType::F32),
        ColumnSpec::new("id", DataType::Uuid),
    ])
    .unwrap();

    let table = database
        .query_table_with_schema(
            "SELECT ?1, ?2, ?3, ?4",
            &positional([
                Value::Bool(true),
                Value::U32(42),
                Value::F32(1.25),
                Value::Uuid(uuid),
            ]),
            schema,
        )
        .unwrap();

    let row = table.row(0).unwrap();

    assert_eq!(row.get(0), Some(ValueRef::Bool(true)));
    assert_eq!(row.get(1), Some(ValueRef::U32(42)));
    assert_eq!(row.get(2), Some(ValueRef::F32(1.25)));
    assert_eq!(row.get(3), Some(ValueRef::Uuid(uuid)));
}

#[test]
fn explicit_schema_streams_owned_values_and_nulls_across_rows() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    let schema = Schema::new([
        ColumnSpec::new("id", DataType::I64),
        ColumnSpec::new("name", DataType::String).nullable(true),
        ColumnSpec::new("payload", DataType::Bytes).nullable(true),
    ])
    .unwrap();

    let mut table = database
        .query_table_with_schema(
            "SELECT 1, 'a long UTF-8 name: Åsa owns this imported value', x'0102' \
         UNION ALL SELECT 2, NULL, NULL \
         UNION ALL SELECT 3, 'another independently owned long name', x'030405'",
            &Arguments::new(),
            schema,
        )
        .unwrap();

    drop(database);

    assert_eq!(table.row_count(), 3);
    assert_eq!(
        table.column(0).unwrap().as_slice::<i64>().unwrap(),
        &[1, 2, 3]
    );
    assert_eq!(
        table.cell(0, 1),
        Ok(ValueRef::String(
            "a long UTF-8 name: Åsa owns this imported value"
        ))
    );
    assert_eq!(table.cell(0, 2), Ok(ValueRef::Bytes(&[1, 2])));
    assert_eq!(table.cell(1, 1), Ok(ValueRef::Null));
    assert_eq!(table.cell(1, 2), Ok(ValueRef::Null));

    table.set_cell(0, 1, Value::from("changed")).unwrap();

    assert_eq!(
        table.cell(2, 1),
        Ok(ValueRef::String("another independently owned long name"))
    );
    assert_eq!(table.cell(2, 2), Ok(ValueRef::Bytes(&[3, 4, 5])));
}

#[test]
fn explicit_schema_rejects_range_type_and_nullability_errors() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    let u8_schema = Schema::new([ColumnSpec::new("small", DataType::U8)]).unwrap();

    assert!(matches!(
        database.query_table_with_schema("SELECT 256", &Arguments::new(), u8_schema),
        Err(SqliteError::ValueOutOfRange { .. })
    ));

    let text_schema = Schema::new([ColumnSpec::new("text", DataType::String)]).unwrap();

    assert!(matches!(
        database.query_table_with_schema("SELECT x'00'", &Arguments::new(), text_schema),
        Err(SqliteError::ColumnType { .. })
    ));

    let non_null = Schema::new([ColumnSpec::new("required", DataType::I64)]).unwrap();

    assert!(matches!(
        database.query_table_with_schema("SELECT NULL", &Arguments::new(), non_null),
        Err(SqliteError::Table(_))
    ));
}

#[test]
fn inferred_schema_rejects_dynamic_mixed_storage_classes() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    assert!(matches!(
        database.query_table(
            "SELECT value FROM (SELECT 1 AS value UNION ALL SELECT 'one')",
            &Arguments::new()
        ),
        Err(SqliteError::MixedColumnType { .. })
    ));
}

#[test]
fn caller_can_use_native_transactions() {
    let mut database = SqliteDatabase::open_in_memory().unwrap();
    database
        .execute_batch("CREATE TABLE item(value INTEGER)")
        .unwrap();

    {
        let transaction = database.connection_mut().transaction().unwrap();
        transaction
            .execute("INSERT INTO item VALUES (1)", ())
            .unwrap();
        transaction.rollback().unwrap();
    }

    let table = database
        .query_table("SELECT value FROM item", &Arguments::new())
        .unwrap();

    assert!(table.is_empty());
}

#[test]
fn declared_table_schema_and_rows_are_materialized() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    database
        .execute_batch(
            "CREATE TABLE \"metric table\"(\
                 small INTEGER_I8 NOT NULL,\
                 count INTEGER_U16,\
                 ratio REAL_F32 NOT NULL,\
                 total INTEGER_U64 NOT NULL);\
             INSERT INTO \"metric table\" VALUES (-7, 42, 1.25, 9000);\
             INSERT INTO \"metric table\" VALUES (8, NULL, 2.5, 10000);",
        )
        .unwrap();

    let schema = database.schema_for_table("metric table").unwrap();

    assert_eq!(schema.len(), 4);
    assert_eq!(schema.column(0).unwrap().data_type(), DataType::I8);
    assert!(!schema.column(0).unwrap().is_nullable());
    assert_eq!(schema.column(1).unwrap().data_type(), DataType::U16);
    assert!(schema.column(1).unwrap().is_nullable());
    assert_eq!(schema.column(2).unwrap().data_type(), DataType::F32);
    assert_eq!(schema.column(3).unwrap().data_type(), DataType::U64);

    let table = database.load_table("metric table").unwrap();

    assert_eq!(table.row_count(), 2);
    assert_eq!(table.cell(0, 0), Ok(ValueRef::I8(-7)));
    assert_eq!(table.cell(0, 1), Ok(ValueRef::U16(42)));
    assert_eq!(table.cell(0, 2), Ok(ValueRef::F32(1.25)));
    assert_eq!(table.cell(1, 1), Ok(ValueRef::Null));
    assert_eq!(table.cell(1, 3), Ok(ValueRef::U64(10_000)));
}

#[test]
fn rowid_primary_keys_stay_nullable_while_rowid_aliases_do_not() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    database
        .execute_batch(
            "CREATE TABLE text_key(key TEXT PRIMARY KEY, value INTEGER);\
             INSERT INTO text_key VALUES (NULL, 1);\
             CREATE TABLE composite(a TEXT, b TEXT, PRIMARY KEY(a, b));\
             INSERT INTO composite VALUES (NULL, NULL);\
             CREATE TABLE desc_key(id INTEGER PRIMARY KEY DESC, value INTEGER);\
             INSERT INTO desc_key VALUES (NULL, 2);\
             CREATE TABLE rowid_key(id INTEGER PRIMARY KEY, value INTEGER);\
             INSERT INTO rowid_key VALUES (NULL, 3);",
        )
        .unwrap();

    for table_name in ["text_key", "desc_key"] {
        let schema = database.schema_for_table(table_name).unwrap();

        assert!(
            schema.column(0).unwrap().is_nullable(),
            "{table_name} primary key must stay nullable"
        );

        let table = database.load_table(table_name).unwrap();

        assert_eq!(table.cell(0, 0), Ok(ValueRef::Null));
    }

    let composite_schema = database.schema_for_table("composite").unwrap();

    assert!(composite_schema.column(0).unwrap().is_nullable());
    assert!(composite_schema.column(1).unwrap().is_nullable());
    assert_eq!(database.load_table("composite").unwrap().row_count(), 1);

    let rowid_schema = database.schema_for_table("rowid_key").unwrap();

    assert!(!rowid_schema.column(0).unwrap().is_nullable());

    let rowid_table = database.load_table("rowid_key").unwrap();

    assert_eq!(rowid_table.cell(0, 0), Ok(ValueRef::I64(1)));
}

#[test]
fn generated_columns_are_discovered_and_materialized() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    database
        .execute_batch(
            "CREATE TABLE generated(\
                 a INTEGER NOT NULL,\
                 b INTEGER GENERATED ALWAYS AS (a + 1) STORED,\
                 c INTEGER GENERATED ALWAYS AS (a + 2) VIRTUAL);\
             INSERT INTO generated(a) VALUES (10);",
        )
        .unwrap();

    let schema = database.schema_for_table("generated").unwrap();

    assert_eq!(schema.len(), 3);
    assert_eq!(schema.column(1).unwrap().name(), "b");
    assert_eq!(schema.column(2).unwrap().name(), "c");

    let table = database.load_table("generated").unwrap();

    assert_eq!(table.cell(0, 0), Ok(ValueRef::I64(10)));
    assert_eq!(table.cell(0, 1), Ok(ValueRef::I64(11)));
    assert_eq!(table.cell(0, 2), Ok(ValueRef::I64(12)));
}

#[test]
fn nan_binding_is_rejected_instead_of_becoming_null() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    database
        .execute_batch("CREATE TABLE measurement(value REAL)")
        .unwrap();

    assert!(matches!(
        database.execute(
            "INSERT INTO measurement VALUES (?1)",
            &positional([Value::F64(f64::NAN)])
        ),
        Err(SqliteError::NanFloat)
    ));

    assert!(matches!(
        database.execute(
            "INSERT INTO measurement VALUES (?1)",
            &positional([Value::F32(f32::NAN)])
        ),
        Err(SqliteError::NanFloat)
    ));

    assert_eq!(
        database
            .query_table("SELECT count(*) FROM measurement", &Arguments::new())
            .unwrap()
            .cell(0, 0),
        Ok(ValueRef::I64(0))
    );
}

#[test]
fn finite_real_values_outside_f32_range_are_rejected() {
    let database = SqliteDatabase::open_in_memory().unwrap();
    let schema = Schema::new([ColumnSpec::new("value", DataType::F32)]).unwrap();

    assert!(matches!(
        database.query_table_with_schema("SELECT 1e100", &Arguments::new(), schema),
        Err(SqliteError::ValueOutOfRange { .. })
    ));
}

#[test]
fn schema_discovery_reports_missing_and_unsupported_tables() {
    let database = SqliteDatabase::open_in_memory().unwrap();

    assert!(matches!(
        database.schema_for_table("missing"),
        Err(SqliteError::TableNotFound(_))
    ));

    database
        .execute_batch("CREATE TABLE unsupported(value GEOGRAPHY)")
        .unwrap();

    assert!(matches!(
        database.schema_for_table("unsupported"),
        Err(SqliteError::UnsupportedDeclaredType { .. })
    ));
}

proptest! {
    #[test]
    fn integer_text_and_blob_round_trip(
        integer in any::<i64>(),
        text in ".{0,256}",
        bytes in proptest::collection::vec(any::<u8>(), 0..256),
    ) {
        let database = SqliteDatabase::open_in_memory().unwrap();
        let table = database.query_table(
            "SELECT ?1 AS integer, ?2 AS text, ?3 AS bytes",
            &positional([
                Value::I64(integer),
                Value::from(text.clone()),
                Value::from(bytes.clone()),
            ]),
        ).unwrap();
        let row = table.row(0).unwrap();
        prop_assert_eq!(row.get(0), Some(ValueRef::I64(integer)));
        prop_assert_eq!(row.get(1), Some(ValueRef::String(&text)));
        prop_assert_eq!(row.get(2), Some(ValueRef::Bytes(&bytes)));
    }
}
