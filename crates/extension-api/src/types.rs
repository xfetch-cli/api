use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{ExtensionApiError, Result};

pub const PROTOCOL_VERSION: u32 = xfetch_api_common::protocol::JSON_PROTOCOL_VERSION;
pub const EXTENSION_PROTOCOL_VERSION: u32 = PROTOCOL_VERSION;
pub const KIND_CONFIG_PROVIDER: &str = xfetch_api_common::protocol::KIND_CONFIG_PROVIDER;

/// Known extension kinds that xfetch can dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtensionKind {
    ConfigProvider,
}

impl ExtensionKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConfigProvider => KIND_CONFIG_PROVIDER,
        }
    }

    pub fn from_wire(kind: &str) -> Option<Self> {
        match kind {
            KIND_CONFIG_PROVIDER => Some(Self::ConfigProvider),
            _ => None,
        }
    }
}

/// What a config-provider extension should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProviderOperation {
    /// Apply the provider and return a config (the historical behavior).
    #[default]
    Apply,
    /// Describe editable resources without changing the config.
    Describe,
}

/// One editable resource owned by a config-provider extension.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProviderResource {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub path: String,
    #[serde(default = "default_resource_kind")]
    pub kind: String,
    #[serde(default = "default_resource_writable")]
    pub writable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,
}

fn default_resource_kind() -> String {
    "jsonc".to_string()
}

const fn default_resource_writable() -> bool {
    true
}

impl ProviderResource {
    pub fn new(id: impl Into<String>, name: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            path: path.into(),
            kind: default_resource_kind(),
            writable: true,
            metadata: None,
        }
    }
}

/// Request sent to a config-provider extension.
///
/// The extension receives the fully resolved config (after default -> file ->
/// theme merge) and can modify any field. The modified config is returned in
/// the response. `operation = "describe"` asks for editable resources instead.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigProviderRequest {
    pub version: u32,
    pub kind: String,
    #[serde(default)]
    pub config: Value,
    pub args: Option<Value>,
    #[serde(default)]
    pub operation: ProviderOperation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resource: Option<String>,
}

impl ConfigProviderRequest {
    pub fn new(config: Value, args: Option<Value>) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            kind: KIND_CONFIG_PROVIDER.to_string(),
            config,
            args,
            operation: ProviderOperation::Apply,
            resource: None,
        }
    }

    /// Builds a request for a specific operation/resource.
    pub fn with_operation(
        config: Value,
        args: Option<Value>,
        operation: ProviderOperation,
        resource: Option<String>,
    ) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            kind: KIND_CONFIG_PROVIDER.to_string(),
            config,
            args,
            operation,
            resource,
        }
    }

    /// Validates the wire version and kind.
    pub fn validate(&self) -> Result<()> {
        if self.version != PROTOCOL_VERSION {
            return Err(ExtensionApiError::InvalidProtocolVersion {
                expected: PROTOCOL_VERSION,
                found: self.version,
            });
        }

        if self.kind != KIND_CONFIG_PROVIDER {
            return Err(ExtensionApiError::InvalidExtensionKind {
                expected: ExtensionKind::ConfigProvider,
                found: self.kind.clone(),
            });
        }

        Ok(())
    }

    pub fn kind_enum(&self) -> Option<ExtensionKind> {
        ExtensionKind::from_wire(&self.kind)
    }

    pub fn parse_args<T: DeserializeOwned>(&self) -> Result<Option<T>> {
        self.args
            .clone()
            .map(|value| serde_json::from_value(value).map_err(ExtensionApiError::InvalidArgs))
            .transpose()
    }

    pub fn parse_args_or_default<T>(&self) -> Result<T>
    where
        T: DeserializeOwned + Default,
    {
        Ok(self.parse_args()?.unwrap_or_default())
    }
}

/// Response from a config-provider extension.
///
/// `resources` is only populated for `describe`; `config` may be `null` in
/// that case. Old extensions that return only `config` keep working.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigProviderResponse {
    #[serde(default)]
    pub config: Value,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resources: Vec<ProviderResource>,
}

impl ConfigProviderResponse {
    pub fn new(config: Value) -> Self {
        Self {
            config,
            resources: Vec::new(),
        }
    }

    pub fn with_resources(resources: Vec<ProviderResource>) -> Self {
        Self {
            config: Value::Null,
            resources,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_defaults_to_current_protocol_version() {
        let request = ConfigProviderRequest::new(Value::Null, None);

        assert_eq!(request.version, PROTOCOL_VERSION);
        assert_eq!(request.kind, KIND_CONFIG_PROVIDER);
        assert_eq!(request.kind_enum(), Some(ExtensionKind::ConfigProvider));
        assert!(request.validate().is_ok());
    }

    #[test]
    fn describe_requests_and_resources_roundtrip() {
        let request = ConfigProviderRequest::with_operation(
            Value::Null,
            None,
            ProviderOperation::Describe,
            None,
        );
        assert_eq!(request.operation, ProviderOperation::Describe);
        let response = ConfigProviderResponse::with_resources(vec![ProviderResource::new(
            "tree",
            "Tree view",
            "~/.config/xfetch/tree.jsonc",
        )]);
        let encoded = serde_json::to_string(&response).expect("serialize");
        let decoded: ConfigProviderResponse = serde_json::from_str(&encoded).expect("parse");
        assert_eq!(decoded.resources[0].id, "tree");
        assert!(decoded.resources[0].writable);
    }

    #[test]
    fn old_requests_and_responses_still_parse() {
        let request: ConfigProviderRequest = serde_json::from_str(
            r#"{"version":1,"kind":"config_provider","config":{},"args":null}"#,
        )
        .expect("old request");
        assert_eq!(request.operation, ProviderOperation::Apply);
        assert!(request.resource.is_none());
        let response: ConfigProviderResponse =
            serde_json::from_str(r#"{"config":{"layout":"tree"}}"#).expect("old response");
        assert!(response.resources.is_empty());
    }

    #[test]
    fn validation_rejects_wrong_version_and_kind() {
        let mut request = ConfigProviderRequest::new(Value::Null, None);
        request.version = PROTOCOL_VERSION + 1;
        assert!(matches!(
            request.validate(),
            Err(ExtensionApiError::InvalidProtocolVersion { .. })
        ));

        let mut request = ConfigProviderRequest::new(Value::Null, None);
        request.kind = "info_provider".to_string();
        assert!(matches!(
            request.validate(),
            Err(ExtensionApiError::InvalidExtensionKind { .. })
        ));
    }

    #[test]
    fn parses_typed_args() {
        #[derive(Debug, Deserialize, PartialEq, Eq)]
        struct Args {
            name: String,
        }

        let request =
            ConfigProviderRequest::new(Value::Null, Some(serde_json::json!({ "name": "x" })));

        assert_eq!(
            request.parse_args::<Args>().expect("parse args"),
            Some(Args {
                name: "x".to_string()
            })
        );
    }
}
