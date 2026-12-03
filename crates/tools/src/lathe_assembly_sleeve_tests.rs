//! #3643: a boring bar in a VDI sleeve - the axial station, the bar's
//! own orientation and the clearance bands read on the sleeve and the bar
//! together - and the sleeve refusals by name: a bore off the sleeve's
//! axis, a VDI block, and a component with no body in a stack that states
//! bodies. Our own tests over our own resolver.

use crate::component::{ComponentKind, InsertSeat};
use crate::component_geometry::ComponentGeometry;
use crate::connection_code::ConnectionCode;
use crate::frame::Frame;
use crate::insert_codes::Hand;
use crate::insert_seat::{Clamping, HolderStyle, InsertSeatSpec};
use crate::lathe_assembly::{LatheAssemblyError, LatheNode, LatheShank, LatheStation, shank_of};
use crate::lathe_assembly_tests::{body, bx, insert, made, near, node, ok, on, refused, seat_at, turning};
use crate::lathe_holder::{LatheBodyError, LatheClearance};
use crate::tool_assembly::{AssemblyError, AssemblyNode, Mount};

/// A VDI sleeve (a body 60 mm deep, 30 mm about its axis) with a
/// 25 mm boring bar 200 mm long and its insert 17 mm off the bar axis.
fn bar_in_sleeve(z_rot_deg: f64) -> Vec<LatheNode> {
    let sleeve = made(
        "VDI40 sleeve",
        ComponentKind::AdaptiveItem {
            mcs: ConnectionCode::Vdi { d: 40 },
            csw: ConnectionCode::Cylindrical { d: 25.0 },
        },
    );
    let seat = InsertSeatSpec {
        clamping: Clamping::P,
        shape: crate::insert_codes::InsertShape::C,
        style: HolderStyle::from_letter('L').unwrap_or_else(|| panic!("style")),
        clearance: crate::insert_codes::Clearance::N,
        hand: Hand::R,
        size: 12,
        thickness: None,
    };
    let bar = made(
        "S25 bar",
        ComponentKind::ToolItem {
            mcs: ConnectionCode::Cylindrical { d: 25.0 },
            seats: vec![InsertSeat { port: "CSW1".into(), spec: seat }],
        },
    );
    let sleeve_geo = ComponentGeometry::axial("CSW", 60.0, None).unwrap_or_else(|e| panic!("{e}"));
    let mount = Some(Mount { z_rot_deg, ..on(0).unwrap_or_else(|| unreachable!()) });
    vec![
        node(sleeve, sleeve_geo, None, Some(body(&[bx([-30.0, -30.0, -60.0], [30.0, 30.0, 0.0])]))),
        node(bar, seat_at([17.0, 0.0, -201.0]), mount, Some(body(&[bx([-12.5, -12.5, -200.0], [12.5, 12.5, 0.0])]))),
        node(insert("CNMG120408"), ComponentGeometry::default(), on(1), None),
    ]
}

