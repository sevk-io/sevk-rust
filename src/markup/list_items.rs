use super::content::process_list_item;
use super::error::RenderError;
use super::limits::{render_error, RenderBudget, MAX_RENDER_OUTPUT};
use super::self_closing::{find_tag_end, is_tag_name_end};
use super::styles::parse_attributes;

struct OpenItem {
    start: usize,
    end: usize,
    parent: String,
}

fn is_item_opening(bytes: &[u8], index: usize) -> bool {
    bytes.len() > index + 3
        && bytes[index + 1].eq_ignore_ascii_case(&b'l')
        && bytes[index + 2].eq_ignore_ascii_case(&b'i')
        && is_tag_name_end(bytes[index + 3])
}

fn is_item_closing(bytes: &[u8], index: usize) -> bool {
    bytes
        .get(index..index + 5)
        .is_some_and(|candidate| candidate.eq_ignore_ascii_case(b"</li>"))
}

fn find_byte(content: &str, byte: u8, from: usize) -> Option<usize> {
    content.as_bytes()[from..]
        .iter()
        .position(|&candidate| candidate == byte)
        .map(|offset| from + offset)
}

pub(super) fn process_list_items(
    content: &str,
    budget: &mut RenderBudget,
) -> Result<String, RenderError> {
    budget.charge_scan_work(content.len())?;

    let bytes = content.as_bytes();
    let mut open: Vec<OpenItem> = Vec::new();
    let mut collected = String::with_capacity(content.len());
    let mut cursor = 0;
    let mut search = 0;

    while let Some(index) = find_byte(content, b'<', search) {
        search = index + 1;

        if is_item_closing(bytes, index) {
            let Some(item) = open.pop() else {
                continue;
            };

            collected.push_str(&content[cursor..index]);

            let rendered = process_list_item(
                &parse_attributes(&content[item.start + 3..item.end], false),
                &collected,
            );

            collected = item.parent;
            collected.push_str(&rendered);
            cursor = index + "</li>".len();
            search = cursor;

            continue;
        }

        if !is_item_opening(bytes, index) {
            continue;
        }

        let Some(end) = find_tag_end(content, index + 3) else {
            break;
        };

        collected.push_str(&content[cursor..index]);
        open.push(OpenItem {
            start: index,
            end,
            parent: std::mem::take(&mut collected),
        });
        cursor = end + 1;
        search = cursor;
    }

    collected.push_str(&content[cursor..]);

    while let Some(mut item) = open.pop() {
        item.parent.push_str(&content[item.start..=item.end]);
        item.parent.push_str(&collected);
        collected = item.parent;
    }

    if collected.len() > MAX_RENDER_OUTPUT {
        return Err(render_error(format!(
            "Email markup expands beyond the maximum size of {MAX_RENDER_OUTPUT} bytes"
        )));
    }

    Ok(collected)
}
