use std::net::IpAddr;

use laravel::prelude::*;
use laravel::validation::ValidationError;
use laravel::view::View;
use laravel_mollie::{Amount, CreatePayment, MollieClient, MollieSection};
use laravel_paypal_rest::{CreateOrderRequest, Money as PayPalMoney, PayPalClient, PayPalSection, PurchaseUnitRequest};
use laravel_paytr::{Basket, MerchantOid, Money, PaymentRequest, PaytrClient, PaytrConfig, Settings};
use serde::Serialize;

/// The payment providers the page offers, in the order of the select box.
pub const PROVIDERS: &[&str] = &["paytr", "mollie", "paypal"];

/// The address sent as the customer's IP when the visitor's own is not public (a developer machine): PayTR refuses
/// loopback and private addresses. It is from TEST-NET-2, reserved for documentation.
pub const DOCUMENTATION_IP: &str = "198.51.100.7";

/// Placeholder PayTR credentials that only sign the preview. Nothing signed with them is ever sent.
const PREVIEW_MERCHANT_ID: &str = "100000";
const PREVIEW_MERCHANT_KEY: &str = "preview-merchant-key";
const PREVIEW_MERCHANT_SALT: &str = "preview-merchant-salt";

#[laravel::input]
#[validate(anyone)]
pub struct Checkout {
    #[validate(required, one_of(["paytr", "mollie", "paypal"]))]
    pub provider: String,
    #[validate(required, regex(r"^\d{1,6}(\.\d{1,2})?$"))]
    pub amount: String,
    #[validate(required, max_length(100))]
    pub description: String,
    #[validate(required, email, max_length(100))]
    pub email: String,
}

/// What happened to the demo payment, for the result panel.
#[derive(Debug, Serialize)]
pub struct Outcome {
    pub provider: String,
    pub sent: bool,
    pub payload: String,
    pub checkout_url: Option<String>,
    pub error: Option<String>,
}

pub async fn create() -> View {
    page(None)
}

