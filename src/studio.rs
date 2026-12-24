use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_SOURCE_BYTES: usize = 120_000;
pub const LANGUAGES: &[(&str, &str)] = &[
    ("rust", "Rust"),
    ("javascript", "JavaScript"),
    ("typescript", "TypeScript"),
    ("tsx", "TSX"),
    ("json", "JSON"),
    ("sql", "SQL"),
    ("php", "PHP"),
    ("plain", "Plain text"),
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioState {
    pub source: String,
    pub title: String,
    pub language: String,
    pub preset: String,
    pub compare: bool,
    pub padding: u32,
    pub font_size: u32,
    pub line_numbers: bool,
    pub background: String,
    pub theme: String,
    pub cleanup_fences: bool,
    pub cleanup_numbers: bool,
    pub cleanup_indent: bool,
}

impl Default for StudioState {
    fn default() -> Self {
        Self {
            source: "pub async fn share(snippet: Snippet) -> Result<Image> {\n    let formatted = format_code(&snippet.source)?;\n    let artwork = render_artwork(formatted, snippet.style)?;\n    let image = export_png(artwork).await?;\n    notify_ready(&snippet.title).await?;\n    Ok(image)\n}\n\nasync fn notify_ready(title: &str) -> Result<()> {\n    tracing::info!(snippet = title, \"snippet export ready\");\n    Ok(())\n}".into(),
            title: "share.rs".into(),
            language: "rust".into(),
            preset: "team".into(),
            compare: false,
            padding: 32,
            font_size: 14,
            line_numbers: true,
            background: "aurora".into(),
            theme: "#211d31".into(),
            cleanup_fences: false,
            cleanup_numbers: false,
            cleanup_indent: false,
        }
    }
}

#[derive(Debug, Clone)]
#[laravel::input]
pub struct StudioRequest {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub preset: String,
    #[serde(default)]
    pub compare: bool,
    #[serde(default)]
    pub padding: u32,
    #[serde(default)]
    pub font_size: u32,
    #[serde(default = "default_true")]
    pub line_numbers: bool,
    #[serde(default)]
    pub background: String,
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub cleanup_fences: bool,
    #[serde(default)]
    pub cleanup_numbers: bool,
    #[serde(default)]
    pub cleanup_indent: bool,
    #[serde(default)]
    pub action: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct PreviewResponse {
    pub html: String,
    pub svg: String,
    pub width: u32,
    pub height: u32,
    pub source: String,
    pub formatted: Option<String>,
    pub diff: String,
    pub format_supported: bool,
    pub message: String,
}

pub fn normalize_request(input: StudioRequest) -> StudioState {
    let defaults = StudioState::default();
    let language = if LANGUAGES.iter().any(|(key, _)| *key == input.language) {
        input.language
    } else {
        defaults.language
    };
    let mut source = if input.source.is_empty() {
        defaults.source
    } else {
        input.source
    };
    source.truncate(source.floor_char_boundary(MAX_SOURCE_BYTES));
    if input.cleanup_fences || input.cleanup_numbers || input.cleanup_indent {
        source = cleanup(
            &source,
            input.cleanup_fences,
            input.cleanup_numbers,
            input.cleanup_indent,
        );
    }
    let title = sanitize_title(
        if input.title.is_empty() {
            &defaults.title
        } else {
            &input.title
        },
        &language,
    );
    StudioState {
        source,
        title,
        language,
        preset: if input.preset == "tutorial" {
            "tutorial".into()
        } else {
            "team".into()
        },
        compare: input.compare,
        padding: input.padding.clamp(16, 96),
        font_size: input.font_size.clamp(11, 24),
        line_numbers: input.line_numbers,
        background: valid_background(&input.background),
        theme: valid_color(&input.theme),
        cleanup_fences: input.cleanup_fences,
        cleanup_numbers: input.cleanup_numbers,
        cleanup_indent: input.cleanup_indent,
    }
}

fn valid_background(value: &str) -> String {
    match value {
        "none" | "sunset" | "ocean" | "lavender" | "paper" => value.into(),
        _ => "aurora".into(),
    }
}

fn valid_color(value: &str) -> String {
    if value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        value.into()
    } else {
        "#211d31".into()
    }
}

fn sanitize_title(value: &str, language: &str) -> String {
    let mut title = value
        .chars()
        .filter(|c| !c.is_control() && *c != '<' && *c != '>')
        .collect::<String>();
    title.truncate(80);
    if title.trim().is_empty() {
        format!("snippet.{}", extension(language))
    } else {
        title
    }
}

fn extension(language: &str) -> &'static str {
    match language {
        "rust" => "rs",
        "javascript" => "js",
        "typescript" => "ts",
        "tsx" => "tsx",
        "json" => "json",
        "sql" => "sql",
        "php" => "php",
        _ => "txt",
    }
}

