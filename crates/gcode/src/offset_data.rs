//! `G10 L2 P<n>`: the program sets the machine origin of a work offset (`G54`..`G59`).
//! Provenance: G10 L2 from the public FANUC milling operator manual ("Changing workpiece coordinate system") and RS-274/NGC (NISTIR 6556 §3.5.5).
//!
//! The table of work origins starts as the caller's values
//! ([`crate::ReferencePositions::wcs_origins`]). A `G10 L2 P<n>` block replaces
//! the value of offset `n` from that block on (the program wins: the control
//! writes the offset when it runs the block). An omitted axis word keeps the
//! value of that axis. A G10 of the active offset after a move keeps the tool
//! at its machine position, so the cursor moves into the new frame (the frame
//! rule of `frame.rs`).

use camcraft_geometry::geometry::Point3;

use crate::block::DecodedBlock;
use crate::block_codes::check_unused_words;
use crate::domain::check_point;
use crate::interp::Interpreter;
use crate::types::{DistanceMode, GcodeError, MotionMode, ReferencePositions, WorkOffset};

/// The work origins of `G54`..`G59` at program start: the caller's values.
pub(crate) fn wcs_table(refs: &ReferencePositions) -> [Option<Point3>; 6] {
    WorkOffset::ALL.map(|w| refs.wcs_origin(w))
}

impl<'a> Interpreter<'a> {
    /// Machine origin of `wcs` now: the caller's value or the last program G10 for it.
    pub(crate) fn wcs_origin(&self, wcs: WorkOffset) -> Option<Point3> {
        self.wcs_table[wcs.index()]
    }

    /// Run one `G10` block. Only `L2` with `P1`..`P6` in `G90` is read.
    pub(crate) fn execute_offset_data(&mut self, b: &DecodedBlock, allow_h: bool) -> Result<(), GcodeError> {
        let line = b.line;
        if b.group1.is_some() {
            return Err(GcodeError::InvalidModal {
                line,
                message: "G10 cannot share a block with a motion code (G0, G1, G2, G3, G80 or a canned cycle)"
                    .to_string(),
            });
        }
        if matches!(self.modal.motion, MotionMode::Cycle(_)) {
            return Err(GcodeError::InvalidModal {
                line,
                message: "G10 while a canned cycle is active is not read: cancel the cycle with G80 first"
                    .to_string(),
            });
        }
        check_unused_words(b, false, false, true, false, allow_h, true)?;
        let l = b.l.ok_or_else(|| GcodeError::InvalidModal {
            line,
            message: "G10 needs an L word (G10 L2 sets a work offset)".to_string(),
        })?;
        if l != 2 {
            return Err(GcodeError::UnsupportedCode {
                line,
                code: format!("G10 L{l}"),
                reason: not_read_reason(l),
            });
        }
        let p = b.p.ok_or_else(|| GcodeError::InvalidModal {
            line,
            message: "G10 L2 needs a P word (P1 to P6 for G54 to G59)".to_string(),
        })?;
        let target = offset_of_p(line, p)?;
        if self.modal.distance == DistanceMode::Incremental {
            return Err(GcodeError::UnsupportedCode {
                line,
                code: "G10 L2 in G91".to_string(),
                reason: "G10 L2 values are read as absolute work origins only: set G90 before G10".to_string(),
            });
        }
        let unit = self.require_unit(line)?;
        let x = self.len_word(line, 'X', b.x, unit)?;
        let y = self.len_word(line, 'Y', b.y, unit)?;
        let z = self.len_word(line, 'Z', b.z, unit)?;
        let old = self.wcs_origin(target);
        let new = match (old, x, y, z) {
            (Some(o), ..) => Some(Point3::new(x.unwrap_or(o.x), y.unwrap_or(o.y), z.unwrap_or(o.z))),
            (None, Some(x), Some(y), Some(z)) => Some(Point3::new(x, y, z)),
            // An omitted axis with no known value leaves the origin unknown.
            (None, ..) => None,
        };
        let new = new.map(|o| check_point(line, "G10 L2 work origin", o)).transpose()?;
        if target == self.modal.work_offset && self.has_moved() && new != old {
            let (Some(o_old), Some(o_new)) = (old, new) else {
                return Err(GcodeError::MissingReferencePosition {
                    line,
                    code: format!("G10 L2 P{} after motion in G{}", target.number(), target.g_code()),
                });
            };
            let moved = Point3::new(
                self.pos.x + o_old.x - o_new.x,
                self.pos.y + o_old.y - o_new.y,
                self.pos.z + o_old.z - o_new.z,
            );
            self.pos = check_point(line, "cursor in the new work origin", moved)?;
        }
        self.wcs_table[target.index()] = new;
        Ok(())
    }
}

/// The work offset that `P` names, or a refusal by name.
fn offset_of_p(line: usize, p: f64) -> Result<WorkOffset, GcodeError> {
    if !p.is_finite() || p.fract() != 0.0 {
        return Err(GcodeError::Syntax {
            line,
            message: format!("G10 L2 P{p}: P must be an integer from 1 to 6 (G54 to G59)"),
        });
    }
    if p == 0.0 {
        return Err(GcodeError::UnsupportedCode {
            line,
            code: "G10 L2 P0".to_string(),
            reason: "the external work offset (P0) is not read; P1 to P6 (G54 to G59) are read".to_string(),
        });
    }
    let row = WorkOffset::ALL.iter().copied().find(|w| f64::from(w.number()) == p);
    row.ok_or_else(|| GcodeError::UnsupportedCode {
        line,
        code: format!("G10 L2 P{p}"),
        reason: format!(
            "P{p} is outside the work offset table: P1 to P6 (G54 to G59) are read; \
             the extended offsets (G54.1) and G59.1 to G59.3 are not read"
        ),
    })
}

fn not_read_reason(l: u32) -> String {
    let what = match l {
        20 => "the extended work offsets (G54.1) are not read",
        1 | 10..=13 => "tool offset data is not read",
        _ => "this L value is not read",
    };
    format!("only G10 L2 (the origin of G54 to G59) is read; {what}")
}
