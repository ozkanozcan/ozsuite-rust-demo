use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::{Html, View};
use laravel_barcode::{BarcodeFactory, Symbology};
use laravel_uuid::Uuid;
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

/// The UUID versions the generator offers.
pub const UUID_VERSIONS: [u8; 7] = [1, 3, 4, 5, 6, 7, 8];

/// The namespaces of name-based UUIDs (versions 3 and 5).
pub const UUID_NAMESPACES: [&str; 4] = ["DNS", "URL", "OID", "X500"];

pub const DEFAULT_UUID_NAME: &str = "example.com";

#[laravel::query]
pub struct CodesQuery {
    pub text: Option<String>,
    pub code: Option<String>,
    #[serde(rename = "type")]
    pub symbology: Option<String>,
    pub uuid_version: Option<u8>,
    pub uuid_name: Option<String>,
    pub uuid_namespace: Option<String>,
    pub inspect: Option<String>,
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

    let uuid_version = query.uuid_version.unwrap_or(7);
    let uuid_name = query
        .uuid_name
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| DEFAULT_UUID_NAME.to_owned());
    let uuid_namespace = query
        .uuid_namespace
        .filter(|namespace| UUID_NAMESPACES.contains(&namespace.as_str()))
        .unwrap_or_else(|| "DNS".to_owned());
    let (generated, generate_error) = match generate_uuid(uuid_version, &uuid_name, &uuid_namespace) {
        Ok(uuid) => (Some(uuid.string()), None),
        Err(error) => (None, Some(error)),
    };

    let inspect = query.inspect.unwrap_or_default();
    let (inspected, inspect_error) = match inspect.trim() {
        "" => (None, None),
        input => match inspect_uuid(input) {
            Ok(inspection) => (Some(inspection), None),
            Err(error) => (None, Some(error)),
        },
    };

    view(
        "codes",
        data! {
            text,
            code,
            symbology,
            symbologies,
            barcode_error,
            uuid_version,
            uuid_versions => UUID_VERSIONS,
            uuid_name,
            uuid_namespace,
            uuid_namespaces => UUID_NAMESPACES,
            generated,
            generate_error,
            inspect,
            inspected,
            inspect_error,
        },
    )
    .with_html("barcode", Html::raw(barcode.unwrap_or_default()))
}

fn render_barcode(factory: &BarcodeFactory, symbology: &str, code: &str) -> laravel_barcode::Result<String> {
    let symbology: Symbology = symbology.parse()?;

    factory.make_for(symbology).svg(code)
}

/// Generates a UUID of `version`. Versions 3 and 5 hash `name` inside the named namespace.
fn generate_uuid(version: u8, name: &str, namespace: &str) -> Result<Uuid, String> {
    let namespace = match namespace {
        "URL" => Uuid::NS_URL,
        "OID" => Uuid::NS_OID,
        "X500" => Uuid::NS_X500,
        _ => Uuid::NS_DNS,
    };

    match version {
        1 => Ok(Uuid::v1()),
        3 => Uuid::v3(name, &namespace).map_err(|error| error.to_string()),
        4 => Ok(Uuid::v4()),
        5 => Uuid::v5(name, &namespace).map_err(|error| error.to_string()),
        6 => Ok(Uuid::v6()),
        7 => Ok(Uuid::v7()),
        8 => Ok(Uuid::v8()),
        _ => Err("The version must be 1, 3, 4, 5, 6, 7 or 8.".to_owned()),
    }
}

/// What the page shows about a UUID typed into the inspect form.
#[derive(Debug, Serialize)]
struct Inspection {
    string: String,
    version: u8,
    variant: u8,
    variant_name: &'static str,
    /// The creation time of versions 1, 6 and 7, as UTC.
    time: Option<String>,
    hex: String,
    urn: String,
    nil: bool,
}

fn inspect_uuid(input: &str) -> Result<Inspection, String> {
    let text = input.strip_prefix("urn:uuid:").unwrap_or(input);
    if !Uuid::validate(text) {
        return Err(format!(
            "\"{input}\" is not a UUID. Use the 8-4-4-4-12 form, for example 017f22e2-79b0-7cc3-98c4-dc0c0c07398f."
        ));
    }
    let uuid = Uuid::parse(text).map_err(|error| error.to_string())?;

    Ok(Inspection {
        string: uuid.string(),
        version: uuid.version(),
        variant: uuid.variant(),
        variant_name: match uuid.variant() {
            0 => "NCS",
            1 => "RFC 9562",
            2 => "Microsoft",
            _ => "reserved",
        },
        time: uuid
            .time()
            .and_then(|seconds| Timestamp::from_millisecond((seconds * 1000.0).round() as i64).ok())
            .map(|timestamp| timestamp.to_string()),
        hex: uuid.hex(),
        urn: uuid.urn(),
        nil: uuid.is_nil(),
    })
}
