use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;
use laravel_holidays::{Calendar, Country, Holiday};
use serde::Serialize;

#[laravel::query]
pub struct CalendarQuery {
    pub country: Option<String>,
    pub year: Option<i16>,
    pub from: Option<Date>,
    pub days: Option<i32>,
}

#[derive(Debug, Serialize)]
struct CountryOption {
    code: &'static str,
    name: &'static str,
}

#[derive(Debug, Serialize)]
struct HolidayRow {
    date: String,
    weekday: String,
    name: &'static str,
    local_name: &'static str,
    kind: String,
}

#[derive(Debug, Serialize)]
struct BusinessDays {
    from: String,
    days: i32,
    result: String,
    working_days_in_between: i64,
}

pub async fn show(Query(query): Query<CalendarQuery>) -> laravel::Result<View> {
    let country: Country = query.country.as_deref().unwrap_or("TR").parse().ok().or_abort(404)?;
    let today = laravel::now().date();
    let year = query.year.unwrap_or(today.year());
    let calendar = Calendar::new(country);

    let (holidays, error) = match calendar.holidays(year) {
        Ok(holidays) => (holidays.iter().map(row).collect(), None),
        Err(error) => (Vec::new(), Some(error.to_string())),
    };

    let from = query.from.unwrap_or(today);
    let days = query.days.unwrap_or(10).clamp(-365, 365);
    let business = match calendar.add_business_days(from, days) {
        Ok(result) => Some(BusinessDays {
            from: from.to_string(),
            days,
            result: result.to_string(),
            working_days_in_between: calendar.business_days_between(from.min(result), from.max(result))?,
        }),
        Err(_) => None,
    };

    let countries: Vec<_> = Country::ALL
        .iter()
        .map(|country| CountryOption {
            code: country.code(),
            name: country.name(),
        })
        .collect();

    Ok(view(
        "calendar",
        data! { countries, country => country.code(), year, holidays, error, business, from => from.to_string(), days },
    ))
}

fn row(holiday: &Holiday) -> HolidayRow {
    HolidayRow {
        date: holiday.date.to_string(),
        weekday: format!("{:?}", holiday.date.weekday()),
        name: holiday.name,
        local_name: holiday.local_name,
        kind: holiday.kind.to_string(),
    }
}
