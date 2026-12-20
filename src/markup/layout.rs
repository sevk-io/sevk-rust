use std::collections::HashMap;

use super::classes::{class_attribute, class_list};
use super::styles::{extract_all_style_attributes, parse_px, style_to_string};

pub(super) fn process_section(attrs: &HashMap<String, String>, inner: &str) -> String {
    let mut style = extract_all_style_attributes(attrs);
    let mut td_style = HashMap::new();
    for key in [
        "padding",
        "padding-top",
        "padding-right",
        "padding-bottom",
        "padding-left",
    ] {
        if let Some(value) = style.remove(key) {
            td_style.insert(key.to_string(), value);
        }
    }
    if let Some(value) = style.remove("text-align") {
        td_style.insert("text-align".to_string(), value);
    }

    let radius_keys = [
        "border-radius",
        "border-top-left-radius",
        "border-top-right-radius",
        "border-bottom-left-radius",
        "border-bottom-right-radius",
    ];
    if radius_keys.iter().any(|key| style.contains_key(*key)) {
        style.insert("border-collapse".to_string(), "separate".to_string());
    }

    format!(
        r#"<table align="center" width="100%" border="0" cellPadding="0" cellSpacing="0" role="presentation" style="{}"{}>
<tbody>
<tr>
<td style="{}">{}</td>
</tr>
</tbody>
</table>"#,
        style_to_string(&style),
        class_attribute(attrs),
        style_to_string(&td_style),
        inner
    )
}

pub(super) fn process_column(attrs: &HashMap<String, String>, inner: &str) -> String {
    let mut style = extract_all_style_attributes(attrs);
    style
        .entry("vertical-align".to_string())
        .or_insert_with(|| "top".to_string());

    format!(
        r#"<td class="{}" style="{}">{}</td>"#,
        class_list(attrs, &["sevk-column"]),
        style_to_string(&style),
        inner
    )
}

pub(super) fn process_row(
    attrs: &HashMap<String, String>,
    inner: &str,
    row_index: usize,
) -> (String, Option<String>) {
    let gap = attrs.get("gap").map(String::as_str).unwrap_or("0");
    let mut style = extract_all_style_attributes(attrs);
    style.remove("gap");

    let gap_px = gap.replacen("px", "", 1);
    let gap_num = parse_px(&gap_px);
    let row_id = format!("sevk-row-{row_index}");
    let mut processed_inner = inner.to_string();

    let column_count = regex!(r#"class="sevk-column[ "]"#).find_iter(inner).count();
    if column_count > 1 {
        let equal_width = format!("{}%", 100 / column_count);
        let column_re = regex!(r#"<td class="sevk-column((?: [^"]*)?)" style="([^"]*)"#);
        processed_inner = column_re
            .replace_all(&processed_inner, |captures: &regex::Captures| {
                let authored = &captures[1];
                let existing_style = &captures[2];
                if regex!(r"(?:^|;)\s*(?:min-|max-)?width\s*:").is_match(existing_style) {
                    captures[0].to_string()
                } else {
                    format!(
                        r#"<td class="sevk-column{authored}" style="width:{equal_width};{existing_style}"#
                    )
                }
            })
            .to_string();
    }

    let gap_rule = if gap_num > 0 {
        let spacer = format!(
            r#"</td><td class="sevk-gap" style="width:{gap_px}px;min-width:{gap_px}px" width="{gap_px}"></td><td class="sevk-column"#
        );
        let insertion = regex!(r#"</td>\s*<td class="sevk-column([ "])"#);
        processed_inner = insertion
            .replace_all(&processed_inner, |captures: &regex::Captures| {
                format!("{spacer}{}", &captures[1])
            })
            .to_string();

        Some(format!(".{row_id} .sevk-gap{{display:none !important;}}.{row_id} > tbody > tr > td.sevk-column{{display:block !important;width:100% !important;margin-bottom:{gap_px}px !important;}}.{row_id} > tbody > tr > td.sevk-column:last-of-type{{margin-bottom:0 !important;}}"))
    } else {
        None
    };

    let html = format!(
        r#"<table align="center" width="100%" border="0" cellPadding="0" cellSpacing="0" role="presentation" class="{}" style="{}">
<tbody style="width:100%">
<tr style="width:100%">{}</tr>
</tbody>
</table>"#,
        class_list(attrs, &["sevk-row-table", &row_id]),
        style_to_string(&style),
        regex!(r#"class="sevk-column([ "])"#)
            .replace_all(&processed_inner, "class=\"sevk-column\u{7f}$1")
    );

    (html, gap_rule)
}

pub(super) fn process_container(attrs: &HashMap<String, String>, inner: &str) -> String {
    let style = extract_all_style_attributes(attrs);
    let mut td_style = HashMap::new();
    let mut table_style = HashMap::new();
    let visual_keys = [
        "background-color",
        "background-image",
        "background-size",
        "background-position",
        "background-repeat",
        "border",
        "border-top",
        "border-right",
        "border-bottom",
        "border-left",
        "border-color",
        "border-width",
        "border-style",
        "border-radius",
        "border-top-left-radius",
        "border-top-right-radius",
        "border-bottom-left-radius",
        "border-bottom-right-radius",
        "padding",
        "padding-top",
        "padding-right",
        "padding-bottom",
        "padding-left",
    ];

    for (key, value) in style {
        if visual_keys.contains(&key.as_str()) {
            td_style.insert(key, value);
        } else {
            table_style.insert(key, value);
        }
    }

    if [
        "border-radius",
        "border-top-left-radius",
        "border-top-right-radius",
        "border-bottom-left-radius",
        "border-bottom-right-radius",
    ]
    .iter()
    .any(|key| td_style.contains_key(*key))
    {
        table_style.insert("border-collapse".to_string(), "separate".to_string());
    }

    if let Some(width) = table_style.get("width").cloned() {
        if width != "100%" && width != "auto" {
            table_style.entry("max-width".to_string()).or_insert(width);
            table_style.insert("width".to_string(), "100%".to_string());
        }
    }

    // container centering is deliberately opt-in so editor preview and email output agree
    format!(
        r#"<table width="100%" border="0" cellPadding="0" cellSpacing="0" role="presentation" style="{}"{}>
<tbody>
<tr style="width:100%">
<td style="{}">{}</td>
</tr>
</tbody>
</table>"#,
        style_to_string(&table_style),
        class_attribute(attrs),
        style_to_string(&td_style),
        inner
    )
}
