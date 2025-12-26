use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    pub enabled: bool,

    /// 监听地址（0.0.0.0 表示所有网卡）
    #[serde(default = "default_host")]
    pub host: String,

    pub port: u16,
    pub api_key: String,
    pub auto_start: bool,

    #[serde(default)]
    pub anthropic_mapping: HashMap<String, String>,

    #[serde(default)]
    pub openai_mapping: HashMap<String, String>,

    #[serde(default)]
    pub custom_mapping: HashMap<String, String>,

    #[serde(default = "default_request_timeout")]
    pub request_timeout: u64,

    #[serde(default)]
    pub upstream_proxy: UpstreamProxyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpstreamProxyConfig {
    pub enabled: bool,
    pub url: String,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            host: default_host(),
            port: 8045,
            api_key: format!("sk-{}", uuid::Uuid::new_v4().simple()),
            auto_start: false,
            anthropic_mapping: HashMap::new(),
            openai_mapping: HashMap::new(),
            custom_mapping: HashMap::new(),
            request_timeout: default_request_timeout(),
            upstream_proxy: UpstreamProxyConfig::default(),
        }
    }
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_request_timeout() -> u64 {
    120
}
