//! Shared layer protocol types and IO helpers for xfetch layers.
//!
//! A layer is a standalone executable that can do two things:
//!
//! - provide one or more top-level CLI commands (`xfetch <layer> ...`);
//! - hook the fetch pipeline when the user enables it in the `layers` config
//!   list (`pre_fetch` and `post_render` operations).
//!
//! The core writes one JSON [`LayerRequest`] to stdin and reads one JSON
//! [`LayerResponse`] from stdout. Native layers also receive the command
//! arguments as process arguments; wasm layers receive only the JSON request.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::{Read, Write};

pub use xfetch_api_common::with_timeout;

/// Current JSON layer protocol version.
pub const LAYER_PROTOCOL_VERSION: u32 = 1;

/// Request kind used by layers.
pub const KIND_LAYER: &str = "layer";

/// What the core is asking the layer to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LayerOperation {
    /// Run a top-level command: `xfetch <layer> [argv...]`.
    #[default]
    Command,
    /// Return [`LayerDescription`] metadata.
    Describe,
    /// Transform the resolved config before probes and rendering.
    PreFetch,
    /// Transform the rendered content lines before effects and printing.
    PostRender,
}

impl LayerOperation {
    /// Stable wire label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Command => "command",
            Self::Describe => "describe",
            Self::PreFetch => "pre_fetch",
            Self::PostRender => "post_render",
        }
    }
}

/// Addon metadata supplied by the core for describe requests.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AdminInfo {
    pub name: String,
    pub version: String,
    pub description: String,
}

/// One command advertised by a layer.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LayerCommand {
    pub name: String,
    pub description: String,
    pub usage: String,
}

/// Metadata returned for a `describe` request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerDescription {
    pub name: String,
    pub version: String,
    pub kind: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub usage: String,
    #[serde(default)]
    pub commands: Vec<LayerCommand>,
    #[serde(default)]
    pub hooks: Vec<String>,
    #[serde(default)]
    pub options: Vec<String>,
}

impl LayerDescription {
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            kind: KIND_LAYER.to_string(),
            description: description.into(),
            usage: String::new(),
            commands: Vec::new(),
            hooks: Vec::new(),
            options: Vec::new(),
        }
    }
}

/// One layer invocation sent by the core.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerRequest {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub operation: LayerOperation,
    #[serde(default)]
    pub command: String,
    /// Positional command arguments (`command` operation only).
    #[serde(default)]
    pub argv: Vec<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Free-form hook configuration (`pre_fetch`/`post_render`).
    #[serde(default)]
    pub args: Option<Value>,
    /// Resolved config (`pre_fetch` only).
    #[serde(default)]
    pub config: Option<Value>,
    /// Rendered content lines (`post_render` only).
    #[serde(default)]
    pub lines: Option<Vec<String>>,
    #[serde(default)]
    pub admin: Option<AdminInfo>,
}

impl LayerRequest {
    /// Builds a command request.
    pub fn command(
        layer: impl Into<String>,
        command: impl Into<String>,
        argv: Vec<String>,
    ) -> Self {
        Self {
            version: LAYER_PROTOCOL_VERSION,
            kind: KIND_LAYER.to_string(),
            layer: layer.into(),
            operation: LayerOperation::Command,
            command: command.into(),
            argv,
            cwd: None,
            env: BTreeMap::new(),
            args: None,
            config: None,
            lines: None,
            admin: None,
        }
    }

    /// Builds a hook request.
    pub fn hook(
        layer: impl Into<String>,
        operation: LayerOperation,
        args: Option<Value>,
        config: Option<Value>,
        lines: Option<Vec<String>>,
    ) -> Self {
        Self {
            version: LAYER_PROTOCOL_VERSION,
            kind: KIND_LAYER.to_string(),
            layer: layer.into(),
            operation,
            command: String::new(),
            argv: Vec::new(),
            cwd: None,
            env: BTreeMap::new(),
            args,
            config,
            lines,
            admin: None,
        }
    }

    /// Builds a describe request. `command` defaults to the layer name so the
    /// automatic description includes a usage line.
    pub fn describe(layer: impl Into<String>, admin: Option<AdminInfo>) -> Self {
        let layer = layer.into();
        Self {
            version: LAYER_PROTOCOL_VERSION,
            kind: KIND_LAYER.to_string(),
            layer: layer.clone(),
            operation: LayerOperation::Describe,
            command: layer,
            argv: Vec::new(),
            cwd: None,
            env: BTreeMap::new(),
            args: None,
            config: None,
            lines: None,
            admin,
        }
    }

    pub fn is_current(&self) -> bool {
        self.version == LAYER_PROTOCOL_VERSION && self.kind == KIND_LAYER
    }
}