pub fn cleanup(source: &str, fences: bool, numbers: bool, indent: bool) -> String {
    let mut lines = source
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if fences && lines.first().is_some_and(|line| line.trim_start().starts_with("```")) {
        lines.remove(0);
        if lines.last().is_some_and(|line| line.trim() == "```") {
            lines.pop();
        }
    }
    if numbers {
        for line in &mut lines {
            let trimmed = line.trim_start();
            let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
            if digits > 0 && trimmed.as_bytes().get(digits) == Some(&b' ') {
                *line = trimmed[digits + 1..].into();
            }
        }
    }
    if indent {
        let min = lines
            .iter()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.len() - line.trim_start().len())
            .min()
            .unwrap_or(0);
        if min > 0 {
            for line in &mut lines {
                *line = line.get(min..).unwrap_or("").into();
            }
        }
    }
    lines.join("\n")
}

pub fn format_source(source: &str, language: &str) -> (Option<String>, bool, String) {
    match language {
        "json" => match serde_json::from_str::<Value>(source) {
            Ok(value) => (
                Some(serde_json::to_string_pretty(&value).unwrap_or_else(|_| source.into())),
                true,
                "JSON formatted by Rust serde_json.".into(),
            ),
            Err(_) => (None, true, "JSON is invalid, so it was not changed.".into()),
        },
        "sql" => (
            Some(format_sql(source)),
            true,
            "SQL keywords and clauses formatted by the Rust formatter.".into(),
        ),
        "rust" | "javascript" | "typescript" | "tsx" | "php" => {
            let formatted = source.lines().map(str::trim_end).collect::<Vec<_>>().join("\n");
            (
                Some(formatted),
                true,
                "Whitespace normalized by the Rust formatter.".into(),
            )
        }
        _ => (None, false, "Formatting is not available for plain text.".into()),
    }
}

fn format_sql(source: &str) -> String {
    let mut result = source.trim().to_owned();
    for keyword in [
        "select",
        "from",
        "where",
        "group by",
        "order by",
        "limit",
        "left join",
        "right join",
        "inner join",
    ] {
        result = result.replace(keyword, &keyword.to_uppercase());
        result = result.replace(&keyword.to_uppercase(), &format!("\n{}", keyword.to_uppercase()));
    }
    result.trim().into()
}

pub fn diff(before: &str, after: &str) -> String {
    let old = before.lines().collect::<Vec<_>>();
    let new = after.lines().collect::<Vec<_>>();
    let mut output = String::new();
    for (index, line) in old.iter().enumerate() {
        if new.get(index) == Some(line) {
            output.push_str(&format!("  {line}\n"));
        } else {
            output.push_str(&format!("- {line}\n"));
            if let Some(replacement) = new.get(index) {
                output.push_str(&format!("+ {replacement}\n"));
            }
        }
    }
    for line in new.iter().skip(old.len()) {
        output.push_str(&format!("+ {line}\n"));
    }
    output
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn kind(word: &str, language: &str) -> &'static str {
    let keywords = match language {
        "rust" => "fn let mut pub async await Result Ok struct impl use mod match",
        "javascript" | "typescript" | "tsx" => {
            "const let var function return async await import export from interface type"
        }
        "php" => "function return public private class use new",
        "sql" => "SELECT FROM WHERE INSERT UPDATE DELETE JOIN ON AS AND OR",
        _ => "true false null",
    };
    if keywords.split_whitespace().any(|item| item.eq_ignore_ascii_case(word)) {
        "keyword"
    } else if word.parse::<f64>().is_ok() {
        "number"
    } else if word.starts_with('"') || word.starts_with('\'') || word.starts_with('`') {
        "string"
    } else if word.chars().next().is_some_and(|c| c.is_uppercase()) {
        "type"
    } else {
        "plain"
    }
}

