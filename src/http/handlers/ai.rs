use laravel::prelude::*;
use laravel::view::View;
use laravel_geocoder::{GeocodeQuery, Geocoder, GeocoderConfig};
use laravel_openai::{OpenAI, OpenAIConfig, ResponseRequest};
use serde::Serialize;

/// The model of the demo prompt, the one laravel-openai's README uses.
pub const MODEL: &str = "gpt-5";

#[laravel::input]
#[validate(anyone)]
pub struct Prompt {
    #[validate(required, max_length(2000))]
    pub prompt: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct Place {
    #[validate(required, max_length(200))]
    pub address: String,
}

/// What happened to a demo request, for the result panels.
#[derive(Debug, Default, Serialize)]
pub struct Outcome {
    pub sent: bool,
    pub request: String,
    pub answer: Option<String>,
    pub error: Option<String>,
}

/// One geocoder provider and whether it can be asked.
#[derive(Debug, Serialize)]
pub struct ProviderState {
    pub name: String,
    pub configured: bool,
    pub needs: &'static str,
}

pub async fn create() -> View {
    page(None, None)
}

/// Builds the `POST /responses` request of laravel-openai. It is sent only when `OPENAI_API_KEY` is set.
pub async fn prompt(Valid(input): Valid<Prompt>) -> laravel::Result<View> {
    let body = ResponseRequest::new(MODEL, input.prompt)
        .instructions("Answer in one short paragraph.")
        .max_output_tokens(300);
    let request = serde_json::to_string_pretty(&body)?;

    let outcome = if openai_configured() {
        let openai = laravel::resolve::<OpenAI>().await?;

        match openai.responses().create(&body).await {
            Ok(response) => Outcome {
                sent: true,
                request,
                answer: Some(response.output_text()),
                error: None,
            },
            Err(error) => Outcome {
                sent: false,
                request,
                answer: None,
                error: Some(error.to_string()),
            },
        }
    } else {
        tracing::info!(%request, "demo OpenAI request not sent: OPENAI_API_KEY is empty");

        Outcome {
            request,
            ..Outcome::default()
        }
    };

    Ok(page(Some(outcome), None))
}

/// Geocodes an address with laravel-geocoder through the first provider that has its credentials. Without one, the
/// page shows the query that would be sent.
pub async fn geocode(Valid(input): Valid<Place>) -> laravel::Result<View> {
    let query = GeocodeQuery::new(input.address.clone()).with_limit(3);
    let request = format!("{query:#?}");

    let outcome = match providers().into_iter().find(|provider| provider.configured) {
        Some(provider) => {
            let geocoder = laravel::resolve::<Geocoder>().await?;

            match geocoder.using(&provider.name) {
                Ok(geocoder) => match geocoder.geocode_query(query).await {
                    Ok(results) => Outcome {
                        sent: true,
                        request,
                        answer: Some(
                            results
                                .iter()
                                .map(|address| {
                                    format!(
                                        "{} ({}, {}) via {}",
                                        address.formatted_address.clone().unwrap_or_default(),
                                        address.latitude().unwrap_or_default(),
                                        address.longitude().unwrap_or_default(),
                                        address.provided_by.clone().unwrap_or_default(),
                                    )
                                })
                                .collect::<Vec<_>>()
                                .join("\n"),
                        ),
                        error: None,
                    },
                    Err(error) => Outcome {
                        sent: false,
                        request,
                        answer: None,
                        error: Some(error.to_string()),
                    },
                },
                Err(error) => Outcome {
                    request,
                    error: Some(error.to_string()),
                    ..Outcome::default()
                },
            }
        }
        None => {
            tracing::info!(%request, "demo geocoding request not sent: no provider has credentials");

            Outcome {
                request,
                ..Outcome::default()
            }
        }
    };

    Ok(page(None, Some(outcome)))
}

fn page(openai: Option<Outcome>, geocoded: Option<Outcome>) -> View {
    view(
        "ai",
        data! {
            openai,
            geocoded,
            openai_configured => openai_configured(),
            model => MODEL,
            providers => providers(),
        },
    )
}

/// Whether `OPENAI_API_KEY` is set. Never on the public demo.
fn openai_configured() -> bool {
    if crate::demo::is_public() {
        return false;
    }

    laravel::config()
        .section::<OpenAIConfig>()
        .api_key
        .as_deref()
        .is_some_and(|key| !key.trim().is_empty())
}

/// The providers of `GEOCODER_PROVIDERS`, in order. GeoPlugin locates IP addresses only and is never asked here. On
/// the public demo no provider counts as configured, so nothing is sent.
fn providers() -> Vec<ProviderState> {
    let config = laravel::config();
    let geocoder = config.section::<GeocoderConfig>();
    let public = crate::demo::is_public();
    let set = |value: &Option<String>| !public && value.as_deref().is_some_and(|value| !value.trim().is_empty());

    geocoder
        .provider_names()
        .into_iter()
        .map(|name| {
            let (configured, needs) = match name.as_str() {
                "google_maps" => (set(&geocoder.google_maps_api_key), "GOOGLE_MAPS_API_KEY"),
                "nominatim" => (set(&geocoder.nominatim_user_agent), "NOMINATIM_USER_AGENT"),
                "mapbox" => (set(&geocoder.mapbox_access_token), "MAPBOX_ACCESS_TOKEN"),
                "opencage" => (set(&geocoder.opencage_api_key), "OPENCAGE_API_KEY"),
                "here" => (set(&geocoder.here_api_key), "HERE_API_KEY"),
                "bing_maps" => (set(&geocoder.bing_maps_api_key), "BING_MAPS_API_KEY"),
                _ => (false, "IP addresses only, not used for addresses"),
            };

            ProviderState {
                name,
                configured,
                needs,
            }
        })
        .collect()
}
