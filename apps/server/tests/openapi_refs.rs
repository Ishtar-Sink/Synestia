use serde_json::Value;

const SCHEMA_PREFIX: &str = "#/components/schemas/";

fn collect_refs(value: &Value, refs: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(reference)) = map.get("$ref") {
                refs.push(reference.clone());
            }
            map.values().for_each(|child| collect_refs(child, refs));
        }
        Value::Array(items) => items.iter().for_each(|child| collect_refs(child, refs)),
        _ => {}
    }
}

// O `openapi-typescript` do app recusa o documento inteiro por uma única `$ref` quebrada.
#[test]
fn every_schema_ref_resolves() {
    let document = serde_json::to_value(synestia_server::http::router::openapi()).expect("JSON");
    let schemas = &document["components"]["schemas"];
    let mut refs = Vec::new();
    collect_refs(&document, &mut refs);

    let mut missing: Vec<String> = refs
        .iter()
        .filter_map(|reference| reference.strip_prefix(SCHEMA_PREFIX))
        .filter(|name| schemas.get(*name).is_none())
        .map(str::to_owned)
        .collect();
    missing.sort();
    missing.dedup();

    assert!(missing.is_empty(), "schemas sem registro: {missing:?}");
}
