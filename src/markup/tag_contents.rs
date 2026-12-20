use super::self_closing::{find_open, find_tag_end};

pub(super) fn find_closing(source: &str, tag: &str, from: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let length = tag.len() + 3;

    (from..(bytes.len() + 1).saturating_sub(length)).find(|&index| {
        bytes[index] == b'<'
            && bytes[index + 1] == b'/'
            && bytes[index + 2..index + length - 1].eq_ignore_ascii_case(tag.as_bytes())
            && bytes[index + length - 1] == b'>'
    })
}

fn next_pair(source: &str, tag: &str, from: usize) -> Option<(usize, usize, usize)> {
    let open = find_open(source, tag, from)?;
    let close = find_tag_end(source, open + tag.len() + 1)?;
    let closing = find_closing(source, tag, close + 1)?;

    Some((open, close, closing))
}

pub(super) fn first_tag_content<'a>(source: &'a str, tag: &str) -> Option<&'a str> {
    next_pair(source, tag, 0).map(|(_, close, closing)| &source[close + 1..closing])
}

pub(super) fn all_tag_contents<'a>(source: &'a str, tag: &str) -> Vec<&'a str> {
    let mut contents = Vec::new();
    let mut position = 0;

    while let Some((_, close, closing)) = next_pair(source, tag, position) {
        contents.push(&source[close + 1..closing]);
        position = closing + tag.len() + 3;
    }

    contents
}

pub(super) fn strip_tag_pairs(source: &str, tag: &str) -> String {
    let mut output = String::new();
    let mut last_index = 0;

    while let Some((open, _, closing)) = next_pair(source, tag, last_index) {
        output.push_str(&source[last_index..open]);
        last_index = closing + tag.len() + 3;
    }

    output.push_str(&source[last_index..]);
    output
}

pub(super) fn tag_attributes<'a>(source: &'a str, tag: &str) -> Vec<&'a str> {
    let mut attributes = Vec::new();
    let mut position = 0;

    while let Some(open) = find_open(source, tag, position) {
        let Some(close) = find_tag_end(source, open + tag.len() + 1) else {
            break;
        };

        attributes.push(&source[open + tag.len() + 1..close]);
        position = close + 1;
    }

    attributes
}
