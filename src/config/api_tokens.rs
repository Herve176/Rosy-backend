use laravel::config::Section;

pub const MAX_TOKEN_TTL_HOURS: u32 = 87_600;

#[derive(Debug, Clone, Section)]
pub struct ApiTokenLifetimes {
    #[env("API_TOKEN_TTL_HOURS", default = 168)]
    pub customer_ttl_hours: u32,

    #[env("ADMIN_TOKEN_TTL_HOURS", default = 8)]
    pub admin_ttl_hours: u32,
}
