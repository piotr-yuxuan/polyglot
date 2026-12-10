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
