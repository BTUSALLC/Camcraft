//! #3643: the shank of a lathe stack, read from its root, and a boring
//! bar in a VDI sleeve: the bar sits on the sleeve's stated bore stop
//! and runs along the sleeve's axis. Our own design over the public
//! ISO 13399 roles (MCS, CSW) and the DIN 69880 (VDI) shank; no vendor
//! source or file consulted.
//!
//! ## The law
//!
//! - A bar (any component that is not a solid tool) in a sleeve's bore
//!   sits on the bore stop that the sleeve states: its MCS moves the stop
//!   depth up the bore. On the nose face the whole bar would hang out of
//!   the sleeve, and the sleeve would be modelled too far from the tip
//!   (the hazard of [`crate::tool_assembly::Mount::projection_mm`]). A
//!   bar with no stated stop is refused by name, and so is a bar with a
//!   stated overhang (not supported yet: state the stop) and a stop so
//!   deep that the cutting point sits in the sleeve. A solid tool in the
//!   bore is seated by the spindle chain.
//! - The insert's parent (the bar) runs along the sleeve's axis, also
//!   when an adapter stands between them; else it is refused by name.

use super::{LatheAssemblyError, LatheStation};
use crate::component::{ComponentKind, CuttingItem, ToolComponent};
use crate::connection_code::ConnectionCode;
use crate::frame::Frame;
use crate::tool_assembly::{AssemblyError, AssemblyNode, Mount};

/// Where a turning stack sits on the lathe and which side it cuts: the
/// station of its root frame, and whether it is an OD holder (else a
/// boring bar).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatheShank {
    pub station: LatheStation,
    pub outside: bool,
}

/// How far (cosine) a sleeve's bore, or the bar in it, may lean off the
/// sleeve's axis: float dust only.
const AXIS_TOL: f64 = 1e-9;

/// Why a bar has no seat in the sleeve.
const NO_STOP: &str = "the sleeve states no bore stop, so the bar would hang fully out of the bore - state the bore stop";
const OVERHANG: &str =
    "a stated overhang of a bar in a sleeve is not supported yet - state the sleeve's bore stop instead";
const TOO_DEEP: &str = "the bore stop is so deep that the cutting point sits inside the sleeve";

/// A VDI sleeve with a round or Weldon bore: it holds a boring bar.
fn is_sleeve(c: &ToolComponent) -> bool {
    matches!(
        c.kind(),
        ComponentKind::AdaptiveItem {
            mcs: ConnectionCode::Vdi { .. },
            csw: ConnectionCode::Cylindrical { .. } | ConnectionCode::Weldon { .. },
        }
    )
}

/// The port of `parent` that `m` names (else its first one).
fn port_of(parent: &AssemblyNode, m: &Mount) -> String {
    match &m.port {
        Some(p) => p.clone(),
        None => parent.component.ports().first().map(|p| (*p).to_owned()).unwrap_or_default(),
    }
}

/// The shank of the stack `nodes`, read from its root: a rectangular
/// shank is an OD holder across the spindle, a round or Weldon shank a
/// boring bar along it, and a VDI sleeve with a round or Weldon bore
/// holds a boring bar along the spindle - when each port that a child
/// sits on runs along the sleeve's own +Z. Refused by name: no root, any
/// other root coupling (a VDI block states nothing of radial or axial),
/// and a sleeve bore that leans off the sleeve's axis or points back.
pub fn shank_of(nodes: &[AssemblyNode]) -> Result<LatheShank, LatheAssemblyError> {
    let Some((at, root)) = nodes.iter().enumerate().find(|(_, n)| n.mount.is_none()) else {
        return Err(LatheAssemblyError::Assembly(AssemblyError::NoRoot));
    };
    let name = || root.component.name().to_owned();
    let bar = LatheShank { station: LatheStation::AXIAL_SHANK, outside: false };
    if is_sleeve(&root.component) {
        let ports = root.geometry.ports();
        for m in nodes.iter().filter_map(|n| n.mount.as_ref()).filter(|m| m.parent == at) {
            let port = port_of(root, m);
            // A port with no frame is not judged here: the spindle chain
            // (`placed`, in `resolve_lathe`) refuses that mount by name
            // (`AssemblyError::MissingFrame`).
            let Some((_, f)) = ports.iter().find(|(p, _)| *p == port) else { continue };
            if f.z()[2] < 1.0 - AXIS_TOL {
                return Err(LatheAssemblyError::OffAxisBore { name: name(), port });
            }
        }
        return Ok(bar);
    }
    match root.component.mcs() {
        Some(ConnectionCode::RectShank { .. }) => Ok(LatheShank { station: LatheStation::RADIAL_SHANK, outside: true }),
        Some(ConnectionCode::Cylindrical { .. } | ConnectionCode::Weldon { .. }) => Ok(bar),
        other => {
            let coupling = other.map_or_else(|| "none".to_owned(), ToString::to_string);
            Err(LatheAssemblyError::NeedOrientation { name: name(), coupling })
        }
    }
}

