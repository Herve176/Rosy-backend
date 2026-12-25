use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct TrustedProxies {
    #[env("TRUSTED_PROXIES")]
    value: Option<String>,
}

impl TrustedProxies {
    pub fn proxies(&self) -> Vec<String> {
        self.value
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|proxy| !proxy.is_empty())
            .map(str::to_owned)
            .collect()
    }
}
