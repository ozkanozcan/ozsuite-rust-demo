use laravel::prelude::*;
use laravel_barcode::{BarcodeFactory, Symbology};

use crate::http::handlers::codes::{CodesQuery, DEFAULT_CODE};

pub async fn show(factory: Inject<BarcodeFactory>, Query(query): Query<CodesQuery>) -> laravel::Result<Response> {
    let (symbology, code) = parse(query)?;

    // Invalid data is the visitor's mistake, not a server error...
    factory.make_for(symbology).svg_response(code).ok().or_abort(422)
}

pub async fn download(factory: Inject<BarcodeFactory>, Query(query): Query<CodesQuery>) -> laravel::Result<Response> {
    let (symbology, code) = parse(query)?;
    let response = factory.make_for(symbology).png_response(code).ok().or_abort(422)?;

    Ok(response.with_header("content-disposition", "attachment; filename=\"barcode.png\""))
}

fn parse(query: CodesQuery) -> laravel::Result<(Symbology, String)> {
    let symbology = query
        .symbology
        .as_deref()
        .unwrap_or("EAN13")
        .parse::<Symbology>()
        .ok()
        .or_abort(422)?;
    let code = query
        .code
        .filter(|code| !code.is_empty())
        .unwrap_or_else(|| DEFAULT_CODE.to_owned());

    Ok((symbology, code))
}
