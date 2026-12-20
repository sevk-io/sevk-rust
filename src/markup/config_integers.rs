const MAX_SAFE_INTEGER: &str = "9007199254740991";

fn unsafe_integer(token: &str) -> Option<String> {
    let (sign, digits) = match token.strip_prefix('-') {
        Some(digits) => ("-", digits),
        None => ("", token),
    };

    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    let significant = digits.trim_start_matches('0');
    let is_unsafe = significant.len() > MAX_SAFE_INTEGER.len()
        || (significant.len() == MAX_SAFE_INTEGER.len() && significant > MAX_SAFE_INTEGER);

    is_unsafe.then(|| format!("{sign}{significant}"))
}

pub(super) fn mark_unsafe_integers(source: &str) -> String {
    regex!(r#""(?:[^"\\]|\\[\s\S])*"|-?[0-9]+(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?"#)
        .replace_all(source, |captures: &regex::Captures| {
            let token = &captures[0];

            match unsafe_integer(token) {
                Some(_) => format!("\"\\u0000{token}\""),
                None => token.to_string(),
            }
        })
        .into_owned()
}

pub(super) fn exact_integer(text: &str) -> Option<String> {
    text.strip_prefix('\0').and_then(unsafe_integer)
}
