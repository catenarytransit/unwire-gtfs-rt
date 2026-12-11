use gtfs_realtime::{FeedMessage, TripUpdate, feed_header::Incrementality};
use prost::Message;
use unwire_gtfs_rt::{convert_to_gtfs, convert_trip_update, model::{VehicleContent, TripUpdateResponse}};

#[test]
fn vehicle_feed_round_trips_through_current_gtfs_realtime_schema() {
    let vehicle: VehicleContent = serde_json::from_value(serde_json::json!({
        "id": "DART:42",
        "coordinate": {"lat": 32.78, "lng": -96.8},
        "orientation": 90.0,
        "headSign": "Downtown",
        "directionId": 1,
        "route": {"id": "DART:10", "feedId": "DART"},
        "trip": {"id": "DART:123", "feedId": "DART"},
        "stop": {"id": "DART:456", "feedId": "DART"}
    })).unwrap();

    let feed: FeedMessage = convert_to_gtfs(vec![vehicle]);
    let decoded = FeedMessage::decode(feed.encode_to_vec().as_slice()).unwrap();
    assert_eq!(feed, decoded);
    assert_eq!(decoded.header.gtfs_realtime_version, "2.0");
    assert_eq!(decoded.header.incrementality, Some(Incrementality::FullDataset as i32));
    assert_eq!(decoded.entity.len(), 1);
    let entity = &decoded.entity[0];
    assert_eq!(entity.id, "42");
    let vehicle = entity.vehicle.as_ref().unwrap();
    let trip = vehicle.trip.as_ref().unwrap();
    assert_eq!(trip.trip_id.as_deref(), Some("123"));
    assert_eq!(trip.route_id.as_deref(), Some("10"));
    assert_eq!(trip.direction_id, Some(1));
    assert_eq!(vehicle.stop_id.as_deref(), Some("456"));
    assert_eq!(vehicle.vehicle.as_ref().unwrap().id.as_deref(), Some("42"));
    assert_eq!(vehicle.position.as_ref().unwrap().bearing, Some(90.0));
}

#[test]
fn trip_update_round_trips_with_realtime_and_scheduled_fallback() {
    let response: TripUpdateResponse = serde_json::from_value(serde_json::json!({
        "entries": [{
            "stop": {"id": "CCRTA:456", "index": 3},
            "arrival": {"real": "2026-01-01T01:00:00+01:00", "scheduled": "2025-12-31T23:59:00Z"},
            "departure": {"real": null, "scheduled": "2026-01-01T00:01:00Z"}
        }, {
            "stop": {"id": "CCRTA:789", "index": 4},
            "arrival": {"real": "invalid", "scheduled": "2026-01-01T00:02:00Z"}
        }]
    })).unwrap();

    let update: TripUpdate = convert_trip_update("CCRTA:123".into(), response);
    let decoded = TripUpdate::decode(update.encode_to_vec().as_slice()).unwrap();
    assert_eq!(update, decoded);
    assert_eq!(decoded.trip.trip_id.as_deref(), Some("123"));
    let first = &decoded.stop_time_update[0];
    assert_eq!(first.stop_id.as_deref(), Some("456"));
    assert_eq!(first.stop_sequence, Some(3));
    assert_eq!(first.arrival.as_ref().unwrap().time, Some(1767225600));
    assert_eq!(first.departure.as_ref().unwrap().time, Some(1767225660));
    let second = &decoded.stop_time_update[1];
    assert_eq!(second.arrival.as_ref().unwrap().time, Some(1767225720));
    assert!(second.departure.is_none());
}
