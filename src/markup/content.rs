use std::collections::HashMap;

use super::classes::class_attribute;
use super::error::RenderError;
use super::self_closing::{find_open, find_tag_end, replace_self_closing};
use super::styles::{extract_all_style_attributes, parse_attributes, style_to_string};
use super::tag_contents::find_closing;

fn style_with_default_margin(attrs: &HashMap<String, String>) -> String {
    let mut style = extract_all_style_attributes(attrs);
    style
        .entry("margin".to_string())
        .or_insert_with(|| "0".to_string());
    style_to_string(&style)
}

pub(super) fn process_heading(attrs: &HashMap<String, String>, inner: &str) -> String {
    let level = attrs
        .get("level")
        .map(String::as_str)
        .filter(|level| !level.is_empty())
        .unwrap_or("1");
    format!(
        r#"<h{} style="{}"{}>{}</h{}>"#,
        level,
        style_with_default_margin(attrs),
        class_attribute(attrs),
        inner,
        level
    )
}

pub(super) fn process_paragraph(attrs: &HashMap<String, String>, inner: &str) -> String {
    format!(
        r#"<p style="{}"{}>{}</p>"#,
        style_with_default_margin(attrs),
        class_attribute(attrs),
        inner
    )
}

pub(super) fn process_text(attrs: &HashMap<String, String>, inner: &str) -> String {
    let style = extract_all_style_attributes(attrs);
    format!(
        r#"<span style="{}"{}>{}</span>"#,
        style_to_string(&style),
        class_attribute(attrs),
        inner
    )
}

pub(super) fn process_link(attrs: &HashMap<String, String>, inner: &str) -> String {
    let href = attrs
        .get("href")
        .filter(|value| !value.is_empty())
        .map(String::as_str)
        .unwrap_or("#");
    let target = attrs
        .get("target")
        .filter(|value| !value.is_empty())
        .map(String::as_str)
        .unwrap_or("_blank");
    let style = extract_all_style_attributes(attrs);
    format!(
        r#"<a href="{}" target="{}" style="{}"{}>{}</a>"#,
        href,
        target,
        style_to_string(&style),
        class_attribute(attrs),
        inner
    )
}

pub(super) fn process_list(attrs: &HashMap<String, String>, inner: &str) -> String {
    let tag = match attrs.get("type").map(String::as_str) {
        Some("ordered") => "ol",
        _ => "ul",
    };
    let mut style = extract_all_style_attributes(attrs);
    style
        .entry("margin".to_string())
        .or_insert_with(|| "0".to_string());
    if let Some(list_style) = attrs.get("list-style-type") {
        style.insert("list-style-type".to_string(), list_style.clone());
    }

    format!(
        r#"<{} style="{}"{}>{}</{}>"#,
        tag,
        style_to_string(&style),
        class_attribute(attrs),
        inner,
        tag
    )
}

pub(super) fn process_list_item(attrs: &HashMap<String, String>, inner: &str) -> String {
    let style = extract_all_style_attributes(attrs);
    format!(
        r#"<li style="{}"{}>{}</li>"#,
        style_to_string(&style),
        class_attribute(attrs),
        inner
    )
}

pub(super) fn process_images(content: &str, linkable: bool) -> Result<String, RenderError> {
    replace_self_closing(content, "image", false, |attributes| {
        let attrs = parse_attributes(attributes, false);
        let src = attrs.get("src").map(String::as_str).unwrap_or("");
        let alt = attrs.get("alt").map(String::as_str).unwrap_or("");
        let mut style = extract_all_style_attributes(&attrs);
        style
            .entry("vertical-align".to_string())
            .or_insert_with(|| "middle".to_string());
        style
            .entry("max-width".to_string())
            .or_insert_with(|| "100%".to_string());

        let width = dimension_attribute("width", attrs.get("width"));
        let height = dimension_attribute("height", attrs.get("height"));
        let image = format!(
            r#"<img src="{}" alt="{}"{}{} style="{}"{} />"#,
            src,
            alt,
            width,
            height,
            style_to_string(&style),
            class_attribute(&attrs)
        );

        Ok(match attrs.get("href").filter(|href| !href.is_empty()) {
            Some(href) if linkable => {
                let target = attrs
                    .get("target")
                    .filter(|value| !value.is_empty())
                    .map(String::as_str)
                    .unwrap_or("_blank");
                format!(
                    r#"<a href="{href}" target="{target}" style="text-decoration:none">{image}</a>"#
                )
            }
            _ => image,
        })
    })
}

pub(super) fn process_images_outside_anchors(content: &str) -> Result<String, RenderError> {
    let mut output = String::with_capacity(content.len());
    let mut last_index = 0;

    while let Some(opening) = find_open(content, "a", last_index) {
        let Some(closing_bracket) = find_tag_end(content, opening + 2) else {
            break;
        };
        let end = find_closing(content, "a", closing_bracket + 1)
            .map_or(content.len(), |closing| closing + "</a>".len());

        output.push_str(&process_images(&content[last_index..opening], true)?);
        output.push_str(&process_images(&content[opening..end], false)?);
        last_index = end;
    }

    output.push_str(&process_images(&content[last_index..], true)?);
    Ok(output)
}

pub(super) fn process_dividers(content: &str) -> Result<String, RenderError> {
    let result = replace_self_closing(content, "divider", false, |attributes| {
        let attrs = parse_attributes(attributes, false);
        let style = extract_all_style_attributes(&attrs);
        Ok(format!(
            r#"<hr style="{}"{} />"#,
            style_to_string(&style),
            class_attribute(&attrs)
        ))
    })?;

    Ok(regex!(r"(?i-u)</divider>")
        .replace_all(&result, "")
        .to_string())
}

fn dimension_attribute(name: &str, value: Option<&String>) -> String {
    value
        .map(|value| value.replacen("px", "", 1))
        .filter(|value| !value.is_empty())
        .map(|value| format!(r#" {name}="{value}""#))
        .unwrap_or_default()
}
