use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// SQLite in `storage/app` unless `DB_CONNECTION` and `DATABASE_URL` say otherwise.
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database.default = env.get("DB_CONNECTION").unwrap_or_else(|| "sqlite".to_owned());
    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://storage/app/database.sqlite?mode=rwc"),
        )
        .apply_env(env);

    database
}
