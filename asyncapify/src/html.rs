pub fn render(api: &asyncapiv3::spec::AsyncApiSpec, json_url: &str) -> String {
    let value = serde_json::to_value(api).unwrap_or(serde_json::Value::Null);
    let title = value["info"]["title"].as_str().unwrap_or("AsyncAPI");
    let version = value["info"]["version"].as_str().unwrap_or("");
    let description = value["info"]["description"].as_str().unwrap_or("");
    let spec = value["asyncapi"].as_str().unwrap_or("3.0.0");

    let servers = value["servers"]
        .as_object()
        .map(|servers| {
            servers
                .iter()
                .map(|(name, server)| {
                    format!(
                        "<tr><td>{}</td><td><code>{}</code></td><td><span class=\"pill\">{}</span></td><td>{}</td></tr>",
                        escape(name),
                        escape(server["host"].as_str().unwrap_or("")),
                        escape(server["protocol"].as_str().unwrap_or("")),
                        escape(server["description"].as_str().unwrap_or(""))
                    )
                })
                .collect::<String>()
        })
        .unwrap_or_default();

    let channels = value["channels"]
        .as_object()
        .map(|channels| {
            channels
                .iter()
                .map(|(key, channel)| render_channel(key, channel, &value))
                .collect::<String>()
        })
        .unwrap_or_default();

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} AsyncAPI Docs</title>
<style>
:root {{ color-scheme: light; --ink:#172026; --muted:#5c6972; --line:#d8dee4; --panel:#f7f9fb; --accent:#0f766e; --send:#7c3aed; --receive:#0b7285; --warn:#b45309; }}
* {{ box-sizing: border-box; }}
body {{ margin:0; font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; color:var(--ink); background:#ffffff; }}
header {{ padding:40px 32px 28px; border-bottom:1px solid var(--line); background:linear-gradient(180deg,#f7fbfa 0%,#fff 100%); }}
main {{ max-width:1120px; margin:0 auto; padding:28px 24px 48px; }}
.top {{ max-width:1120px; margin:0 auto; }}
h1 {{ margin:0 0 8px; font-size:42px; line-height:1.05; letter-spacing:0; }}
h2 {{ margin:32px 0 12px; font-size:22px; }}
h3 {{ margin:0; font-size:18px; }}
p {{ color:var(--muted); line-height:1.55; }}
a {{ color:var(--accent); text-decoration:none; font-weight:650; }}
table {{ width:100%; border-collapse:collapse; border:1px solid var(--line); border-radius:8px; overflow:hidden; }}
th,td {{ padding:12px 14px; text-align:left; border-bottom:1px solid var(--line); vertical-align:top; }}
th {{ background:var(--panel); font-size:13px; color:var(--muted); }}
code, pre {{ font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; }}
pre {{ overflow:auto; padding:14px; border:1px solid var(--line); border-radius:8px; background:#101820; color:#e8eef2; font-size:13px; }}
.meta {{ display:flex; gap:12px; flex-wrap:wrap; align-items:center; color:var(--muted); }}
.pill {{ display:inline-flex; align-items:center; border:1px solid var(--line); border-radius:999px; padding:3px 9px; font-size:12px; font-weight:700; background:#fff; color:var(--muted); }}
.channel {{ border:1px solid var(--line); border-radius:8px; margin:14px 0; overflow:hidden; }}
.channel-head {{ display:flex; justify-content:space-between; gap:16px; padding:16px; background:var(--panel); border-bottom:1px solid var(--line); }}
.operation {{ padding:16px; border-top:1px solid var(--line); }}
.operation:first-of-type {{ border-top:0; }}
.op-kind {{ color:#fff; border:0; }}
.send {{ background:var(--send); }}
.receive {{ background:var(--receive); }}
.message {{ margin-top:10px; display:grid; grid-template-columns:minmax(180px,240px) 1fr; gap:16px; }}
.message-meta strong {{ display:block; margin-bottom:6px; }}
.schema {{ border:1px solid var(--line); border-radius:8px; overflow:hidden; }}
.schema-head {{ display:flex; align-items:center; justify-content:space-between; gap:12px; padding:10px 12px; background:var(--panel); border-bottom:1px solid var(--line); }}
.schema-title {{ font-weight:750; }}
.schema-body {{ padding:10px 12px; }}
.schema-table {{ width:100%; border:0; border-radius:0; }}
.schema-table th,.schema-table td {{ padding:9px 10px; border-bottom:1px solid var(--line); font-size:13px; }}
.schema-table th {{ background:#fff; }}
.field-name {{ font-weight:700; }}
.required {{ color:var(--warn); font-size:12px; font-weight:750; }}
.optional {{ color:var(--muted); font-size:12px; }}
.field-desc {{ color:var(--muted); margin-top:3px; }}
.nested {{ margin:8px 0 2px 14px; border-left:2px solid var(--line); padding-left:10px; }}
.raw-schema {{ margin-top:12px; }}
.raw-schema summary {{ cursor:pointer; color:var(--accent); font-weight:700; margin-bottom:8px; }}
@media (max-width: 720px) {{ header {{ padding:28px 18px 20px; }} main {{ padding:20px 16px 36px; }} h1 {{ font-size:32px; }} .channel-head,.message {{ display:block; }} }}
</style>
</head>
<body>
<header><div class="top">
<div class="meta"><span class="pill">AsyncAPI {spec}</span><span class="pill">version {version}</span><a href="{json_url}">Raw JSON</a></div>
<h1>{title}</h1>
<p>{description}</p>
</div></header>
<main>
<section><h2>Servers</h2><table><thead><tr><th>Name</th><th>Host</th><th>Protocol</th><th>Description</th></tr></thead><tbody>{servers}</tbody></table></section>
<section><h2>Channels</h2>{channels}</section>
</main>
</body>
</html>"#,
        title = escape(title),
        version = escape(version),
        spec = escape(spec),
        description = escape(description),
        json_url = escape(json_url),
        servers = servers,
        channels = channels,
    )
}

fn render_channel(key: &str, channel: &serde_json::Value, api: &serde_json::Value) -> String {
    let address = channel["address"].as_str().unwrap_or(key);
    let operations = api["operations"]
        .as_object()
        .map(|operations| {
            operations
                .iter()
                .filter(|(_, operation)| {
                    operation["channel"]["$ref"]
                        .as_str()
                        .is_some_and(|reference| reference == format!("#/channels/{key}"))
                })
                .map(|(operation_id, operation)| render_operation(operation_id, operation, channel))
                .collect::<String>()
        })
        .unwrap_or_default();

    format!(
        "<article class=\"channel\"><div class=\"channel-head\"><h3><code>{}</code></h3><span class=\"pill\">{}</span></div>{}</article>",
        escape(address),
        escape(key),
        operations
    )
}

fn render_operation(
    operation_id: &str,
    operation: &serde_json::Value,
    channel: &serde_json::Value,
) -> String {
    let action = operation["action"].as_str().unwrap_or("send");
    let summary = operation["summary"].as_str().unwrap_or(operation_id);
    let description = operation["description"].as_str().unwrap_or("");
    let message_ref = operation["messages"]
        .as_array()
        .and_then(|messages| messages.first())
        .and_then(|message| message["$ref"].as_str())
        .unwrap_or("");
    let message_key = message_ref.rsplit('/').next().unwrap_or("");
    let message = &channel["messages"][message_key];
    let content_type = message["contentType"]
        .as_str()
        .unwrap_or("application/json");
    let schema = render_schema(&message["payload"]);
    let payload =
        serde_json::to_string_pretty(&message["payload"]).unwrap_or_else(|_| "null".to_owned());

    format!(
        "<div class=\"operation\"><span class=\"pill op-kind {action}\">{action}</span><h3>{summary}</h3><p>{description}</p><div class=\"message\"><div class=\"message-meta\"><strong>{message_key}</strong><p>{content_type}</p></div><div>{schema}<details class=\"raw-schema\"><summary>Raw payload schema</summary><pre>{payload}</pre></details></div></div></div>",
        action = escape(action),
        summary = escape(summary),
        description = escape(description),
        message_key = escape(message_key),
        content_type = escape(content_type),
        schema = schema,
        payload = escape(&payload)
    )
}

fn render_schema(schema: &serde_json::Value) -> String {
    let kind = schema_type(schema);
    let title = schema["title"].as_str().unwrap_or("Payload");

    format!(
        "<section class=\"schema\"><div class=\"schema-head\"><span class=\"schema-title\">{}</span><span class=\"pill\">{}</span></div><div class=\"schema-body\">{}</div></section>",
        escape(title),
        escape(&kind),
        render_schema_body(schema)
    )
}

fn render_schema_body(schema: &serde_json::Value) -> String {
    match schema_type(schema).as_str() {
        "object" => render_object_schema(schema),
        "array" => {
            let item = &schema["items"];
            format!(
                "<p>Array of <strong>{}</strong></p>{}",
                escape(&schema_type(item)),
                render_nested_schema(item)
            )
        }
        scalar => format!(
            "<p>Value type: <strong>{}</strong>{}</p>",
            escape(scalar),
            format_text(schema)
        ),
    }
}

fn render_object_schema(schema: &serde_json::Value) -> String {
    let Some(properties) = schema["properties"].as_object() else {
        return "<p>No object properties documented.</p>".to_owned();
    };
    let required = schema["required"]
        .as_array()
        .map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let rows = properties
        .iter()
        .map(|(name, property)| {
            let is_required = required.contains(&name.as_str());
            let required_label = if is_required {
                "<span class=\"required\">required</span>"
            } else {
                "<span class=\"optional\">optional</span>"
            };
            let nested = if matches!(schema_type(property).as_str(), "object" | "array") {
                render_nested_schema(property)
            } else {
                String::new()
            };

            format!(
                "<tr><td><span class=\"field-name\">{}</span><div>{}</div></td><td><code>{}</code>{}</td><td>{}{}</td></tr>",
                escape(name),
                required_label,
                escape(&schema_type(property)),
                format_format(property),
                format_description(property),
                nested
            )
        })
        .collect::<String>();

    format!(
        "<table class=\"schema-table\"><thead><tr><th>Field</th><th>Type</th><th>Details</th></tr></thead><tbody>{}</tbody></table>",
        rows
    )
}

fn render_nested_schema(schema: &serde_json::Value) -> String {
    format!("<div class=\"nested\">{}</div>", render_schema_body(schema))
}

fn schema_type(schema: &serde_json::Value) -> String {
    if let Some(types) = schema["type"].as_array() {
        return types
            .iter()
            .filter_map(|value| value.as_str())
            .collect::<Vec<_>>()
            .join(" | ");
    }

    schema["type"]
        .as_str()
        .or_else(|| {
            if schema.get("properties").is_some() {
                Some("object")
            } else if schema.get("items").is_some() {
                Some("array")
            } else {
                None
            }
        })
        .unwrap_or("any")
        .to_owned()
}

fn format_format(schema: &serde_json::Value) -> String {
    schema["format"]
        .as_str()
        .map(|format| format!(" <span class=\"pill\">{}</span>", escape(format)))
        .unwrap_or_default()
}

fn format_description(schema: &serde_json::Value) -> String {
    schema["description"]
        .as_str()
        .map(|description| format!("<div class=\"field-desc\">{}</div>", escape(description)))
        .unwrap_or_default()
}

fn format_text(schema: &serde_json::Value) -> String {
    let mut parts = Vec::new();
    if let Some(format) = schema["format"].as_str() {
        parts.push(format!("format <code>{}</code>", escape(format)));
    }
    if schema["nullable"].as_bool().unwrap_or(false) {
        parts.push("nullable".to_owned());
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" ({})", parts.join(", "))
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
