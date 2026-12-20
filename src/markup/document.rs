use super::code_blocks::{hold_code_blocks, written_code_blocks};
use super::error::RenderError;
use super::hidden_preview::find_hidden_preview_div;
use super::self_closing::{find_open, replace_self_closing};
use super::tag_contents::{all_tag_contents, first_tag_content, strip_tag_pairs, tag_attributes};

const INFALLIBLE_REMOVAL: &str = "removing a tag never fails";

#[derive(Debug, Clone, Default)]
pub struct EmailHeadSettings {
    pub title: Option<String>,
    pub preview_text: Option<String>,
    pub styles: Option<String>,
    pub fonts: Vec<FontConfig>,
    pub lang: Option<String>,
    pub dir: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FontConfig {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct ParsedEmailContent {
    pub body: String,
    pub head_settings: EmailHeadSettings,
}

pub(super) fn normalize_markup(content: &str) -> String {
    let mut result = content.to_string();

    if result.contains("<link") {
        let re = regex!(r#"<link([ \t\n\r\f]+(?:[\w-]+=(?:"[^"]*"|'[^']*')\s+)*)href="#);
        result = re.replace_all(&result, "<sevk-link${1}href=").to_string();
        result = result.replace("</link>", "</sevk-link>");
    }

    if !result.contains("<sevk-email") && !result.contains("<email") && !result.contains("<mail") {
        result = format!("<mail><body>{result}</body></mail>");
    }

    result
}

pub(super) fn generate_font_links(fonts: &[FontConfig]) -> String {
    fonts
        .iter()
        .map(|f| {
            format!(
                r#"<link href="{}" rel="stylesheet" type="text/css" />"#,
                f.url
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Splits markup into its body and head settings.
pub fn parse_email_html(content: &str) -> ParsedEmailContent {
    let mut held = Vec::new();
    let mut parsed = parse_held_email(&hold_code_blocks(content, &mut held));
    let written = |value: &str| written_code_blocks(value, &held);
    let settings = &mut parsed.head_settings;

    parsed.body = written(&parsed.body);
    for value in [
        &mut settings.title,
        &mut settings.preview_text,
        &mut settings.styles,
        &mut settings.lang,
        &mut settings.dir,
    ]
    .into_iter()
    .flatten()
    {
        *value = written(value);
    }
    for font in &mut settings.fonts {
        font.name = written(&font.name);
        font.url = written(&font.url);
    }

    parsed
}

fn parse_held_email(content: &str) -> ParsedEmailContent {
    if find_open(content, "email", 0).is_some() || find_open(content, "mail", 0).is_some() {
        parse_sevk_markup(content)
    } else {
        parse_html_document(content)
    }
}

fn read_root_language(attributes: Option<&str>, head_settings: &mut EmailHeadSettings) {
    let Some(attributes) = attributes else {
        return;
    };

    if let Some(captures) =
        regex!(r#"(?:^|[ \t\n\r\f])(?i-u:lang=)["']([^"']*)["']"#).captures(attributes)
    {
        head_settings.lang = Some(captures[1].to_string());
    }
    if let Some(captures) =
        regex!(r#"(?:^|[ \t\n\r\f])(?i-u:dir=)["']([^"']*)["']"#).captures(attributes)
    {
        head_settings.dir = Some(captures[1].to_string());
    }
}

fn parse_html_document(content: &str) -> ParsedEmailContent {
    let mut head_settings = EmailHeadSettings::default();
    read_root_language(
        tag_attributes(content, "html").into_iter().next(),
        &mut head_settings,
    );
    if let Some(title) = first_tag_content(content, "title") {
        head_settings.title = Some(title.trim().to_string());
    }

    let styles = all_tag_contents(content, "style");
    if !styles.is_empty() {
        head_settings.styles = Some(styles.join("\n"));
    }

    let href_re = regex!(r#"(?i-u:href=)["']([^"']*)["']"#);
    let family_re = regex!(r"family=([^:&]+)");
    for attributes in tag_attributes(content, "link") {
        let Some(href) = href_re.captures(attributes).map(|caps| caps[1].to_string()) else {
            continue;
        };
        if !href.to_lowercase().contains("fonts") {
            continue;
        }
        let index = head_settings.fonts.len();
        head_settings.fonts.push(FontConfig {
            id: format!("font-{index}"),
            name: family_re
                .captures(&href)
                .map(|family| family[1].replace('+', " "))
                .unwrap_or_else(|| format!("Font {}", index + 1)),
            url: href,
        });
    }

    let mut body = first_tag_content(content, "body")
        .unwrap_or(content)
        .to_string();
    if let Some((inner, full)) = find_hidden_preview_div(content) {
        head_settings.preview_text = Some(inner.trim().to_string());
        body = body.replacen(&full, "", 1);
    }

    ParsedEmailContent {
        body: body.trim().to_string(),
        head_settings,
    }
}

fn parse_sevk_markup(content: &str) -> ParsedEmailContent {
    let mut head_settings = EmailHeadSettings::default();

    read_root_language(
        tag_attributes(content, "email")
            .into_iter()
            .next()
            .or_else(|| tag_attributes(content, "mail").into_iter().next()),
        &mut head_settings,
    );

    if let Some(title) = first_tag_content(content, "title") {
        head_settings.title = Some(title.trim().to_string());
    }

    if let Some(preview) = first_tag_content(content, "preview") {
        head_settings.preview_text = Some(preview.trim().to_string());
    }

    let styles = all_tag_contents(content, "style");
    if !styles.is_empty() {
        head_settings.styles = Some(
            styles
                .into_iter()
                .map(str::trim)
                .filter(|style| !style.is_empty())
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }

    let font_name_re = regex!(r#"(?i-u:name=)["']([^"']*)["']"#);
    let font_url_re = regex!(r#"(?i-u:url=)["']([^"']*)["']"#);
    for attributes in tag_attributes(content, "font") {
        let (name, url) = match (
            font_name_re.captures(attributes),
            font_url_re.captures(attributes),
        ) {
            (Some(name), Some(url)) => (name, url),
            _ => continue,
        };
        if head_settings.fonts.iter().any(|font| font.url == url[1]) {
            continue;
        }
        head_settings.fonts.push(FontConfig {
            id: format!("font-{}", head_settings.fonts.len()),
            name: name[1].to_string(),
            url: url[1].to_string(),
        });
    }

    let body = first_tag_content(content, "body")
        .map(str::trim)
        .filter(|body| !body.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| strip_head_elements(content).trim().to_string());

    ParsedEmailContent {
        body,
        head_settings,
    }
}

fn strip_head_elements(content: &str) -> String {
    let remove = |_: &str| Ok::<String, RenderError>(String::new());
    let body = replace_self_closing(content, "email", false, remove).expect(INFALLIBLE_REMOVAL);
    let body = replace_self_closing(&body, "mail", false, remove).expect(INFALLIBLE_REMOVAL);
    let mut body = regex!(r"(?i-u)</(?:email|mail)>")
        .replace_all(&body, "")
        .to_string();
    for tag in ["head", "title", "preview", "style"] {
        body = strip_tag_pairs(&body, tag);
    }
    let body = replace_self_closing(&body, "font", false, remove).expect(INFALLIBLE_REMOVAL);
    regex!(r"(?i-u)</font>").replace_all(&body, "").to_string()
}
