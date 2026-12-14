//! The catalog the module ships: every command the core answers is declared, every form it serves is declared, and no param is a key shown back.

use fs_broadcast_service::{
    COMMAND_CREATE, COMMAND_DELETE, COMMAND_GET, COMMAND_LIST, COMMAND_RENAME, COMMAND_ROTATE_KEY,
    COMMAND_STOP, COMMAND_TARGET_ADD, COMMANDS, FORMS,
};

#[test]
fn every_command_of_the_core_is_declared_with_help_in_both_languages() {
    let doc: serde_json::Value = serde_json::from_str(COMMANDS).unwrap();
    let declared: Vec<&str> = doc["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["capability"].as_str().unwrap())
        .collect();
    for name in [
        COMMAND_LIST,
        COMMAND_GET,
        COMMAND_CREATE,
        COMMAND_RENAME,
        COMMAND_ROTATE_KEY,
        COMMAND_STOP,
        COMMAND_DELETE,
        COMMAND_TARGET_ADD,
    ] {
        assert!(declared.contains(&name), "{name} is not declared");
    }
    for c in doc["commands"].as_array().unwrap() {
        assert!(c["help"]["text"]["en"].is_string() && c["help"]["text"]["de"].is_string());
        if c["access"] == "write" && c["capability"] != "stream.create" {
            assert_eq!(
                c["expect"], "required",
                "{} takes the revision",
                c["capability"]
            );
        }
    }
}

#[test]
fn the_forms_show_no_key_field() {
    let forms: serde_json::Value = serde_json::from_str(FORMS).unwrap();
    let text = forms.to_string();
    assert!(
        !text.contains("\"key\""),
        "no field named key (the one-time value is publisher-key)"
    );
    assert!(text.contains("rows") && text.contains("single-record"));
}
