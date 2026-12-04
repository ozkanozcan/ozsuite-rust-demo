use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use laravel::view::View;
use laravel_postcodes::PostalCode;
use laravel_turkiye::{DistrictOfProvince, TurkishPostalCode};
use laravel_world::WorldService;
use serde::Serialize;

#[laravel::input]
pub struct StoreAddress {
    #[validate(required, min_length(2), max_length(3))]
    pub country: String,
    #[validate(max_length(100))]
    pub state: Option<String>,
    #[validate(max_length(100))]
    pub city: Option<String>,
    #[validate(max_length(100))]
    pub province: Option<String>,
    #[validate(max_length(100))]
    pub district: Option<String>,
    #[validate(required, max_length(20), PostalCode::from_field("country"))]
    pub postal_code: String,
}

impl ValidatesRequest for StoreAddress {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        if !self.country.eq_ignore_ascii_case("TR") {
            return Ok(rules);
        }

        Ok(rules
            .field("province", [Rule::required()])
            .field(
                "district",
                [Rule::required(), Rule::custom(DistrictOfProvince::new("province"))],
            )
            .field(
                "postal_code",
                [Rule::custom(TurkishPostalCode::in_province("province"))],
            ))
    }
}

/// What the visitor submitted, with names resolved from the packages' data.
#[derive(Debug, Serialize)]
pub struct SavedAddress {
    pub country: String,
    pub region: Option<String>,
    pub locality: Option<String>,
    pub postal_code: String,
}

pub async fn create(world: Inject<WorldService>) -> View {
    view("address", data! { countries => world.countries(None, None) })
}

pub async fn store(world: Inject<WorldService>, Valid(input): Valid<StoreAddress>) -> laravel::Result<View> {
    let saved = resolve(&input)?;

    Ok(view(
        "address",
        data! { countries => world.countries(None, None), saved },
    ))
}

fn resolve(input: &StoreAddress) -> laravel::Result<SavedAddress> {
    let country = laravel_world::country(&input.country).or_abort(422)?;
    let postal_code = laravel_postcodes::format(&input.country, &input.postal_code)?;

    if country.alpha2 == "TR" {
        let province = input.province.as_deref().and_then(laravel_turkiye::find_province);
        let district = province
            .zip(input.district.as_deref())
            .and_then(|(province, district)| laravel_turkiye::find_district(province.id, district));

        return Ok(SavedAddress {
            country: country.name_in("en").to_owned(),
            region: province.map(|province| province.name.clone()),
            locality: district.map(|district| district.name.clone()),
            postal_code,
        });
    }

    let state = input.state.as_deref().and_then(|code| {
        laravel_world::states(&country.alpha2)
            .iter()
            .find(|state| state.code == code)
    });

    Ok(SavedAddress {
        country: country.name_in("en").to_owned(),
        region: state.map(|state| state.name.clone()),
        locality: input.city.clone(),
        postal_code,
    })
}
