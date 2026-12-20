use super::self_closing::{find_open, find_tag_end};
use super::tag_contents::find_closing;

pub(super) fn find_hidden_preview_div(html: &str) -> Option<(String, String)> {
    let hidden_style = regex!(r#"(?i-u:style=)["'][^"']*(?i-u:display:)\s*(?i-u:none)"#);
    let mut position = 0;

    while let Some(open) = find_open(html, "div", position) {
        let close = find_tag_end(html, open + 4)?;
        let opening_tag = &html[open..=close];

        if hidden_style.is_match(opening_tag) {
            let closing = find_closing(html, "div", close + 1)?;
            return Some((
                html[close + 1..closing].to_string(),
                html[open..closing + "</div>".len()].to_string(),
            ));
        }

        position = close + 1;
    }

    None
}
