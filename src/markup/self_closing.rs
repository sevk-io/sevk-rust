use super::error::RenderError;

pub(super) fn is_tag_name_end(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0c | b'/' | b'>')
}

pub(super) fn find_open(source: &str, tag: &str, from: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let name = tag.as_bytes();
    let length = name.len() + 1;

    (from..bytes.len().saturating_sub(length)).find(|&index| {
        bytes[index] == b'<'
            && bytes[index + 1..index + length].eq_ignore_ascii_case(name)
            && is_tag_name_end(bytes[index + length])
    })
}

pub(super) fn find_tag_end(source: &str, from: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut quote = 0u8;

    for (index, &byte) in bytes.iter().enumerate().skip(from) {
        if quote != 0 {
            if byte == b'<' {
                break;
            }

            if byte == quote {
                quote = 0;
            }
        } else if (byte == b'"' || byte == b'\'') && index > 0 && bytes[index - 1] == b'=' {
            quote = byte;
        } else if byte == b'>' {
            return Some(index);
        }
    }

    source[from..].find('>').map(|index| from + index)
}

pub(super) fn replace_self_closing<F>(
    source: &str,
    tag: &str,
    self_close_only: bool,
    mut processor: F,
) -> Result<String, RenderError>
where
    F: FnMut(&str) -> Result<String, RenderError>,
{
    let name_length = tag.len() + 1;
    let bytes = source.as_bytes();
    let mut output = String::new();
    let mut last_index = 0;
    let mut position = 0;

    while let Some(open) = find_open(source, tag, position) {
        let Some(close) = find_tag_end(source, open + name_length) else {
            break;
        };
        position = close + 1;

        if self_close_only && bytes[close - 1] != b'/' {
            continue;
        }

        let attributes_end = if self_close_only { close - 1 } else { close };
        output.push_str(&source[last_index..open]);
        output.push_str(&processor(&source[open + name_length..attributes_end])?);
        last_index = close + 1;
    }

    output.push_str(&source[last_index..]);
    Ok(output)
}
