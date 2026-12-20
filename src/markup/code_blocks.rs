use std::convert::Infallible;

use super::self_closing::{find_open, find_tag_end};
use super::tag_contents::find_closing;

pub(super) struct HeldCodeBlock {
    pub(super) source: String,
    pub(super) attributes: String,
    pub(super) code: String,
}

pub(super) fn hold_code_blocks(text: &str, held: &mut Vec<HeldCodeBlock>) -> String {
    let mut output = String::with_capacity(text.len());
    let mut last_index = 0;

    while let Some(opening) = find_open(text, "codeblock", last_index) {
        let name_end = opening + "<codeblock".len();
        let Some(closing_bracket) = find_tag_end(text, name_end) else {
            break;
        };
        let Some(closing) = find_closing(text, "codeblock", closing_bracket + 1) else {
            break;
        };
        let end = closing + "</codeblock>".len();

        output.push_str(&text[last_index..opening].replace('\u{7f}', "\u{7f}\u{7f}"));
        output.push_str(&format!("\u{7f}{}\u{7f}", held.len()));
        held.push(HeldCodeBlock {
            source: text[opening..end].to_string(),
            attributes: text[name_end..closing_bracket].to_string(),
            code: text[closing_bracket + 1..closing].to_string(),
        });
        last_index = end;
    }

    output.push_str(&text[last_index..].replace('\u{7f}', "\u{7f}\u{7f}"));
    output
}

pub(super) fn release_code_blocks<E>(
    text: &str,
    held: &[HeldCodeBlock],
    mut render: impl FnMut(&HeldCodeBlock, usize) -> Result<String, E>,
) -> Result<String, E> {
    let bytes = text.as_bytes();
    let mut output = String::with_capacity(text.len());
    let mut last_index = 0;
    let mut index = 0;

    while index + 1 < bytes.len() {
        if bytes[index] != 0x7f {
            index += 1;
            continue;
        }

        if bytes[index + 1] == 0x7f {
            output.push_str(&text[last_index..index]);
            output.push('\u{7f}');
            index += 2;
            last_index = index;
            continue;
        }

        let digits_end = (index + 1..bytes.len())
            .find(|&position| !bytes[position].is_ascii_digit())
            .unwrap_or(bytes.len());
        if digits_end == index + 1 || digits_end == bytes.len() || bytes[digits_end] != 0x7f {
            index += 1;
            continue;
        }

        output.push_str(&text[last_index..index]);
        match text[index + 1..digits_end]
            .parse::<usize>()
            .ok()
            .and_then(|position| held.get(position))
        {
            Some(block) => {
                let html = render(block, output.len())?;
                output.push_str(&html);
            }
            None => output.push_str(&text[index..=digits_end]),
        }
        index = digits_end + 1;
        last_index = index;
    }

    output.push_str(&text[last_index..]);
    Ok(output)
}

pub(super) fn written_code_blocks(text: &str, held: &[HeldCodeBlock]) -> String {
    match release_code_blocks::<Infallible>(text, held, |block, _| Ok(block.source.clone())) {
        Ok(written) => written,
        Err(never) => match never {},
    }
}
