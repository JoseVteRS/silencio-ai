use serde_json::Value;

/// Deep-merge JSON values. Objects merge key-by-key; scalars and arrays from
/// `overlay` replace the base value.
pub fn merge_json_value(base: Value, overlay: Value) -> Value {
    match (base, overlay) {
        (Value::Object(mut base_map), Value::Object(overlay_map)) => {
            for (key, overlay_val) in overlay_map {
                let merged = if let Some(base_val) = base_map.remove(&key) {
                    merge_json_value(base_val, overlay_val)
                } else {
                    overlay_val
                };
                base_map.insert(key, merged);
            }
            Value::Object(base_map)
        }
        (_, overlay) => overlay,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn merges_nested_objects() {
        let base = json!({"mcpServers": {"user": {"command": "a"}}});
        let overlay = json!({"mcpServers": {"managed": {"command": "b"}}});
        let merged = merge_json_value(base, overlay);
        assert_eq!(
            merged,
            json!({
                "mcpServers": {
                    "user": {"command": "a"},
                    "managed": {"command": "b"}
                }
            })
        );
    }

    #[test]
    fn overlay_scalar_replaces_base() {
        let base = json!({"version": 1});
        let overlay = json!({"version": 2});
        assert_eq!(merge_json_value(base, overlay), json!({"version": 2}));
    }

    #[test]
    fn adds_new_top_level_key() {
        let base = json!({"a": 1});
        let overlay = json!({"b": 2});
        assert_eq!(merge_json_value(base, overlay), json!({"a": 1, "b": 2}));
    }

    #[test]
    fn empty_base_uses_overlay() {
        let base = json!({});
        let overlay = json!({"mcpServers": {}});
        let expected = overlay.clone();
        assert_eq!(merge_json_value(base, overlay), expected);
    }
}
