//! The work turn the eye's traced stock rides (#5221, display only):
//! the playhead's turn as the march and the composite carry it. The
//! march sees the lattice through the turn's inverse (the camera
//! carried into the lattice frame), and the composite maps the hit
//! back through the turn itself, so the traced stock turns with the
//! work exactly as the scene's part and the posed tool do.
//! Provenance: our own machine-view math (`sim_machine_view`); no
//! vendor material consulted.

use camcraft_app::geometry::Point3;
use camcraft_app::sim_machine_view::turn_point;
use camcraft_app::stock_sim::PreviewCamera;

use super::composite::TurnGeom;

/// The playhead's work turn as the eye applies it (#5221, display
/// only): the machine turns the work about this line while the display
/// stands the tool upright, and the traced stock - the field the sim
/// cut in the work's own (unturned) frame - must turn with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub origin: [f64; 3],
    pub dir: [f64; 3],
    /// Radians about `dir` through `origin`, signed - the display's
    /// own reading of the pose standing upright.
    pub angle: f64,
}

impl Turn {
    /// `p` carried into the lattice frame: the turn's inverse.
    pub(super) fn carry_into_lattice(&self, p: [f64; 3]) -> [f64; 3] {
        turn_point(self.origin, self.dir, p, -self.angle)
    }

    /// The uniform's own two rows (f32, the shader's precision).
    pub(super) fn geom(self) -> TurnGeom {
        TurnGeom {
            origin: [self.origin[0] as f32, self.origin[1] as f32, self.origin[2] as f32],
            dir: [self.dir[0] as f32, self.dir[1] as f32, self.dir[2] as f32],
            angle: self.angle as f32,
        }
    }
}

/// The preview camera carried into the lattice's own frame: the eye
/// point and each basis vector under the turn's inverse, so the march
/// of the unturned lattice answers the turned picture. The orthonormal
/// basis stays orthonormal (a Rodrigues turn is rigid); `tan_half_fov`
/// and the ortho half height are turn-invariant scalars.
pub(super) fn lattice_camera(pcam: PreviewCamera, turn: Turn) -> PreviewCamera {
    let v = |p: Point3| [p.x, p.y, p.z];
    let p3 = |a: [f64; 3]| Point3::new(a[0], a[1], a[2]);
    PreviewCamera {
        eye: p3(turn.carry_into_lattice(v(pcam.eye))),
        fwd: p3(turn.carry_into_lattice(v(pcam.fwd))),
        right: p3(turn.carry_into_lattice(v(pcam.right))),
        up: p3(turn.carry_into_lattice(v(pcam.up))),
        ..pcam
    }
}
