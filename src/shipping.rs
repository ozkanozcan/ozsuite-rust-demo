//! The fake carriers of the shipping page. laravel-turkiye-kargo ships no carrier API driver yet, so every carrier is
//! served by the crate's `FakeDriver`, scripted from the shipment's stored history.

use std::collections::HashMap;
use std::sync::Arc;

use laravel::time::Timestamp;
use laravel_turkiye_kargo::{Carrier, FakeDriver, ShipmentEventRecord, ShipmentStatus, TrackingEvent};

/// One fake driver per carrier, shared by the `KargoService` and the page that moves demo parcels along.
#[derive(Debug, Clone)]
pub struct DemoCarriers {
    drivers: HashMap<Carrier, Arc<FakeDriver>>,
}

impl Default for DemoCarriers {
    fn default() -> Self {
        Self {
            drivers: Carrier::ALL
                .into_iter()
                .map(|carrier| (carrier, Arc::new(FakeDriver::new(carrier))))
                .collect(),
        }
    }
}

impl DemoCarriers {
    /// Every carrier with its fake driver.
    pub fn drivers(&self) -> impl Iterator<Item = (Carrier, Arc<FakeDriver>)> + '_ {
        self.drivers
            .iter()
            .map(|(carrier, driver)| (*carrier, Arc::clone(driver)))
    }

    /// The fake driver of a carrier.
    pub fn driver(&self, carrier: Carrier) -> Arc<FakeDriver> {
        Arc::clone(&self.drivers[&carrier])
    }

    /// Lets the fake carrier report the stored history plus `next`, as a real carrier would report a new scan. The
    /// stored events keep their time, so `KargoService::track` stores only the new one.
    pub fn report(&self, carrier: Carrier, tracking_number: &str, known: &[ShipmentEventRecord], next: TrackingEvent) {
        let mut events: Vec<TrackingEvent> = known
            .iter()
            .map(|event| {
                let mut stored = TrackingEvent::new(event.status_kind(), event.raw_status.clone());
                if let Some(description) = &event.description {
                    stored = stored.description(description.clone());
                }
                if let Some(location) = &event.location {
                    stored = stored.location(location.clone());
                }
                if let Some(at) = event.occurred_at {
                    stored = stored.at(at);
                }
                stored
            })
            .collect();
        events.push(next);

        self.driver(carrier).script(tracking_number, events);
    }
}

/// The next step of a demo parcel, with the carrier's own wording and a place.
pub fn next_step(current: ShipmentStatus) -> Option<TrackingEvent> {
    let (status, raw, location) = match current {
        ShipmentStatus::Created => (ShipmentStatus::PickedUp, "Kabul edildi", "Kadıköy şube"),
        ShipmentStatus::PickedUp => (ShipmentStatus::InTransit, "Transfer merkezinde", "İstanbul aktarma"),
        ShipmentStatus::InTransit => (ShipmentStatus::AtBranch, "Dağıtım şubesinde", "Çankaya şube"),
        ShipmentStatus::AtBranch => (ShipmentStatus::OutForDelivery, "Dağıtıma çıktı", "Çankaya"),
        ShipmentStatus::OutForDelivery => (ShipmentStatus::Delivered, "Teslim edildi", "Çankaya"),
        _ => return None,
    };

    Some(
        TrackingEvent::new(status, raw)
            .description(status.label_en())
            .location(location)
            .at(Timestamp::now()),
    )
}