#[test]
fn a_boring_bar_in_a_sleeve_is_judged_as_one_body() {
    let nodes = bar_in_sleeve(0.0);
    // #3643: a VDI sleeve with a round bore along its axis holds a boring
    // bar: the station is axial and the orientation derives as the bar's
    // own (3, a right-hand bar), the same as when it is stated.
    let plain: Vec<AssemblyNode> = nodes.iter().map(|n| n.node.clone()).collect();
    assert_eq!(shank_of(&plain), Ok(LatheShank { station: LatheStation::AXIAL_SHANK, outside: false }));
    let derived = ok(&nodes, LatheStation::AXIAL_SHANK, None);
    assert_eq!((derived.params.orientation, derived.params.stated), (3, false));
    let r = ok(&nodes, LatheStation::AXIAL_SHANK, Some(3));
    assert_eq!((derived.placement, &derived.clearance), (r.placement, &r.clearance));
    // The bar's MCS sits 60 mm down the sleeve; orientation 3 puts the
    // nose centre 0.8 mm in from the CRP and 0.8 mm away from the chuck.
    assert!(near(r.placement.tip, [16.2, 0.0, -260.2]), "{:?}", r.placement.tip);
    let clear = r.clearance.unwrap_or_else(|| panic!("no clearance"));
    assert!((clear.z_hi() - 260.2).abs() < 1e-6, "the sleeve is in the bands: {}", clear.z_hi());
    // The sleeve alone stands 200 mm from the tip: the tip gap is read
    // on the whole stack, never on the sleeve by itself.
    let sleeve = body(&[bx([-30.0, -30.0, -60.0], [30.0, 30.0, 0.0])]);
    let alone = r.placement.place(sleeve.facets()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(LatheClearance::of(&alone), Err(LatheBodyError::TipAway));
    // Turned half a turn, the insert stands behind the bar.
    assert!(matches!(
        refused(&bar_in_sleeve(180.0), LatheStation::AXIAL_SHANK, Some(3)),
        LatheAssemblyError::BodyPastEdge { ref name, axis: 'X', .. } if name == "S25 bar"
    ));
}

/// #3643: a sleeve bore across the sleeve or pointing back, and a VDI
/// block (a rectangular pocket: radial or axial is not stated), give no
/// derived station; each is refused by name.
#[test]
fn a_sleeve_bore_off_its_axis_and_a_vdi_block_are_refused_by_name() {
    let frame = |z: [f64; 3], x: [f64; 3]| Frame::new([0.0, 0.0, -60.0], z, x).unwrap_or_else(|e| panic!("{e}"));
    for f in [frame([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), frame([0.0, 0.0, -1.0], [1.0, 0.0, 0.0])] {
        let mut nodes = bar_in_sleeve(0.0);
        nodes[0].node.geometry =
            ComponentGeometry::new(vec![("CSW".into(), f)], None, None).unwrap_or_else(|e| panic!("{e}"));
        let e = refused(&nodes, LatheStation::AXIAL_SHANK, None);
        assert!(
            matches!(e, LatheAssemblyError::OffAxisBore { ref name, ref port } if name == "VDI40 sleeve" && port == "CSW"),
            "{e}"
        );
        assert!(e.to_string().contains("VDI40 sleeve") && e.to_string().contains("'CSW'"), "{e}");
    }
    let mut nodes = bar_in_sleeve(0.0);
    let block = ComponentKind::AdaptiveItem {
        mcs: ConnectionCode::Vdi { d: 40 },
        csw: ConnectionCode::RectShank { h: 25, b: 25 },
    };
    nodes[0].node.component = made("VDI40 block", block);
    let plain: Vec<AssemblyNode> = nodes.iter().map(|n| n.node.clone()).collect();
    assert!(matches!(
        shank_of(&plain),
        Err(LatheAssemblyError::NeedOrientation { ref name, .. }) if name == "VDI40 block"
    ));
}

/// #3643: the bands are read on every body of the stack or on none. A
/// sleeve with no body under a bar with one (or the other way round) is
/// refused by name: the sleeve is the widest obstacle, and bands from the
/// bar alone would pass a tool that the sleeve collides with. A stack
/// where no component states a body has no bands, as before, and a
/// holder whose insert has no body is unchanged (the insert plate is
/// judged by its cut model, never by the bands).
#[test]
fn a_component_with_no_body_in_a_stack_with_bodies_is_refused_by_name() {
    for (gone, name) in [(0, "VDI40 sleeve"), (1, "S25 bar")] {
        let mut nodes = bar_in_sleeve(0.0);
        nodes[gone].body = None;
        for q in [None, Some(3)] {
            let e = refused(&nodes, LatheStation::AXIAL_SHANK, q);
            assert!(matches!(e, LatheAssemblyError::NoBody { name: ref n } if n == name), "{e}");
            assert!(e.to_string().contains(name) && e.to_string().contains("no lathe body"), "{e}");
        }
    }
    let mut bare = bar_in_sleeve(0.0);
    for n in &mut bare {
        n.body = None;
    }
    let r = ok(&bare, LatheStation::AXIAL_SHANK, None);
    assert!(r.clearance.is_none() && r.placed.is_empty(), "no body states no bands");
    assert!(near(r.placement.tip, [16.2, 0.0, -260.2]), "{:?}", r.placement.tip);
    let holder = turning("PCLNR2525M12", "CNMG120408");
    assert!(holder[1].body.is_none());
    assert!(ok(&holder, LatheStation::RADIAL_SHANK, None).clearance.is_some(), "a holder with a bodyless insert");
}

/// #3643: a sleeve whose bore port has no frame passes [`shank_of`] (it
/// does not judge that mount) and is refused by name by the spindle
/// chain in [`crate::lathe_assembly::resolve_lathe`].
#[test]
fn a_sleeve_bore_with_no_frame_is_refused_by_the_spindle_chain() {
    let mut nodes = bar_in_sleeve(0.0);
    nodes[0].node.geometry = ComponentGeometry::default();
    let plain: Vec<AssemblyNode> = nodes.iter().map(|n| n.node.clone()).collect();
    assert!(shank_of(&plain).is_ok());
    let e = refused(&nodes, LatheStation::AXIAL_SHANK, None);
    assert!(
        matches!(e, LatheAssemblyError::Assembly(AssemblyError::MissingFrame { ref name, .. }) if name == "VDI40 sleeve"),
        "{e}"
    );
}
