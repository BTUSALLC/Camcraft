//! The stored record of a failed generation (#4480): why the last
//! generation of an operation failed, and the stamp of the inputs that it
//! read. The record applies only while the live inputs still have that
//! stamp, so an edit gives the operation its normal state again.
//! Provenance: our own domain model (design note of #4480); no HSMWorks
//! material involved.

use flecs_ecs::core::EntityViewGet; // not re-exported in prelude (0.2.2)
use flecs_ecs::prelude::{Component, Entity, World};

use super::GenStamp;

/// Why the last generation of an operation failed. Written only by the
/// `RecordGenerationFailure` command; a successful `GenerateOperation`
/// removes it. The old cache (if any) stays for reference, but the post
/// refuses the operation while the record applies.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct GenFailure {
    /// The stamp of the inputs that the failed run read (`None`: the
    /// inputs were incomplete, for example the stock was gone).
    pub stamp: Option<GenStamp>,
    /// The refusal, in the generator's words.
    pub message: String,
    /// The spot that the refusal names, world coordinates, if any.
    pub at: Option<[f64; 3]>,
}

/// The failure record of `entity`, if one is stored (applying or not).
#[must_use]
pub fn failure_of(world: &World, entity: &Entity) -> Option<GenFailure> {
    entity.entity_view(world).try_get::<&GenFailure>(Clone::clone)
}