/// The response returned by a layer for every operation.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LayerResponse {
    #[serde(default)]
    pub exit_code: i32,
    #[serde(default)]
    pub stdout: String,
    #[serde(default)]
    pub stderr: String,
    /// Ask the core to render `stdout` through the configured layout and logo.
    #[serde(default)]
    pub render: bool,
    /// Replacement resolved config (`pre_fetch` only).
    #[serde(default)]
    pub config: Option<Value>,
    /// Replacement content lines (`post_render` only).
    #[serde(default)]
    pub lines: Option<Vec<String>>,
}

impl LayerResponse {
    /// Builds a plain text response.
    pub fn text(stdout: impl Into<String>) -> Self {
        Self {
            stdout: stdout.into(),
            ..Self::default()
        }
    }

    /// Builds a config replacement response.
    pub fn config(config: Value) -> Self {
        Self {
            config: Some(config),
            ..Self::default()
        }
    }

    /// Builds a line replacement response.
    pub fn lines(lines: Vec<String>) -> Self {
        Self {
            lines: Some(lines),
            ..Self::default()
        }
    }
}

fn default_version() -> u32 {
    LAYER_PROTOCOL_VERSION
}

fn default_kind() -> String {
    KIND_LAYER.to_string()
}

/// Parses one layer request from a string.
pub fn parse_layer_request(input: &str) -> Result<LayerRequest, String> {
    let request: LayerRequest =
        serde_json::from_str(input).map_err(|err| format!("invalid layer request: {err}"))?;
    if !request.is_current() {
        return Err(format!(
            "unsupported layer request version/kind: {}/{}",
            request.version, request.kind
        ));
    }
    Ok(request)
}

/// Builds a description from a request without writing to stdout.
pub fn description_from_request(request: &LayerRequest) -> LayerDescription {
    let admin = request.admin.as_ref();
    let fallback_name = if !request.command.is_empty() {
        request.command.as_str()
    } else {
        request.layer.as_str()
    };
    let mut description = LayerDescription::new(
        admin
            .filter(|admin| !admin.name.is_empty())
            .map(|admin| admin.name.clone())
            .unwrap_or_else(|| fallback_name.to_string()),
        admin.map(|admin| admin.version.clone()).unwrap_or_default(),
        admin
            .map(|admin| admin.description.clone())
            .unwrap_or_default(),
    );
    description.usage = fallback_name.to_string();
    if !fallback_name.is_empty() {
        description.commands.push(LayerCommand {
            name: fallback_name.to_string(),
            description: description.description.clone(),
            usage: fallback_name.to_string(),
        });
    }
    description
}

/// Reads one layer request from stdin.
///
/// `describe` requests are answered automatically from the `admin` metadata;
/// layers that need richer metadata should use [`parse_layer_request`]
/// instead. This mirrors the command addon helper.
pub fn read_layer_request() -> Result<LayerRequest, String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|err| format!("failed to read layer request: {err}"))?;
    let request = parse_layer_request(&input)?;
    if request.operation == LayerOperation::Describe {
        let description = description_from_request(&request);
        write_layer_description(&description)?;
        std::process::exit(0);
    }
    Ok(request)
}

/// Reads the request and returns its command arguments, or an empty list when
/// stdin is empty.
pub fn read_layer_argv_or_default() -> Result<Vec<String>, String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|err| format!("failed to read layer request: {err}"))?;
    if input.trim().is_empty() {
        return Ok(Vec::new());
    }
    Ok(parse_layer_request(&input)?.argv)
}

/// Writes plain text to stdout. The caller is responsible for newlines.
pub fn write_layer_text(text: &str) -> Result<(), String> {
    let mut stdout = std::io::stdout();
    stdout
        .write_all(text.as_bytes())
        .map_err(|err| format!("failed to write layer output: {err}"))?;
    stdout
        .flush()
        .map_err(|err| format!("failed to flush layer output: {err}"))
}

/// Formats one line per item with a trailing newline.
pub fn format_lines(lines: &[String]) -> String {
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    text
}

/// Writes one line per item, terminated by a newline.
pub fn write_layer_lines(lines: &[String]) -> Result<(), String> {
    write_layer_text(&format_lines(lines))
}

/// Writes one response as one JSON object.
pub fn write_layer_response(response: &LayerResponse) -> Result<(), String> {
    let body = serde_json::to_vec(response).map_err(|err| format!("serialize: {err}"))?;
    let mut stdout = std::io::stdout();
    stdout
        .write_all(&body)
        .map_err(|err| format!("failed to write layer response: {err}"))?;
    stdout.flush().map_err(|err| format!("flush: {err}"))
}

