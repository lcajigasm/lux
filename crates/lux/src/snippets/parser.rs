//! Parsers for Sublime Text snippets (`.sublime-snippet` XML format) and JSON snippets.

use serde::Deserialize;
use serde_json::Value;

/// A parsed snippet definition ready for registry indexing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawSnippet {
    pub name: String,
    pub trigger: String,
    pub content: String,
    pub scope: Option<String>,
    pub description: Option<String>,
}

/// Parses a Sublime Text `.sublime-snippet` XML format file.
pub fn parse_sublime_snippet(input: &str, default_name: &str) -> Option<RawSnippet> {
    let content = extract_cdata_or_text(input, "content")?;
    let trigger = extract_tag_text(input, "tabTrigger").unwrap_or_default();
    let scope = extract_tag_text(input, "scope");
    let description = extract_tag_text(input, "description");

    if trigger.is_empty() && description.is_none() {
        return None;
    }

    Some(RawSnippet {
        name: description
            .clone()
            .unwrap_or_else(|| default_name.to_string()),
        trigger,
        content,
        scope,
        description,
    })
}

fn extract_tag_text(xml: &str, tag: &str) -> Option<String> {
    let open_tag = format!("<{tag}>");
    let close_tag = format!("</{tag}>");
    let start_idx = xml.find(&open_tag)? + open_tag.len();
    let end_idx = xml[start_idx..].find(&close_tag)? + start_idx;
    let text = xml[start_idx..end_idx].trim();
    if text.is_empty() {
        None
    } else {
        Some(unescape_xml(text))
    }
}

fn extract_cdata_or_text(xml: &str, tag: &str) -> Option<String> {
    let open_tag = format!("<{tag}>");
    let close_tag = format!("</{tag}>");
    let start_idx = xml.find(&open_tag)? + open_tag.len();
    let end_idx = xml[start_idx..].find(&close_tag)? + start_idx;
    let section = &xml[start_idx..end_idx];

    let cdata_start = "<![CDATA[";
    let cdata_end = "]]>";
    if let (Some(cs), Some(ce)) = (section.find(cdata_start), section.rfind(cdata_end))
        && cs < ce
    {
        let inner = &section[cs + cdata_start.len()..ce];
        let raw = inner.strip_prefix('\n').unwrap_or(inner);
        let raw = raw.strip_suffix('\n').unwrap_or(raw);
        return Some(raw.to_string());
    }

    let trimmed = section.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(unescape_xml(trimmed))
    }
}

fn unescape_xml(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SnippetBody {
    Single(String),
    Multi(Vec<String>),
}

#[derive(Deserialize)]
struct JsonSnippetEntry {
    #[serde(alias = "tabTrigger", alias = "prefix")]
    trigger: Option<SnippetBody>,
    #[serde(alias = "content", alias = "body")]
    body: Option<SnippetBody>,
    scope: Option<String>,
    description: Option<String>,
}

/// Parse an entire JSONC file before publishing any entries. VS Code
/// accepts arrays for both the trigger and multiline snippet body.
pub fn parse_json_snippets(input: &str, file_name: &str) -> Result<Vec<RawSnippet>, String> {
    let root = lux_config::layering::jsonc::parse(input).map_err(|e| e.to_string())?;
    let entries: Vec<(String, Value)> = match root {
        Value::Array(values) => values
            .into_iter()
            .enumerate()
            .map(|(i, v)| (format!("{file_name} #{i}"), v))
            .collect(),
        Value::Object(map)
            if !map
                .get("body")
                .or_else(|| map.get("content"))
                .is_some_and(|body| body.is_string() || body.is_array()) =>
        {
            map.into_iter().collect()
        }
        single => vec![(file_name.to_owned(), single)],
    };
    let mut results = Vec::new();
    let mut expanded_bytes = 0usize;
    for (name, value) in entries {
        let entry: JsonSnippetEntry =
            serde_json::from_value(value).map_err(|e| format!("{name}: {e}"))?;
        let body = match entry.body.ok_or_else(|| format!("{name}: missing body"))? {
            SnippetBody::Single(text) => text,
            SnippetBody::Multi(lines) => lines.join("\n"),
        };
        let triggers = match entry.trigger {
            Some(SnippetBody::Single(trigger)) => vec![trigger],
            Some(SnippetBody::Multi(triggers)) if !triggers.is_empty() => triggers,
            _ => vec![String::new()],
        };
        let per_trigger = name.len()
            + body.len()
            + entry.scope.as_deref().map_or(0, str::len)
            + 2 * entry.description.as_deref().map_or(0, str::len);
        expanded_bytes = expanded_bytes.saturating_add(per_trigger.saturating_mul(triggers.len()));
        if expanded_bytes > 16 << 20 {
            return Err(format!("{name}: expanded snippet registry exceeds 16 MiB"));
        }
        for trigger in triggers {
            results.push(RawSnippet {
                name: entry.description.clone().unwrap_or_else(|| name.clone()),
                trigger,
                content: body.clone(),
                scope: entry.scope.clone(),
                description: entry.description.clone(),
            });
        }
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_sublime_snippet_with_cdata() {
        let xml = r#"<snippet>
    <content><![CDATA[
fn ${1:name}($2) {
	$0
}
]]></content>
    <tabTrigger>fn</tabTrigger>
    <scope>source.rust</scope>
    <description>Function definition</description>
</snippet>"#;

        let snippet = parse_sublime_snippet(xml, "fn").unwrap();
        assert_eq!(snippet.trigger, "fn");
        assert_eq!(snippet.content, "fn ${1:name}($2) {\n\t$0\n}");
        assert_eq!(snippet.scope.as_deref(), Some("source.rust"));
        assert_eq!(snippet.description.as_deref(), Some("Function definition"));
    }

    #[test]
    fn parse_json_dictionary_snippets() {
        let json = r#"{
            "Print to console": {
                "prefix": "clg",
                "body": [
                    "console.log($1);",
                    "$0"
                ],
                "description": "Log output to console",
                "scope": "source.js, source.ts"
            }
        }"#;

        let snippets = parse_json_snippets(json, "test.json").unwrap();
        assert_eq!(snippets.len(), 1);
        let s = &snippets[0];
        assert_eq!(s.trigger, "clg");
        assert_eq!(s.content, "console.log($1);\n$0");
        assert_eq!(s.scope.as_deref(), Some("source.js, source.ts"));
        assert_eq!(s.description.as_deref(), Some("Log output to console"));
    }

    #[test]
    fn parse_json_array_snippets() {
        let json = r#"[
            {
                "tabTrigger": "lorem",
                "content": "Lorem ipsum dolor sit amet",
                "description": "Lorem ipsum text"
            }
        ]"#;

        let snippets = parse_json_snippets(json, "lorem.json").unwrap();
        assert_eq!(snippets.len(), 1);
        assert_eq!(snippets[0].trigger, "lorem");
        assert_eq!(snippets[0].content, "Lorem ipsum dolor sit amet");
        assert!(snippets[0].scope.is_none());
    }
}
