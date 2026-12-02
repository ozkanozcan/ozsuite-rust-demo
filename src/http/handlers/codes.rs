use laravel::prelude::*;
use laravel::view::{Html, View};
use laravel_barcode::{BarcodeFactory, Symbology};
use serde::Serialize;

pub const DEFAULT_TEXT: &str = "https://github.com/ozkanozcan/laravel-rust-packages";
pub const DEFAULT_CODE: &str = "4006381333931";

/// The barcode types offered in the form, with an example value each.
pub const SYMBOLOGIES: &[(&str, &str)] = &[
    ("EAN13", "4006381333931"),
    ("EAN8", "96385074"),
    ("UPCA", "036000291452"),
    ("C128", "OZSUITE-0042"),
    ("C39", "OZSUITE 42"),
    ("C93", "OZSUITE-93"),
    ("I25", "12345678"),
    ("CODABAR", "A40156B"),
];

#[laravel::query]
pub struct CodesQuery {
    pub text: Option<String>,
    pub code: Option<String>,
    #[serde(rename = "type")]
    pub symbology: Option<String>,
}

#[derive(Debug, Serialize)]
struct SymbologyOption {
    name: &'static str,
    example: &'static str,
}

pub async fn show(factory: Inject<BarcodeFactory>, Query(query): Query<CodesQuery>) -> View {
    let text = query
        .text
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| DEFAULT_TEXT.to_owned());
    let code = query
        .code
        .filter(|code| !code.is_empty())
        .unwrap_or_else(|| DEFAULT_CODE.to_owned());
    let symbology = query.symbology.unwrap_or_else(|| "EAN13".to_owned());

    let (barcode, barcode_error) = match render_barcode(&factory, &symbology, &code) {
        Ok(svg) => (Some(svg), None),
        Err(error) => (None, Some(error.to_string())),
    };

    let symbologies: Vec<_> = SYMBOLOGIES
        .iter()
        .map(|(name, example)| SymbologyOption { name, example })
        .collect();

    view("codes", data! { text, code, symbology, symbologies, barcode_error })
        .with_html("barcode", Html::raw(barcode.unwrap_or_default()))
}

fn render_barcode(factory: &BarcodeFactory, symbology: &str, code: &str) -> laravel_barcode::Result<String> {
    let symbology: Symbology = symbology.parse()?;

    factory.make_for(symbology).svg(code)
}
