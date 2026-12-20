use std::collections::HashMap;

pub(super) fn class_list(attrs: &HashMap<String, String>, built_in: &[&str]) -> String {
    let mut classes: Vec<&str> = built_in.to_vec();
    let authored = attrs.get("class").map(String::as_str).unwrap_or_default();

    for name in authored.split([' ', '\t', '\n', '\u{c}', '\r']) {
        if !name.is_empty() && !classes.contains(&name) {
            classes.push(name);
        }
    }

    classes.join(" ")
}

pub(super) fn class_attribute(attrs: &HashMap<String, String>) -> String {
    let classes = class_list(attrs, &[]);

    if classes.is_empty() {
        String::new()
    } else {
        format!(r#" class="{classes}""#)
    }
}
