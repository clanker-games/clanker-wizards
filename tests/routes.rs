//! Routes `sim search` found, kept as tests (the engine's guide, Search):
//! each replays under the per-step checks and must still reach its goal.
//! When a change to a map or the tuning was meant to move one, search again
//! and copy the new route over the old.

use engine::prelude::*;
use wizards::World;

#[test]
fn every_route_reaches_its_goal() {
    check_routes::<World>("scripts/routes").unwrap();
}