/// Builds the real request of the chosen provider for a demo order. It is sent only when the provider's credentials
/// are set; otherwise the page shows the payload and nothing leaves the server.
pub async fn store(request: Request) -> laravel::Result<Response> {
    let input = match request.validate::<Checkout>().await {
        Ok(input) => input,
        Err(ValidationError::Invalid(errors)) => {
            return Ok(page(None)
                .with_errors(errors)
                .with_input(&request)
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .into_response());
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    };
    let order = format!("OZDEMO{}", laravel::time::Timestamp::now().as_second());
    let customer_ip = customer_ip(request.ip());

    let outcome = match input.provider.as_str() {
        "paytr" => paytr(&input, &order, customer_ip).await,
        "mollie" => mollie(&input, &order).await,
        _ => paypal(&input, &order).await,
    };
    let outcome = outcome.unwrap_or_else(|error| Outcome {
        provider: input.provider.clone(),
        sent: false,
        payload: String::new(),
        checkout_url: None,
        error: Some(error.to_string()),
    });

    if !outcome.sent && outcome.error.is_none() {
        tracing::info!(provider = %outcome.provider, payload = %outcome.payload, "demo payment not sent: no credentials");
    }

    Ok(page(Some(outcome)).into_response())
}

fn page(payment: Option<Outcome>) -> View {
    let providers: Vec<_> = PROVIDERS
        .iter()
        .map(|provider| (*provider, is_configured(provider)))
        .collect();

    view("payments", data! { providers, payment })
}

/// Whether the credentials of a provider are set, so a real request can go out. Never on the public demo.
pub fn is_configured(provider: &str) -> bool {
    if crate::demo::is_public() {
        return false;
    }

    let config = laravel::config();

    match provider {
        "paytr" => config
            .section::<PaytrConfig>()
            .settings()
            .is_ok_and(|settings| settings.is_configured()),
        "mollie" => !config.section::<MollieSection>().key.trim().is_empty(),
        "paypal" => {
            let paypal = config.section::<PayPalSection>();
            if paypal.mode == "sandbox" {
                !paypal.sandbox_client_id.is_empty() && !paypal.sandbox_client_secret.is_empty()
            } else {
                !paypal.live_client_id.is_empty() && !paypal.live_client_secret.is_empty()
            }
        }
        _ => false,
    }
}

fn customer_ip(ip: IpAddr) -> IpAddr {
    let local = match ip {
        IpAddr::V4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified(),
        IpAddr::V6(ip) => ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local() || ip.is_unicast_link_local(),
    };

    if local {
        DOCUMENTATION_IP.parse().unwrap_or(ip)
    } else {
        ip
    }
}

/// PayTR: the signed get-token form. Without credentials it is signed with placeholder ones, to show its shape.
async fn paytr(input: &Checkout, order: &str, customer_ip: IpAddr) -> laravel::Result<Outcome> {
    let total = Money::parse(&input.amount).map_err(invalid)?;
    let payment = PaymentRequest::new(
        MerchantOid::new(order).map_err(invalid)?,
        input.email.clone(),
        customer_ip,
        total,
        Basket::new().item(input.description.clone(), total, 1),
    )
    .customer("Ada Yılmaz", "Atatürk Cd. 1, İstanbul", "05555555555")
    .ok_url(laravel::url::to("/payments?result=ok"))
    .fail_url(laravel::url::to("/payments?result=fail"));

    if !is_configured("paytr") {
        let preview = PaytrClient::new(Settings::new(
            PREVIEW_MERCHANT_ID,
            PREVIEW_MERCHANT_KEY,
            PREVIEW_MERCHANT_SALT,
        ))
        .map_err(invalid)?;
        let form = preview.token_form(&payment).map_err(invalid)?;

        return Ok(Outcome {
            provider: "paytr".to_owned(),
            sent: false,
            payload: form_json(&form)?,
            checkout_url: None,
            error: None,
        });
    }

    let client = laravel::resolve::<PaytrClient>().await?;
    let payload = form_json(&client.token_form(&payment).map_err(invalid)?)?;

    Ok(match client.get_token(&payment).await {
        Ok(token) => Outcome {
            provider: "paytr".to_owned(),
            sent: true,
            payload,
            checkout_url: Some(token.payment_url()),
            error: None,
        },
        Err(error) => Outcome {
            provider: "paytr".to_owned(),
            sent: false,
            payload,
            checkout_url: None,
            error: Some(error.to_string()),
        },
    })
}

/// Mollie: the body of `POST /v2/payments`.
async fn mollie(input: &Checkout, order: &str) -> laravel::Result<Outcome> {
    let body = CreatePayment::new(
        Amount::new("EUR", input.amount.clone()),
        input.description.clone(),
        laravel::url::to("/payments?result=ok"),
    )
    .metadata(serde_json::json!({ "order": order }));
    let payload = serde_json::to_string_pretty(&body)?;

    if !is_configured("mollie") {
        return Ok(Outcome {
            provider: "mollie".to_owned(),
            sent: false,
            payload,
            checkout_url: None,
            error: None,
        });
    }

    let mollie = laravel::resolve::<MollieClient>().await?;

    Ok(match mollie.create_payment(&body).await {
        Ok(payment) => Outcome {
            provider: "mollie".to_owned(),
            sent: true,
            payload,
            checkout_url: payment.checkout_url().map(str::to_owned),
            error: None,
        },
        Err(error) => Outcome {
            provider: "mollie".to_owned(),
            sent: false,
            payload,
            checkout_url: None,
            error: Some(error.to_string()),
        },
    })
}

/// PayPal: the body of `POST /v2/checkout/orders`.
async fn paypal(input: &Checkout, order: &str) -> laravel::Result<Outcome> {
    let body = CreateOrderRequest::capture().purchase_unit(
        PurchaseUnitRequest::new(PayPalMoney::parse(&input.amount, "EUR").map_err(invalid)?)
            .reference_id(order)
            .description(input.description.clone()),
    );
    let payload = serde_json::to_string_pretty(&body)?;

    if !is_configured("paypal") {
        return Ok(Outcome {
            provider: "paypal".to_owned(),
            sent: false,
            payload,
            checkout_url: None,
            error: None,
        });
    }

    let paypal = laravel::resolve::<PayPalClient>().await?;

    Ok(match paypal.create_order(&body).await {
        Ok(created) => Outcome {
            provider: "paypal".to_owned(),
            sent: true,
            payload,
            checkout_url: created.approve_link().map(str::to_owned),
            error: None,
        },
        Err(error) => Outcome {
            provider: "paypal".to_owned(),
            sent: false,
            payload,
            checkout_url: None,
            error: Some(error.to_string()),
        },
    })
}

fn form_json(form: &[(&'static str, String)]) -> serde_json::Result<String> {
    let map: serde_json::Map<String, serde_json::Value> = form
        .iter()
        .map(|(key, value)| ((*key).to_owned(), serde_json::Value::String(value.clone())))
        .collect();

    serde_json::to_string_pretty(&map)
}

fn invalid(error: impl std::fmt::Display) -> laravel::Error {
    laravel::Error::new(422, std::io::Error::other(error.to_string()))
}
