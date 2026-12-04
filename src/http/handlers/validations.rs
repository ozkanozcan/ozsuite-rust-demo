use laravel::prelude::*;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidatesRequest, ValidationError, ValidationRule};
use laravel::view::View;
use laravel_captcha::{Captcha, CaptchaImage};
use laravel_iban::{Bic, BicCode, Iban, IbanNumber};
use laravel_national_ids::Kind;
use laravel_purifier::Purifier;
use laravel_vat::{VatNumber, VatNumberRule};
use serde::Serialize;

use crate::demo;

#[laravel::input]
pub struct Playground {
    #[validate(max_length(64), Iban::new())]
    pub iban: Option<String>,
    #[validate(max_length(16), Bic)]
    pub bic: Option<String>,
    #[validate(max_length(32), VatNumberRule::checksum())]
    pub vat_number: Option<String>,
    #[serde(default)]
    pub vies: bool,
    #[validate(required, max_length(32), NationalIdKind)]
    pub id_kind: String,
    #[validate(max_length(32), NationalIdOfKind)]
    pub national_id: Option<String>,
    #[validate(max_length(20000))]
    pub html: Option<String>,
    /// Checked by laravel-captcha's `Captcha` rule, see [`ValidatesRequest::rules`].
    #[serde(rename = "cf-turnstile-response")]
    pub captcha: Option<String>,
}

/// The answer to the image captcha of laravel-captcha 0.3 (the `mews/captcha` counterpart). The answer is kept in
/// the visitor's session as a salted digest and can be tried once.
#[laravel::input]
#[validate(anyone)]
pub struct ImageCaptchaAnswer {
    #[validate(required, max_length(32), CaptchaImage::new())]
    pub image_captcha: String,
}

impl ValidatesRequest for Playground {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    /// The Turnstile token goes to Cloudflare's siteverify, and a ticked "vies" box adds the online VIES check. The
    /// public demo sends neither: it only requires the widget's token and skips VIES.
    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        if demo::is_public() {
            return Ok(rules.field(CAPTCHA_FIELD, [Rule::custom(demo::WidgetToken)]));
        }

        let rules = rules.field(CAPTCHA_FIELD, [Rule::custom(Captcha::new())]);
        if !self.vies {
            return Ok(rules);
        }

        Ok(rules.field("vat_number", [Rule::custom(VatNumberRule::online())]))
    }
}

/// The field of the Turnstile widget's token.
pub const CAPTCHA_FIELD: &str = "cf-turnstile-response";

/// Accepts the code of a national identifier kind, such as `tr_tckn`.
pub struct NationalIdKind;

impl ValidationRule for NationalIdKind {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()).map(str::parse::<Kind>) {
            Some(Ok(_)) => Ok(()),
            _ => Err(field.reject("Choose a supported identifier kind.")),
        }
    }
}

/// Checks a national identifier against the kind chosen in the `id_kind` field.
pub struct NationalIdOfKind;

impl ValidationRule for NationalIdOfKind {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };
        let Some(Ok(kind)) = field
            .get("id_kind")
            .and_then(|kind| kind.as_str())
            .map(str::parse::<Kind>)
        else {
            return Ok(());
        };

        match kind.validate(value) {
            Ok(_) => Ok(()),
            Err(error) => Err(field.reject(format!("The :attribute is not a valid {}: {error}.", kind.label()))),
        }
    }
}

/// One identifier kind for the select box.
#[derive(Debug, Serialize)]
struct KindOption {
    code: &'static str,
    label: String,
}

/// The checked values, ready to display.
#[derive(Debug, Default, Serialize)]
pub struct Results {
    pub iban: Option<IbanResult>,
    pub bic: Option<String>,
    pub vat_number: Option<String>,
    pub vies_checked: bool,
    pub national_id: Option<String>,
    pub html_before: Option<String>,
    pub html_after: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct IbanResult {
    pub printed: String,
    pub electronic: String,
    pub country: String,
    pub bank: Option<String>,
    pub sepa: bool,
}

pub async fn create() -> View {
    view(
        "validation",
        data! { kinds => kinds(), turnstile_test => is_turnstile_test_key() },
    )
}

pub async fn store(purifier: Inject<Purifier>, request: Request) -> laravel::Result<Response> {
    let input = match request.validate::<Playground>().await {
        Ok(input) => input,
        Err(ValidationError::Invalid(errors)) => {
            return Ok(view(
                "validation",
                data! { kinds => kinds(), turnstile_test => is_turnstile_test_key() },
            )
            .with_errors(errors)
            .with_input(&request)
            .with_status(StatusCode::UNPROCESSABLE_ENTITY)
            .into_response());
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    };

    let results = check(&input, &purifier)?;

    Ok(view(
        "validation",
        data! { kinds => kinds(), turnstile_test => is_turnstile_test_key(), results },
    )
    .into_response())
}

/// Checks the image captcha. A wrong answer comes back as a field error and burns the image.
pub async fn image_captcha(Valid(_answer): Valid<ImageCaptchaAnswer>) -> Redirect {
    Redirect::to("/validation#image-captcha").with("status", "The image captcha was solved.")
}

fn check(input: &Playground, purifier: &Purifier) -> laravel::Result<Results> {
    let iban = match input.iban.as_deref() {
        Some(value) => {
            let iban: IbanNumber = value.parse()?;

            Some(IbanResult {
                printed: iban.print().to_string(),
                electronic: iban.electronic().to_owned(),
                country: iban.country_code().to_owned(),
                bank: iban.bank_identifier().map(str::to_owned),
                sepa: iban.is_sepa(),
            })
        }
        None => None,
    };

    let bic = input
        .bic
        .as_deref()
        .map(BicCode::parse)
        .transpose()?
        .map(|bic| bic.bic11());
    let vat_number = input
        .vat_number
        .as_deref()
        .map(VatNumber::parse)
        .transpose()?
        .map(|number| number.to_string());
    let kind: Kind = input.id_kind.parse()?;
    let national_id = input
        .national_id
        .as_deref()
        .map(|value| kind.validate(value))
        .transpose()?
        .map(|id| id.masked());

    Ok(Results {
        iban,
        bic,
        vat_number,
        vies_checked: input.vies && !demo::is_public() && input.vat_number.is_some(),
        national_id,
        html_before: input.html.clone(),
        html_after: input.html.as_deref().map(|html| purifier.clean(html)),
    })
}

fn kinds() -> Vec<KindOption> {
    Kind::ALL
        .iter()
        .map(|kind| KindOption {
            code: kind.code(),
            label: format!("{} {}", kind.country(), kind.label()),
        })
        .collect()
}

/// Cloudflare's documented test site key that always passes, see the README.
fn is_turnstile_test_key() -> bool {
    laravel::config()
        .section::<laravel_captcha::CaptchaConfig>()
        .site_key
        .starts_with("1x0000")
}
