use laravel::prelude::*;
use serde_json::{Value, json};

/// The provinces seeded by `turkiye:seed`, for the il dropdown.
pub async fn index() -> laravel::Result<Json<Value>> {
    let provinces = laravel_turkiye::provinces_of_db().await?;

    Ok(Json(json!(
        provinces
            .iter()
            .map(|province| json!({ "id": province.id, "name": province.name }))
            .collect::<Vec<_>>()
    )))
}
