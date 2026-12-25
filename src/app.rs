use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::api_tokens::ApiTokenLifetimes;
use crate::config::product_images::ProductImages;
use crate::config::trusted_proxies::TrustedProxies;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_services(|services| {
            services.singleton(|_| async { Ok(crate::auth::ApiTokenGuard::new()) });
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
        .with_middleware(|middleware, config| {
            let token_lifetimes = config.section::<ApiTokenLifetimes>();
            assert!(
                (1..=crate::config::api_tokens::MAX_TOKEN_TTL_HOURS).contains(&token_lifetimes.customer_ttl_hours)
                    && (1..=crate::config::api_tokens::MAX_TOKEN_TTL_HOURS).contains(&token_lifetimes.admin_ttl_hours),
                "API_TOKEN_TTL_HOURS and ADMIN_TOKEN_TTL_HOURS must be between 1 and 87600"
            );
            config.section::<ProductImages>().validate(
                config.app.env.is_local() || matches!(&config.app.env, laravel::config::app::Environment::Testing),
            );

            let proxies = config.section::<TrustedProxies>().proxies();
            if !proxies.is_empty() {
                middleware
                    .try_trust_proxies(proxies.iter().map(String::as_str))
                    .expect("TRUSTED_PROXIES must contain only IP addresses or CIDR networks");
            }
        })
}

pub fn create() -> Application {
    configure().create()
}
