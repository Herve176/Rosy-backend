use laravel::config;
use laravel::config::Env;
use laravel::config::cors::{Allowed, Cors};
use laravel::time::ToSpan;
use url::Url;

#[config::section]
fn cors(env: &Env) -> Cors {
    let local_environment = matches!(env.get::<String>("APP_ENV").as_deref(), Some("local" | "testing"));
    let origins = match env.get::<String>("CORS_ALLOWED_ORIGINS") {
        Some(value) => value
            .split(',')
            .map(str::trim)
            .map(|origin| validate_origin(origin, local_environment))
            .collect(),
        None if local_environment => vec!["http://localhost:4200".to_owned(), "http://localhost:4201".to_owned()],
        None => Vec::new(),
    };

    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::only(origins),
        origin_patterns: Vec::new(),
        headers: Allowed::only(["accept", "content-type", "authorization", "x-requested-with"]),
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: false,
    }
}

fn validate_origin(origin: &str, local_environment: bool) -> String {
    let parsed = Url::parse(origin).unwrap_or_else(|_| panic!("invalid CORS_ALLOWED_ORIGINS entry: {origin}"));
    let host = parsed
        .host_str()
        .unwrap_or_else(|| panic!("invalid CORS_ALLOWED_ORIGINS entry: {origin}"));
    let is_local = matches!(host, "localhost" | "127.0.0.1" | "::1");

    assert!(
        parsed.username().is_empty()
            && parsed.password().is_none()
            && parsed.path() == "/"
            && parsed.query().is_none()
            && parsed.fragment().is_none()
            && parsed.origin().ascii_serialization() != "null",
        "CORS_ALLOWED_ORIGINS entries must be origins without paths, credentials, queries, or fragments: {origin}"
    );
    assert!(
        parsed.scheme() == "https" || (local_environment && is_local && parsed.scheme() == "http"),
        "CORS_ALLOWED_ORIGINS entries must use HTTPS except for local development origins: {origin}"
    );

    parsed.origin().ascii_serialization()
}
