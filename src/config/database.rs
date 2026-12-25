use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    if env.get::<String>("APP_ENV").as_deref() == Some("testing") {
        let mut database = Database {
            default: "sqlite".to_owned(),
            ..Database::default()
        };
        let mut connection = ConnectionConfig::new("sqlite::memory:");
        connection.max_connections = 1;
        database.add_connection("sqlite", connection);
        return database;
    }

    let mut database = Database::from_env(env);
    database
        .add_connection(
            "mysql",
            ConnectionConfig::new("mysql://rosy_app:choose-a-strong-password@localhost/laravelrosy"),
        )
        .apply_env(env);

    database
}
