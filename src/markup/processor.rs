use std::collections::HashMap;

use regex::Regex;

use super::code_blocks::{
    hold_code_blocks, release_code_blocks, written_code_blocks, HeldCodeBlock,
};
use super::content::{
    process_dividers, process_heading, process_images, process_images_outside_anchors,
    process_link, process_list, process_paragraph, process_text,
};
use super::error::RenderError;
use super::layout::{process_column, process_container, process_row, process_section};
use super::limits::{assert_markup_depth, render_error, RenderBudget, MAX_RENDER_OUTPUT};
use super::list_items::process_list_items;
use super::mso::process_button;
use super::parser::process_tag;
use super::self_closing::replace_self_closing;
use super::styles::parse_attributes;
use super::syntax::process_codeblock;
use super::template::process_block_tag;

pub(super) fn process_markup(
    content: &str,
    held: &mut Vec<HeldCodeBlock>,
) -> Result<(String, String), RenderError> {
    assert_markup_depth(content)?;
    let mut budget = RenderBudget::default();

    let mut result = process_tag(
        content,
        "block",
        |attrs, inner, _| expand_block(&attrs, Some(inner), held),
        &mut budget,
        true,
    )?;
    result = replace_self_closing(&result, "block", true, |attributes| {
        expand_block(&parse_attributes(attributes, true), None, held)
    })?;
    assert_markup_depth(&result)?;

    result = alias_link_tags(&result);
    result = process_tag(
        &result,
        "section",
        |attrs, inner, _| Ok(process_section(&attrs, inner)),
        &mut budget,
        false,
    )?;
    result = process_tag(
        &result,
        "column",
        |attrs, inner, _| Ok(process_column(&attrs, inner)),
        &mut budget,
        false,
    )?;

    let mut row_index = 0;
    let mut gap_rules = Vec::new();
    result = process_tag(
        &result,
        "row",
        |attrs, inner, _| {
            let (html, gap_rule) = process_row(&attrs, inner, row_index);
            row_index += 1;
            if let Some(rule) = gap_rule {
                gap_rules.push(rule);
            }
            Ok(html)
        },
        &mut budget,
        false,
    )?;
    result = regex!("class=\"sevk-column\u{7f}([ \"])")
        .replace_all(&result, "class=\"sevk-column$1")
        .to_string();

    result = process_tag(
        &result,
        "container",
        |attrs, inner, _| Ok(process_container(&attrs, inner)),
        &mut budget,
        false,
    )?;
    result = process_tag(
        &result,
        "heading",
        |attrs, inner, _| Ok(process_heading(&attrs, inner)),
        &mut budget,
        false,
    )?;
    result = process_tag(
        &result,
        "paragraph",
        |attrs, inner, _| Ok(process_paragraph(&attrs, inner)),
        &mut budget,
        false,
    )?;
    result = process_tag(
        &result,
        "text",
        |attrs, inner, _| Ok(process_text(&attrs, inner)),
        &mut budget,
        false,
    )?;
    result = process_tag(
        &result,
        "button",
        |attrs, inner, _| Ok(process_button(&attrs, &process_images(inner, false)?)),
        &mut budget,
        false,
    )?;
    result = process_tag(
        &result,
        "sevk-link",
        |attrs, inner, _| Ok(process_link(&attrs, &process_images(inner, false)?)),
        &mut budget,
        false,
    )?;
    result = process_images_outside_anchors(&result)?;
    result = regex!(r"(?i-u)</image>")
        .replace_all(&result, "")
        .to_string();
    result = process_dividers(&result)?;
    result = process_tag(
        &result,
        "list",
        |attrs, inner, _| Ok(process_list(&attrs, inner)),
        &mut budget,
        false,
    )?;
    result = process_list_items(&result, &mut budget)?;
    budget.charge_scan_work(result.len())?;
    result = release_code_blocks(&result, held, |block, length| {
        let html = process_codeblock(
            &parse_attributes(&block.attributes, false),
            &block.code,
            &mut budget,
        );
        if length + html.len() > MAX_RENDER_OUTPUT {
            return Err(render_error(format!(
                "Email markup expands beyond the maximum size of {MAX_RENDER_OUTPUT} bytes"
            )));
        }
        Ok(html)
    })?;
    result = strip_markup_wrappers(&result)?;

    let gap_styles = if gap_rules.is_empty() {
        String::new()
    } else {
        format!(
            "@media only screen and (max-width:479px){{{}}}",
            written_code_blocks(&gap_rules.join(""), held)
        )
    };

    Ok((result.trim().to_string(), gap_styles))
}

fn alias_link_tags(content: &str) -> String {
    let result =
        regex!(r#"(?i-u:<link)([ \t\n\r\f]+(?:[\w-]+=(?:"[^"]*"|'[^']*')\s+)*)(?i-u:href=)"#)
            .replace_all(content, "<sevk-link${1}href=")
            .to_string();
    regex!(r"(?i-u)</link>")
        .replace_all(&result, "</sevk-link>")
        .to_string()
}

fn expand_block(
    attrs: &HashMap<String, String>,
    inner: Option<&str>,
    held: &mut Vec<HeldCodeBlock>,
) -> Result<String, RenderError> {
    let written =
        |name: &str| written_code_blocks(attrs.get(name).map_or("", String::as_str), held);
    let attributes = HashMap::from([
        ("template".to_string(), written("template")),
        ("config".to_string(), written("config")),
    ]);
    let inner = inner.map_or_else(String::new, |inner| written_code_blocks(inner, held));
    let expanded = process_block_tag(&attributes, &inner)?;

    Ok(hold_code_blocks(&expanded, held))
}

fn strip_markup_wrappers(content: &str) -> Result<String, RenderError> {
    let stray_tags = regex!(
        r"(?i-u)</(?:container|section|row|column|heading|paragraph|text|button|sevk-link)>"
    );
    let mut result = stray_tags.replace_all(content, "").to_string();

    for tag in ["sevk-email", "sevk-body", "email", "mail", "body"] {
        result = replace_self_closing(&result, tag, false, |_| Ok(String::new()))?;
        result = Regex::new(&format!("(?i-u)</{tag}>"))
            .unwrap()
            .replace_all(&result, "")
            .to_string();
    }

    Ok(result)
}