/// A bar seated in a sleeve's bore: the bar's index and the bore's
/// frame on the nose face (in the sleeve's frame, which is the root's).
pub(super) struct Seat {
    child: usize,
    port: String,
    nose: Frame,
}

/// `nodes` with each bore of a sleeve root that holds a bar moved to its
/// stated stop (the module's law), and the seats. A bore off the sleeve's
/// axis is refused by name here too, also when the orientation is stated
/// (then [`shank_of`] does not run). Any other stack comes back as it is.
pub(super) fn seated(nodes: &[AssemblyNode]) -> Result<(Vec<AssemblyNode>, Vec<Seat>), LatheAssemblyError> {
    let mut out = nodes.to_vec();
    let mut seats: Vec<Seat> = Vec::new();
    let Some(at) = nodes.iter().position(|n| n.mount.is_none()) else { return Ok((out, seats)) };
    let root = &nodes[at];
    if !is_sleeve(&root.component) {
        return Ok((out, seats));
    }
    let mut geometry = root.geometry.clone();
    for (child, n) in nodes.iter().enumerate() {
        let Some(m) = n.mount.as_ref().filter(|m| m.parent == at) else { continue };
        if matches!(n.component.kind(), ComponentKind::CuttingItem(CuttingItem::Solid { .. })) {
            continue; // the spindle chain seats a solid shank on the stop
        }
        let port = port_of(root, m);
        let refuse = |why: &'static str| LatheAssemblyError::SleeveSeat {
            name: n.component.name().to_owned(),
            sleeve: root.component.name().to_owned(),
            port: port.clone(),
            why,
        };
        if m.projection_mm.is_some() {
            return Err(refuse(OVERHANG));
        }
        // A port with no frame: the spindle chain refuses it by name.
        let Some(nose) = root.geometry.port(&port).copied() else { continue };
        if nose.z()[2] < 1.0 - AXIS_TOL {
            return Err(LatheAssemblyError::OffAxisBore { name: root.component.name().to_owned(), port });
        }
        let Some(stop) = root.geometry.stop(&port) else { return Err(refuse(NO_STOP)) };
        if !seats.iter().any(|s| s.port == port) {
            geometry = geometry.port_moved(&port, stop).map_err(|err| {
                LatheAssemblyError::Assembly(AssemblyError::BadFrame { name: root.component.name().to_owned(), err })
            })?;
        }
        seats.push(Seat { child, port, nose });
    }
    out[at].geometry = geometry;
    Ok((out, seats))
}

/// The bar's axis and the seats judged on the placed stack (`frames`,
/// the cutting item `cut` and its cutting point `cip`): the insert's
/// parent runs along the sleeve's axis, and the cutting point stands out
/// of the bore it descends from.
pub(super) fn check_seated(
    nodes: &[AssemblyNode],
    seats: &[Seat],
    frames: &[Frame],
    cut: usize,
    cip: &Frame,
) -> Result<(), LatheAssemblyError> {
    let Some(at) = nodes.iter().position(|n| n.mount.is_none()) else { return Ok(()) };
    if !is_sleeve(&nodes[at].component) {
        return Ok(());
    }
    let sleeve = || nodes[at].component.name().to_owned();
    if let Some(m) = &nodes[cut].mount
        && let Some(f) = frames.get(m.parent)
        && f.z()[2] < 1.0 - AXIS_TOL
    {
        return Err(LatheAssemblyError::OffAxisBar { name: nodes[m.parent].component.name().to_owned(), sleeve: sleeve() });
    }
    for s in seats.iter().filter(|s| descends(nodes, cut, s.child)) {
        let (o, z, c) = (s.nose.origin(), s.nose.z(), cip.origin());
        if (0..3).map(|k| (c[k] - o[k]) * z[k]).sum::<f64>() >= 0.0 {
            let name = nodes[s.child].component.name().to_owned();
            return Err(LatheAssemblyError::SleeveSeat { name, sleeve: sleeve(), port: s.port.clone(), why: TOO_DEEP });
        }
    }
    Ok(())
}

/// Is `k` the node `anc` or one of its descendants? The links are
/// cycle-free when this runs (the spindle chain checked them).
fn descends(nodes: &[AssemblyNode], mut k: usize, anc: usize) -> bool {
    for _ in 0..=nodes.len() {
        if k == anc {
            return true;
        }
        match nodes.get(k).and_then(|n| n.mount.as_ref()) {
            Some(m) => k = m.parent,
            None => return false,
        }
    }
    false
}
