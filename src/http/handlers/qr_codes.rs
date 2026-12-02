use laravel::prelude::*;
use laravel_qrcode::QrCodeFactory;

use crate::http::handlers::codes::DEFAULT_TEXT;

#[laravel::query]
pub struct QrQuery {
    pub text: Option<String>,
}

pub async fn show(factory: Inject<QrCodeFactory>, Query(query): Query<QrQuery>) -> laravel::Result<Response> {
    Ok(factory.make().svg_response(text(query))?)
}

pub async fn download(factory: Inject<QrCodeFactory>, Query(query): Query<QrQuery>) -> laravel::Result<Response> {
    let response = factory.make().size(600).png_response(text(query))?;

    Ok(response.with_header("content-disposition", "attachment; filename=\"qrcode.png\""))
}

fn text(query: QrQuery) -> String {
    query
        .text
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| DEFAULT_TEXT.to_owned())
}
