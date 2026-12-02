use laravel::prelude::*;
use serde_json::{Value, json};

/// The districts of a seeded province, for the ilçe dropdown.
pub async fn index(Params(province): Params<u8>) -> laravel::Result<Json<Value>> {
    let districts = laravel_turkiye::districts_of_province(province).await?;

    if districts.is_empty() {
        laravel::abort!(404);
    }

    Ok(Json(json!(
        districts
            .iter()
            .map(|district| json!({ "id": district.id, "name": district.name }))
            .collect::<Vec<_>>()
    )))
}
