use std::collections::HashMap;

use polyglot_sql::scope::SourceKind;
use polyglot_sql::{build_scope_for_dialect, parse_one, DialectType};

#[test]
fn a_scope_built_under_a_dialect_reads_its_names() {
    // Snowflake keeps a quoted name's case and folds an unquoted one: `"c"` beside a CTE `c` is a
    // table, not the CTE.
    let sql = "with c as (select a from s.t) select a from \"c\"";
    let expression = parse_one(sql, DialectType::Snowflake).unwrap();
    let scope = build_scope_for_dialect(&expression, &HashMap::new(), Some(DialectType::Snowflake));
    assert_eq!(
        scope.sources.get("c").map(|c| &c.kind),
        Some(&SourceKind::Table)
    );
    // Redshift's FROM navigates a `SUPER` value: `o.items` after `s.t o` is no table.
    let sql = "select f from s.t o, o.items f";
    let expression = parse_one(sql, DialectType::Redshift).unwrap();
    let scope = build_scope_for_dialect(&expression, &HashMap::new(), Some(DialectType::Redshift));
    assert!(scope
        .sources
        .get("f")
        .is_none_or(|f| f.kind != SourceKind::Table));
}

#[test]
fn a_lineage_builds_its_scope_under_its_dialect() {
    use polyglot_sql::traversal::ExpressionWalk;
    // As above, `"c"` beside a CTE `c` is a table in Snowflake: the lineage of `k` reaches `"c"`,
    // and not `s.t`, which the CTE reads.
    let sql = "with c as (select a, k from s.t) select k from \"c\" join s.u using (k)";
    let expression = parse_one(sql, DialectType::Snowflake).unwrap();
    let tables = serde_json::json!({"tables": [
        {"name": "t", "schema": "s", "columns": [{"name": "a", "type": "INT"}, {"name": "k", "type": "INT"}]},
        {"name": "c", "columns": [{"name": "a", "type": "INT"}, {"name": "k", "type": "INT"}]},
        {"name": "u", "schema": "s", "columns": [{"name": "k", "type": "INT"}]},
    ]});
    let schema = polyglot_sql::mapping_schema_from_validation_schema_with_dialect(
        &serde_json::from_value(tables).unwrap(),
        DialectType::Snowflake,
    );
    let node = polyglot_sql::lineage_at_with_schema(
        0,
        &expression,
        Some(&schema),
        Some(DialectType::Snowflake),
        false,
    )
    .unwrap();
    let read: Vec<String> = node.walk().map(|node| node.source_name.clone()).collect();
    assert!(read.contains(&"c".to_string()), "{read:?}");
    assert!(!read.contains(&"s.t".to_string()), "{read:?}");
}
