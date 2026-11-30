//! The draft rotation-axis readback (#4250) caches the display result on State.
//! Provenance: our own UI over the rotary operation's axis resolver.

use std::sync::{Arc, Weak};

use camcraft_app::geometry::Triangle;
use camcraft_app::multiaxis::axis_stated::Stated;
use camcraft_app::operation::{OpParams, OpType, SrcRef};
use camcraft_app::rotary_stated::{self, ResolvedAxis};
use camcraft_app::{model, setup, setup_align};
use flecs_ecs::prelude::World;

use super::pose_bits;

struct Body {
    facets: Weak<[Triangle]>,
    pose: Option<[u64; 7]>,
}

impl PartialEq for Body {
    fn eq(&self, other: &Self) -> bool {
        self.facets.ptr_eq(&other.facets) && self.pose == other.pose
    }
}

#[derive(PartialEq)]
struct Input {
    kind: OpType,
    src: SrcRef,
    setup: Option<String>,
    stock: Option<String>,
    alignment: Option<[u64; 7]>,
    offset: Option<[u64; 7]>,
    stated: Option<[u64; 3]>,
    machine_lines: Option<Vec<Stated>>,
    bodies: Vec<Option<Body>>,
}

#[derive(Default)]
pub(crate) struct RotaryAxisCache {
    entry: Option<(Input, Option<ResolvedAxis>)>,
    #[cfg(test)]
    builds: usize,
}

impl RotaryAxisCache {
    pub(crate) fn read(
        &mut self,
        world: &World,
        setup: Option<&str>,
        src: SrcRef,
        params: &OpParams,
    ) -> Option<ResolvedAxis> {
        let _span = crate::frame_cost::span("ui/properties.op.fields.rotary_axis");
        let stated = rotary_stated::op_stated(params).map(|dir| dir.map(f64::to_bits));
        let machine_lines = if stated.is_none() {
            rotary_stated::axis_lines(world, setup, params).transpose().ok()?
        } else {
            None
        };
        let stock = matches!(src, SrcRef::Stock).then(|| setup::stock_entity_name(world, setup));
        let body = |name: &str| {
            let entity = model::find_by_name(world, name)?;
            let facets = model::facets_of(world, &entity)?;
            Some(Body {
                facets: Arc::downgrade(&facets),
                pose: setup_align::pose_in(world, &entity, setup).as_ref().map(pose_bits),
            })
        };
        let bodies = match &src {
            SrcRef::Stock => stock.iter().map(|name| body(name)).collect(),
            SrcRef::Entity(name) => vec![body(name)],
            SrcRef::Selection(items) => items.iter().map(|item| body(&item.entity)).collect(),
        };
        let input = Input {
            kind: params.kind(),
            src,
            setup: setup::effective(world, setup),
            stock,
            alignment: setup_align::alignment(world, setup).as_ref().map(pose_bits),
            offset: setup::wcs_entity(world, setup)
                .and_then(|e| model::transform_of(world, &e))
                .as_ref()
                .map(pose_bits),
            stated,
            machine_lines,
            bodies,
        };
        if let Some((key, result)) = &self.entry
            && *key == input
        {
            return *result;
        }

        let result = rotary_stated::preview_axis_of(world, setup, &input.src, params);
        self.entry = Some((input, result));
        #[cfg(test)]
        {
            self.builds += 1;
        }
        result
    }

    #[cfg(test)]
    pub(crate) fn builds(&self) -> usize {
        self.builds
    }
}
