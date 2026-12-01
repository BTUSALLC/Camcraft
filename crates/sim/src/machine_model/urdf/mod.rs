//! A machine model from a URDF file (#3640): the plain-data input of the
//! loader ([`UrdfLoadSpec`]) and the URDF document reader ([`read_urdf`]).
//!
//! Provenance: the public URDF XML specification (links, joints, origins
//! in metres and radians, fixed-axis X-Y-Z `rpy`) and the joint-map
//! contract of research #2593; the pose is the forward kinematics of a
//! serial chain (J. J. Craig, "Introduction to Robotics").
//!
//! ## The input
//!
//! This crate has no edge to the machine-file reader: the caller maps
//! the `kinematics.default.urdf` block of its machine file into a
//! [`UrdfLoadSpec`]. Each driven axis of the machine file is one
//! [`UrdfAxis`], with the URDF joint that it drives (or none: a refusal).
//! The joint value for an axis value `v` is `zero + sign * v`: mm on a
//! linear axis, degrees on a rotary axis.

mod doc;

use std::path::PathBuf;

pub use doc::{read_urdf, UrdfDoc, UrdfGeometry, UrdfJoint, UrdfJointType, UrdfLimit, UrdfLink, UrdfOrigin, UrdfShape};

/// Where the URDF text comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum UrdfSource {
    /// The XML text itself.
    Text(String),
    /// A URDF file. A relative path is read from [`UrdfLoadSpec::base_dir`].
    File(PathBuf),
}

/// The kind of a driven axis of the machine file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisKind {
    /// mm; drives a `prismatic` joint.
    Linear,
    /// Degrees; drives a `revolute` or `continuous` joint.
    Rotary,
}

/// One driven axis of the machine file and the URDF joint it drives.
#[derive(Clone, Debug, PartialEq)]
pub struct UrdfAxis {
    /// The axis letter (`X`, `A`, ...).
    pub letter: String,
    pub kind: AxisKind,
    /// The URDF joint name; `None` refuses (a driven axis with no joint).
    pub joint: Option<String>,
    /// `1.0` or `-1.0`: the joint moves with or against the axis.
    pub sign: f64,
    /// The joint value at axis zero: mm (linear) or degrees (rotary).
    pub zero: f64,
    /// The machine-file `travel` `(min, max)` of the axis: mm or degrees.
    /// It stays the program limit; the loader only notes a URDF `<limit>`
    /// that disagrees with it.
    pub travel: Option<(f64, f64)>,
}

impl UrdfAxis {
    /// Axis `letter` of `kind` driving `joint`, with sign 1, zero 0 and no
    /// travel.
    #[must_use]
    pub fn new(letter: &str, kind: AxisKind, joint: &str) -> Self {
        Self { letter: letter.to_owned(), kind, joint: Some(joint.to_owned()), sign: 1.0, zero: 0.0, travel: None }
    }
}

/// Where the URDF root link is in the machine frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UrdfRootFrame {
    /// mm.
    pub offset: [f64; 3],
    /// Fixed-axis X-Y-Z roll, pitch and yaw, in degrees.
    pub rpy: [f64; 3],
}

/// The input of the URDF loader.
#[derive(Clone, Debug, PartialEq)]
pub struct UrdfLoadSpec {
    /// The directory that relative mesh paths (and a relative
    /// [`UrdfSource::File`]) are read from.
    pub base_dir: PathBuf,
    pub source: UrdfSource,
    /// One entry for each driven axis of the machine file.
    pub axes: Vec<UrdfAxis>,
    /// Unstated: the root link frame is the machine frame.
    pub root_frame: Option<UrdfRootFrame>,
    /// The link that carries the spindle.
    pub tool_link: Option<String>,
    /// The link that carries the workpiece.
    pub table_link: Option<String>,
}
