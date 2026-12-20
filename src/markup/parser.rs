use regex::Regex;
use std::collections::HashMap;

use super::error::RenderError;
use super::limits::{render_error, RenderBudget, MAX_RENDER_OUTPUT, MAX_TAG_ITERATIONS};
use super::self_closing::find_tag_end;
use super::styles::parse_attributes;

pub(super) fn process_tag<F>(
    content: &str,
    tag_name: &str,
    mut processor: F,
    budget: &mut RenderBudget,
    raw_attributes: bool,
) -> Result<String, RenderError>
where
    F: FnMut(HashMap<String, String>, &str, &mut RenderBudget) -> Result<String, RenderError>,
{
    let mut result = content.to_string();
    let close_re = Regex::new(&format!("(?i-u)</{tag_name}>")).unwrap();
    let nested_open_re = Regex::new(&format!(r"(?i-u:<{tag_name})[ \t\n\r\f/>]")).unwrap();

    for _ in 0..MAX_TAG_ITERATIONS {
        budget.charge_scan_work(result.len())?;
        let mut replacements = Vec::new();
        let mut openings: Vec<(usize, usize, String)> = Vec::new();
        let mut position = 0;
        while let Some(found) = nested_open_re.find_at(&result, position) {
            let name_end = found.end() - 1;
            let Some(end) = find_tag_end(&result, name_end) else {
                break;
            };
            openings.push((found.start(), end + 1, result[name_end..end].to_string()));
            position = end + 1;
        }
        if openings.is_empty() {
            break;
        }
        let mut consumed_until = 0;

        for (start, attrs_end, attrs_source) in openings {
            if start < consumed_until {
                continue;
            }

            let remaining = &result[attrs_end..];
            let Some(close_match) = close_re.find(remaining) else {
                budget.charge_scan_work(remaining.len())?;
                continue;
            };
            budget.charge_scan_work(close_match.start())?;

            let inner = &remaining[..close_match.start()];
            if nested_open_re.is_match(inner) {
                continue;
            }

            let attrs = parse_attributes(&attrs_source, raw_attributes);
            let end = attrs_end + close_match.end();
            replacements.push((start, end, processor(attrs, inner, budget)?));
            consumed_until = end;
        }

        if replacements.is_empty() {
            break;
        }

        let mut rebuilt = String::new();
        let mut cursor = 0;
        for (start, end, replacement) in replacements {
            rebuilt.push_str(&result[cursor..start]);
            rebuilt.push_str(&replacement);
            cursor = end;
            if rebuilt.len() > MAX_RENDER_OUTPUT {
                return Err(render_error(format!(
                    "Email markup expands beyond the maximum size of {MAX_RENDER_OUTPUT} bytes"
                )));
            }
        }
        rebuilt.push_str(&result[cursor..]);
        if rebuilt == result {
            break;
        }
        result = rebuilt;
    }

    Ok(result)
}