fn highlight_line(line: &str, language: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |out: &mut String, word: &mut String| {
        if !word.is_empty() {
            let token = escape_html(word);
            out.push_str(&format!(
                "<span class=\"tok-{}\">{}</span>",
                kind(word, language),
                token
            ));
            word.clear();
        }
    };
    for ch in line.chars() {
        if ch.is_alphanumeric() || ch == '_' || ch == '#' {
            word.push(ch);
        } else {
            flush(&mut out, &mut word);
            out.push_str(&escape_html(&ch.to_string()));
        }
    }
    flush(&mut out, &mut word);
    out
}

pub fn render_card(state: &StudioState) -> (String, String, u32, u32) {
    let lines = state.source.lines().collect::<Vec<_>>();
    let longest = lines.iter().map(|line| line.chars().count()).max().unwrap_or(1) as u32;
    let width = (state.padding * 2 + 48 + longest * (state.font_size * 3 / 5)).clamp(420, 1120);
    let line_height = state.font_size + 11;
    let height = state.padding * 2 + 44 + (lines.len().max(1) as u32 * line_height) + 38;
    let code = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            format!(
                "<div class=\"preview-line\">{}<span>{}</span></div>",
                if state.line_numbers {
                    format!("<span class=\"line-number\">{:02}</span>", index + 1)
                } else {
                    String::new()
                },
                highlight_line(line, &state.language)
            )
        })
        .collect::<String>();
    let html = format!(
        "<article class=\"preview-art rust-rendered\" style=\"background:{};padding:{}px;font-size:{}px\"><header class=\"preview-header\"><span class=\"window-dots\"><i></i><i></i><i></i></span><span>{}</span></header><pre>{}</pre><footer class=\"preview-footer\"><span>{}</span><span>snippet studio</span></footer></article>",
        state.theme,
        state.padding,
        state.font_size,
        escape_html(&state.title),
        code,
        escape_html(&state.language)
    );
    let svg = render_svg(state, width, height, &lines);
    (html, svg, width, height)
}

fn render_svg(state: &StudioState, width: u32, height: u32, lines: &[&str]) -> String {
    let mut text = String::new();
    let top = state.padding + 68;
    let line_height = state.font_size + 11;
    for (index, line) in lines.iter().enumerate() {
        let y = top + index as u32 * line_height;
        if state.line_numbers {
            text.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" class=\"num\">{:02}</text>",
                state.padding,
                y,
                index + 1
            ));
        }
        text.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" class=\"code\">{}</text>",
            state.padding + if state.line_numbers { 38 } else { 0 },
            y,
            escape_html(line)
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\"><rect width=\"100%\" height=\"100%\" rx=\"18\" fill=\"{}\"/><line x1=\"0\" y1=\"55\" x2=\"{width}\" y2=\"55\" stroke=\"#ffffff20\"/><circle cx=\"24\" cy=\"28\" r=\"5\" fill=\"#f48375\"/><circle cx=\"42\" cy=\"28\" r=\"5\" fill=\"#f2bd6f\"/><circle cx=\"60\" cy=\"28\" r=\"5\" fill=\"#87c78b\"/><text x=\"{}\" y=\"34\" class=\"title\">{}</text>{}<style>.code,.num,.title{{font-family:Consolas,monospace}}.code{{font-size:{}px;fill:#f5f2ff}}.num{{font-size:{}px;fill:#988fa8}}.title{{font-size:12px;fill:#aaa4b9}}</style></svg>",
        state.theme,
        state.padding + 82,
        escape_html(&state.title),
        text,
        state.font_size,
        state.font_size - 2
    )
}

pub fn response(input: StudioRequest) -> PreviewResponse {
    let state = normalize_request(input.clone());
    let (card, svg, width, height) = render_card(&state);
    let html = if state.compare {
        let mut alternate = state.clone();
        alternate.title = format!("tutorial · {}", state.title);
        alternate.padding = (state.padding + 16).min(96);
        alternate.theme = "#30294d".into();
        let (second, _, _, _) = render_card(&alternate);
        format!("<div class=\"rust-compare\">{card}{second}</div>")
    } else {
        card
    };
    let (formatted, supported, message) = if input.action == "format" {
        format_source(&state.source, &state.language)
    } else {
        (None, false, String::new())
    };
    let diff_text = formatted
        .as_deref()
        .map(|value| diff(&state.source, value))
        .unwrap_or_default();
    PreviewResponse {
        html,
        svg,
        width,
        height,
        source: state.source,
        formatted,
        diff: diff_text,
        format_supported: supported,
        message,
    }
}
