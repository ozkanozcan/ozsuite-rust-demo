use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel::view::{Html, View};
use laravel_trend::{Trend, TrendValue};
use serde::Serialize;

use crate::models::Post;

/// One bar of a chart, already laid out in SVG units.
#[derive(Debug, Serialize)]
pub struct Bar {
    pub label: String,
    pub value: f64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

const CHART_WIDTH: f64 = 720.0;
const CHART_HEIGHT: f64 = 180.0;

/// Posts per month over the last six months and per day over the last 30 days, counted by laravel-trend.
pub async fn show() -> laravel::Result<View> {
    let now = Timestamp::now();

    let monthly = Trend::model(Post::query())
        .between(now.checked_sub((183 * 24).hours())?, now)
        .per_month()
        .count()
        .await
        .map_err(|error| laravel::Error::new(500, error))?;
    let daily = Trend::model(Post::query())
        .between(now.checked_sub((30 * 24).hours())?, now)
        .per_day()
        .count()
        .await
        .map_err(|error| laravel::Error::new(500, error))?;

    let total: f64 = monthly.iter().map(|value| value.aggregate).sum();
    let monthly_chart = chart("Posts per month", &monthly);
    let daily_chart = chart("Posts per day", &daily);

    let monthly = rows(&monthly);
    let daily = rows(&daily);

    Ok(view("insights", data! { monthly, daily, total })
        .with_html("monthly_chart", Html::raw(monthly_chart))
        .with_html("daily_chart", Html::raw(daily_chart)))
}

/// A period and its count, for the tables under the charts.
#[derive(Debug, Serialize)]
pub struct Row {
    pub date: String,
    pub count: f64,
}

fn rows(values: &[TrendValue]) -> Vec<Row> {
    values
        .iter()
        .map(|value| Row {
            date: value.date.clone(),
            count: value.aggregate,
        })
        .collect()
}

/// A bar chart as inline SVG, with no script and no external asset.
pub fn chart(title: &str, values: &[TrendValue]) -> String {
    let bars = bars(values);
    let mut svg = format!(
        r#"<svg viewBox="0 0 {CHART_WIDTH} {}" role="img" aria-label="{title}"><title>{title}</title>"#,
        CHART_HEIGHT + 40.0
    );
    let label_every = (bars.len() / 12).max(1);

    for (index, bar) in bars.iter().enumerate() {
        svg.push_str(&format!(
            r#"<rect class="bar" x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}"><title>{}: {}</title></rect>"#,
            bar.x, bar.y, bar.width, bar.height, bar.label, bar.value
        ));
        if bar.value > 0.0 && bars.len() <= 12 {
            svg.push_str(&format!(
                r#"<text class="value" x="{:.1}" y="{:.1}" text-anchor="middle">{}</text>"#,
                bar.x + bar.width / 2.0,
                bar.y - 4.0,
                bar.value
            ));
        }
        if index % label_every == 0 {
            svg.push_str(&format!(
                r#"<text class="axis" x="{:.1}" y="{:.1}" text-anchor="middle">{}</text>"#,
                bar.x + bar.width / 2.0,
                CHART_HEIGHT + 20.0,
                bar.label
            ));
        }
    }

    svg.push_str("</svg>");
    svg
}

/// Lays the values out as bars that fill the chart's width, the tallest one the chart's height.
pub fn bars(values: &[TrendValue]) -> Vec<Bar> {
    let max = values.iter().map(|value| value.aggregate).fold(1.0_f64, f64::max);
    #[allow(clippy::cast_precision_loss, reason = "a chart has a few dozen bars at most")]
    let slot = CHART_WIDTH / values.len().max(1) as f64;

    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let height = value.aggregate / max * (CHART_HEIGHT - 16.0);
            #[allow(clippy::cast_precision_loss, reason = "a chart has a few dozen bars at most")]
            let x = index as f64 * slot + slot * 0.15;

            Bar {
                label: value.date.clone(),
                value: value.aggregate,
                x,
                y: CHART_HEIGHT - height,
                width: slot * 0.7,
                height,
            }
        })
        .collect()
}