/// Writes one description as one JSON object.
pub fn write_layer_description(description: &LayerDescription) -> Result<(), String> {
    let body = serde_json::to_vec(description).map_err(|err| format!("serialize: {err}"))?;
    let mut stdout = std::io::stdout();
    stdout
        .write_all(&body)
        .map_err(|err| format!("failed to write layer description: {err}"))?;
    stdout.flush().map_err(|err| format!("flush: {err}"))
}

/// Answers a `describe` request using the layer's Cargo metadata.
#[macro_export]
macro_rules! describe_if_requested {
    ($request:expr, $usage:expr) => {
        if $request.operation == $crate::LayerOperation::Describe {
            let mut description = $crate::LayerDescription::new(
                env!("CARGO_PKG_NAME"),
                env!("CARGO_PKG_VERSION"),
                env!("CARGO_PKG_DESCRIPTION"),
            );
            description.usage = $usage.to_string();
            description.commands.push($crate::LayerCommand {
                name: $request.command.clone(),
                description: env!("CARGO_PKG_DESCRIPTION").to_string(),
                usage: $usage.to_string(),
            });
            if let Err(err) = $crate::write_layer_description(&description) {
                eprintln!("{}", err);
                std::process::exit(1);
            }
            return;
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_command_request() {
        let request = parse_layer_request(
            r#"{"version":1,"kind":"layer","layer":"demo","operation":"command","command":"demo","argv":["hello"]}"#,
        )
        .expect("request");
        assert_eq!(request.layer, "demo");
        assert_eq!(request.operation, LayerOperation::Command);
        assert_eq!(request.argv, vec!["hello"]);
    }

    #[test]
    fn parses_hook_operations() {
        let request = parse_layer_request(
            r#"{"version":1,"kind":"layer","layer":"demo","operation":"pre_fetch","config":{"layout":"minimal"}}"#,
        )
        .expect("request");
        assert_eq!(request.operation, LayerOperation::PreFetch);
        assert_eq!(request.config.unwrap()["layout"], "minimal");
    }

    #[test]
    fn rejects_unknown_kinds_and_versions() {
        let error = parse_layer_request(r#"{"version":1,"kind":"effect"}"#).unwrap_err();
        assert!(error.contains("unsupported"));
        let error = parse_layer_request(r#"{"version":2,"kind":"layer"}"#).unwrap_err();
        assert!(error.contains("unsupported"));
    }

    #[test]
    fn old_requests_default_to_command() {
        let request =
            parse_layer_request(r#"{"version":1,"kind":"layer","layer":"demo"}"#).unwrap();
        assert_eq!(request.operation, LayerOperation::Command);
        assert!(request.argv.is_empty());
        assert!(request.args.is_none());
        assert!(request.config.is_none());
        assert!(request.lines.is_none());
        assert!(request.admin.is_none());
    }

    #[test]
    fn description_falls_back_to_the_layer_name() {
        let request = LayerRequest::describe("demo", None);
        let description = description_from_request(&request);
        assert_eq!(description.name, "demo");
        assert_eq!(description.usage, "demo");
        assert_eq!(description.commands[0].name, "demo");
    }

    #[test]
    fn description_uses_admin_metadata() {
        let mut request = LayerRequest::command("demo", "demo", vec![]);
        request.admin = Some(AdminInfo {
            name: "demo".to_string(),
            version: "0.1.0".to_string(),
            description: "Demo layer".to_string(),
        });
        let description = description_from_request(&request);
        assert_eq!(description.name, "demo");
        assert_eq!(description.version, "0.1.0");
        assert_eq!(description.kind, "layer");
        assert_eq!(description.description, "Demo layer");
        assert_eq!(description.commands.len(), 1);
        assert_eq!(description.commands[0].name, "demo");
    }

    #[test]
    fn formats_lines_with_a_trailing_newline() {
        assert_eq!(
            format_lines(&["repo: x".to_string(), "author: y".to_string()]),
            "repo: x\nauthor: y\n"
        );
        assert_eq!(format_lines(&[]), "");
    }

    #[test]
    fn response_constructors_match_the_wire_shape() {
        let text = LayerResponse::text("hello");
        assert_eq!(text.stdout, "hello");
        assert_eq!(text.exit_code, 0);
        assert!(!text.render);
        assert!(text.config.is_none());
        assert!(text.lines.is_none());

        let lines = LayerResponse::lines(vec!["a".to_string()]);
        assert_eq!(lines.lines, Some(vec!["a".to_string()]));

        let config = LayerResponse::config(serde_json::json!({"layout": "minimal"}));
        assert_eq!(config.config.unwrap()["layout"], "minimal");
    }
}
