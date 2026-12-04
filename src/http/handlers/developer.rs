use laravel::db;
use laravel::prelude::*;
use laravel::view::View;
use laravel_migration_generator::{GeneratorOptions, IntrospectOptions};
use laravel_seed_generator::{ReadOptions, SeederOptions, generate_table};
use serde::Serialize;

/// The tables the page generates code for.
pub const TABLES: &[&str] = &["users", "posts"];

/// One generated file.
#[derive(Debug, Serialize)]
pub struct GeneratedFile {
    pub path: String,
    pub contents: String,
}

/// The output of laravel-migration-generator (`migrate:generate`) and laravel-seed-generator (`iseed`) for the demo's
/// own database, shown instead of written to disk.
pub async fn show() -> laravel::Result<View> {
    let connection = db::default_connection()?;
    let introspect = IntrospectOptions {
        tables: Some(TABLES.iter().map(|table| (*table).to_owned()).collect()),
        ..IntrospectOptions::default()
    };
    let generation = laravel_migration_generator::generate(&connection, &introspect, GeneratorOptions::now())
        .await
        .map_err(|error| laravel::Error::new(500, error))?;

    let migrations: Vec<GeneratedFile> = generation
        .files
        .into_iter()
        .map(|file| GeneratedFile {
            path: format!("database/migrations/{}", file.filename),
            contents: file.contents,
        })
        .collect();
    let notes: Vec<String> = generation
        .notes
        .into_iter()
        .map(|note| format!("{}: {}", note.object, note.message))
        .collect();

    let mut seeders = Vec::new();
    for table in TABLES {
        let mut read = ReadOptions::default();
        read.max = Some(3);
        read.order_by = Some("id".to_owned());
        if *table == "users" {
            read.exclude = vec!["google2fa_secret".to_owned()];
        }

        let seeder = generate_table(table, &read, &SeederOptions::default())
            .await
            .map_err(|error| laravel::Error::new(500, error))?;

        seeders.push(GeneratedFile {
            path: format!("database/seeders/{}.rs", seeder.name),
            contents: seeder.source,
        });
    }

    Ok(view("developer", data! { migrations, notes, seeders }))
}
