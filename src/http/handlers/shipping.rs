use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;
use laravel_turkiye_kargo::{
    Address, Carrier, KargoService, Parcel, ShipmentEventRecord, ShipmentRecord, ShipmentRequest, TrackingNumber,
    detect, tracking_url,
};
use rust_decimal::Decimal;
use serde::Serialize;

use crate::demo;
use crate::shipping::{DemoCarriers, next_step};

pub const DEFAULT_NUMBER: &str = "1Z999AA10123456784";

#[laravel::query]
pub struct TrackQuery {
    pub number: Option<String>,
}

/// A tracking number checked by the crate's validation rule, optionally for one carrier.
#[laravel::input]
#[validate(anyone)]
pub struct NewShipment {
    #[validate(
        required,
        one_of([
                "yurtici",
                "aras",
                "mng",
                "ptt",
                "surat",
                "ups_tr",
                "hepsijet",
                "kolaygelsin",
                "sendeo",
                "trendyol_express"
        ])
    )]
    pub carrier: String,
    #[validate(required, max_length(100))]
    pub recipient: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct NumberCheck {
    #[validate(required, max_length(64), TrackingNumber::with_carrier_field("carrier"))]
    pub number: String,
    #[validate(max_length(32))]
    pub carrier: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CarrierRow {
    pub code: &'static str,
    pub name: &'static str,
    pub website: &'static str,
    pub link: Option<String>,
    pub prefill: bool,
}

#[derive(Debug, Serialize)]
pub struct CandidateRow {
    pub name: &'static str,
    pub confidence: u8,
    pub link: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShipmentRow {
    pub id: i64,
    pub carrier: String,
    pub tracking_number: String,
    pub reference: String,
    pub recipient: String,
    pub status: String,
    pub status_tr: String,
    pub is_final: bool,
    pub link: Option<String>,
    pub events: Vec<EventRow>,
}

#[derive(Debug, Serialize)]
pub struct EventRow {
    pub at: String,
    pub status: String,
    pub raw: String,
    pub location: String,
}

/// The carriers of laravel-turkiye-kargo with their public tracking links, carrier detection for a number, and demo
/// shipments tracked through the service with fake drivers.
pub async fn show(Query(query): Query<TrackQuery>) -> laravel::Result<View> {
    page(query.number.as_deref(), false).await
}

/// Checks a tracking number with the crate's `TrackingNumber` rule (any carrier, or the chosen one).
pub async fn check(Valid(input): Valid<NumberCheck>) -> laravel::Result<View> {
    page(Some(&input.number), true).await
}

/// Creates a demo shipment. The request a real carrier driver would get is built and validated; the fake carrier
/// then reports it as created.
pub async fn store(carriers: Inject<DemoCarriers>, Valid(input): Valid<NewShipment>) -> laravel::Result<Redirect> {
    let carrier = carrier(&input.carrier)?;
    let request = ShipmentRequest::new(
        Address::new("OzSuite demo shop", "İstanbul", "Kadıköy", "Moda Cad. 1"),
        Address::new(input.recipient.clone(), "Ankara", "Çankaya", "Atatürk Blv. 2"),
        vec![Parcel::desi(Decimal::new(25, 1))],
    )
    .reference("DEMO");
    request.validate().map_err(|error| laravel::Error::new(422, error))?;

    let mut shipment = create!(ShipmentRecord {
        carrier: carrier.code(),
        reference: "DEMO",
        recipient_name: input.recipient,
        recipient_province: "Ankara",
        recipient_district: "Çankaya",
    })
    .await?;
    let number = format!("OZ{:010}", shipment.id);
    update!(shipment {
        tracking_number: number.clone(),
        reference: format!("DEMO-{}", shipment.id)
    })
    .await?;

    let created = next_created();
    carriers.report(carrier, &number, &[], created);
    track(&mut shipment).await?;

    if demo::is_public() {
        demo::prune_shipments().await?;
    }

    Ok(Redirect::to("/shipping#shipments").with("status", format!("Shipment {number} created.")))
}

/// Lets the fake carrier scan the parcel once more, then asks the service to track it: the new event is stored
/// and the status moves on.
pub async fn advance(carriers: Inject<DemoCarriers>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let Some(mut shipment) = ShipmentRecord::find(id).await? else {
        return Err(laravel::abort(404));
    };
    let (Some(carrier), Some(number)) = (shipment.carrier_kind(), shipment.tracking_number.clone()) else {
        return Err(laravel::abort(404).context("The shipment has no tracking number."));
    };

    if let Some(next) = next_step(shipment.status_kind()) {
        let known = events_of(shipment.id).await?;
        carriers.report(carrier, &number, &known, next);
        track(&mut shipment).await?;
    }

    Ok(Redirect::to("/shipping#shipments").with("status", format!("Shipment {number} tracked.")))
}

async fn track(shipment: &mut ShipmentRecord) -> laravel::Result<()> {
    let kargo = laravel::resolve::<KargoService>().await?;
    kargo.track(shipment).await?;

    Ok(())
}

fn next_created() -> laravel_turkiye_kargo::TrackingEvent {
    laravel_turkiye_kargo::TrackingEvent::new(laravel_turkiye_kargo::ShipmentStatus::Created, "Gönderi oluşturuldu")
        .description("Created")
        .location("Kadıköy")
        .at(laravel::time::Timestamp::now())
}

fn carrier(code: &str) -> laravel::Result<Carrier> {
    Carrier::ALL
        .into_iter()
        .find(|carrier| carrier.code() == code)
        .ok_or_else(|| laravel::abort(422).context("Unknown carrier."))
}

async fn events_of(shipment_id: i64) -> laravel::Result<Vec<ShipmentEventRecord>> {
    ShipmentEventRecord::query()
        .filter(ShipmentEventRecord::shipment_id.eq(shipment_id))
        .order_by(ShipmentEventRecord::id.asc())
        .get()
        .await
}

async fn page(number: Option<&str>, checked: bool) -> laravel::Result<View> {
    let number = number
        .map(str::trim)
        .filter(|number| !number.is_empty())
        .unwrap_or(DEFAULT_NUMBER);

    let carriers: Vec<CarrierRow> = Carrier::ALL
        .into_iter()
        .map(|carrier| CarrierRow {
            code: carrier.code(),
            name: carrier.name(),
            website: carrier.website(),
            link: tracking_url(carrier, number),
            prefill: carrier.tracking_page().is_some_and(|page| page.prefill),
        })
        .collect();

    let candidates: Vec<CandidateRow> = detect(number)
        .into_iter()
        .map(|candidate| CandidateRow {
            name: candidate.carrier.name(),
            confidence: candidate.confidence,
            link: tracking_url(candidate.carrier, number),
        })
        .collect();

    let mut shipments = Vec::new();
    for shipment in ShipmentRecord::query()
        .order_by(ShipmentRecord::id.desc())
        .limit(10)
        .get()
        .await?
    {
        let status = shipment.status_kind();
        let events = events_of(shipment.id)
            .await?
            .into_iter()
            .map(|event| EventRow {
                at: event
                    .occurred_at
                    .map(|at| at.strftime("%Y-%m-%d %H:%M:%S").to_string())
                    .unwrap_or_default(),
                status: event.status_kind().label_en().to_owned(),
                raw: event.raw_status,
                location: event.location.unwrap_or_default(),
            })
            .collect();

        shipments.push(ShipmentRow {
            id: shipment.id,
            carrier: shipment
                .carrier_kind()
                .map_or_else(|| shipment.carrier.clone(), |carrier| carrier.name().to_owned()),
            link: shipment.tracking_url(),
            tracking_number: shipment.tracking_number.clone().unwrap_or_default(),
            reference: shipment.reference.clone().unwrap_or_default(),
            recipient: shipment.recipient_name.clone().unwrap_or_default(),
            status: status.label_en().to_owned(),
            status_tr: status.label_tr().to_owned(),
            is_final: status.is_final(),
            events,
        });
    }

    Ok(view(
        "shipping",
        data! { number, checked, carriers, candidates, shipments },
    ))
}
