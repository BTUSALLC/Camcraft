//! The turning chain a setup's machine states (#1973): the rotaries that
//! turn the work, as the `.mch` tree nests them (`kinematics.default.
//! parts`, read into `AxisLimits.parent` by #1962) - a table-table
//! trunnion's A cradle carrying its C platter - with each line where the
//! machine file puts it and the track the post's own solver
//! (`camcraft_post::kinematics`, #1965) runs a path along. The fixture
//! laws judge the fixed steel through it (`verify::Workholding::chain`)
//! and the index-swing clauses read the work's sweep about the real A
//! line (`posting::swing_chain`).
//!
//! The laws:
//! - **Who is a chain.** Two work-turning rotaries (no `head` below
//!   either) where the second states the first as its `parent`. One
//!   work-turning rotary, or two that do not nest, are not a chain: the
//!   one-line laws keep them, word for word. A chain of three or more is
//!   refused as not judged, by name.
//! - **Where the lines stand.** The setup law of the 3+2 post (the
//!   machine's AC section, `assets/posts/mach4.cps`, and the solver's
//!   `work_datum = A pivot + C offset`): the WCS origin sits on the C
//!   line at the platter's centre with every joint at zero, and the A
//!   line stands at the WCS origin less the child's stated `offset` (the
//!   C centre from the A pivot). The A `pivot` itself is a machine-frame
//!   position that this frame never needs. An unstated child `offset` is
//!   named not judged - never read as zero.
//! - **Which turn.** The post's solver picks the branch and the C
//!   winding (`AcSolver`: the stated travel, zero offsets, rollover and
//!   sign convention, the least weighted turn from the pose held). A
//!   pose along the C line (upright) leaves C free: it is read at C's
//!   kinematic zero, where the 3+2 post stands an upright section.
//! - **The sign.** A command `cmd` turns the work by `s (cmd - zero)`
//!   right-handed about the stated direction, `s` +1 for `table_rh` and
//!   -1 for `tool_rh` (the solver's `forward_machine`); two links stating
//!   different conventions are named not judged.
//!
//! Provenance: rigid motion about fixed lines (Craig, "Introduction to
//! Robotics"); RS-274 / ISO 841 rotary addresses and sign senses; our own
//! `.mch` grammar (`assets/machines/AGENTS.md`). No vendor source.

use camcraft_post::kinematics::{
    solve_path, AcSolver, AcTrunnionConfig, PathMove, PathOptions, RotaryAxisConfig, RotarySignConvention,
};

use crate::cl::{MoveKind, Toolpath};
use crate::geometry::Point3;
use crate::machine::{AxisLimits, Machine, RotarySignConvention as MchSign};
use crate::posting::index_swing::{rotary_line, RotaryLine};
use crate::verify::{ChainLink, ChainSpan, RotaryAxis, TurningChain};

/// A pose this close to the C line (sine of the angle) is upright: the
/// solver's own pole tolerance.
const POLE_SIN: f64 = 1e-6;
/// Chord tolerance (mm) the track's stretches keep on the part.
const CHORD_MM: f64 = 0.01;

/// What a machine states about its work-turning chain.
#[derive(Clone, Debug)]
pub enum ChainRead {
    /// No two nested work-turning rotaries: the one-line laws judge.
    None,
    /// A chain whose numbers cannot be read: why, naming the key.
    Unstated(String),
    /// The chain, ready to judge.
    Chain(Box<ChainMachine>),
}

/// A two-link chain as the machine file states it.
#[derive(Clone, Debug)]
pub struct ChainMachine {
    /// The parent (the A cradle) and the child it carries (the C platter).
    pub root: AxisLimits,
    pub child: AxisLimits,
    /// The unit directions of the two lines.
    pub root_dir: [f64; 3],
    pub child_dir: [f64; 3],
    /// The child's stated offset from the parent's pivot, mm.
    pub offset: [f64; 3],
    /// The post's solver configuration (part origin at the C centre).
    pub cfg: AcTrunnionConfig,
}

fn unit(d: [f64; 3]) -> Option<[f64; 3]> {
    let n = d[0].hypot(d[1]).hypot(d[2]);
    (n.is_finite() && n > 0.0).then(|| [d[0] / n, d[1] / n, d[2] / n])
}

/// The rotary's direction: its stated vector, else its RS-274 letter's.
fn dir_of(a: &AxisLimits) -> Option<[f64; 3]> {
    match (a.axis, rotary_line(a)) {
        (Some(d), _) => unit(d),
        (None, RotaryLine::Horizontal(u)) => Some(u),
        (None, RotaryLine::Vertical) => Some([0.0, 0.0, 1.0]),
        _ => None,
    }
}

/// The nested pair (parent, child) among `axes`' work-turning rotaries:
/// Ok(None) when none nest, Err when more than two rotaries turn the
/// work and some nest (a chain this reading does not judge).
fn nested<'a>(axes: impl IntoIterator<Item = &'a AxisLimits>) -> Result<Option<(&'a AxisLimits, &'a AxisLimits)>, ()> {
    let turning: Vec<&AxisLimits> = axes.into_iter().filter(|a| a.rotary && a.turns_part == Some(true)).collect();
    let pairs: Vec<(&AxisLimits, &AxisLimits)> = turning
        .iter()
        .filter_map(|c| {
            let p = c.parent.as_deref()?;
            turning.iter().find(|a| a.name == p).map(|a| (*a, *c))
        })
        .collect();
    match pairs.as_slice() {
        [] => Ok(None),
        [(r, c)] if turning.len() == 2 => Ok(Some((*r, *c))),
        _ => Err(()),
    }
}

/// Where the lines of the nested work-turning rotaries among `axes` meet,
/// in the world frame of a setup whose WCS origin is `wcs` - the one
/// point every turn of the chain keeps its distance from (the first
/// traverse's sphere, #3084). None when no two rotaries nest or the child
/// states no offset: the first traverse's own law (#3084, #3127) keeps
/// those, as before. Err (why) when a line is unknown or the lines miss.
#[must_use]
pub fn meeting_point(axes: &[AxisLimits], wcs: [f64; 3]) -> Option<Result<Point3, String>> {
    let (root, child) = nested(axes).ok().flatten()?;
    let o = child.offset?;
    let (Some(u), Some(k)) = (dir_of(root), dir_of(child)) else {
        return Some(Err(format!("{} or {} states no axis line", root.name, child.name)));
    };
    // The A line through wcs - o along u meets the C line through wcs
    // along k where the offset has no part across both (u x k).
    let n = [u[1] * k[2] - u[2] * k[1], u[2] * k[0] - u[0] * k[2], u[0] * k[1] - u[1] * k[0]];
    let nn = n[0].hypot(n[1]).hypot(n[2]);
    let miss = if nn > 1e-12 { (o[0] * n[0] + o[1] * n[1] + o[2] * n[2]).abs() / nn } else { f64::INFINITY };
    if !(miss.is_finite() && miss <= 1e-6) {
        return Some(Err(format!("the {} and {} lines do not meet", root.name, child.name)));
    }
    // The point of the C line wcs + t k on the A line: (t k + o) x u = 0.
    let (ku, ou) = (k[0] * u[0] + k[1] * u[1] + k[2] * u[2], o[0] * u[0] + o[1] * u[1] + o[2] * u[2]);
    let t = (ou * ku - (o[0] * k[0] + o[1] * k[1] + o[2] * k[2])) / (1.0 - ku * ku);
    let x = Point3::new(wcs[0] + t * k[0], wcs[1] + t * k[1], wcs[2] + t * k[2]);
    Some(if x.is_finite() { Ok(x) } else { Err("the lines meet nowhere that can be stated".into()) })
}

/// The machine's work-turning chain ([`ChainRead`]).
#[must_use]
pub fn chain_of(m: &Machine) -> ChainRead {
    let (root, child) = match nested(m.rotary_axes()) {
        Ok(None) => return ChainRead::None,
        Ok(Some(pair)) => pair,
        Err(()) => {
            return ChainRead::Unstated(format!(
                "{} turns the work on a chain of more than two rotaries, which is not judged",
                m.model
            ));
        }
    };
    let Some(offset) = child.offset else {
        return ChainRead::Unstated(format!(
            "{}'s rotary {} states no offset from {}'s pivot, so where {} stands from the work is unknown",
            m.model, child.name, root.name, root.name
        ));
    };
    let (Some(root_dir), Some(child_dir)) = (dir_of(root), dir_of(child)) else {
        return ChainRead::Unstated(format!("{} states no axis vector for {} or {}", m.model, root.name, child.name));
    };
    let (rs, cs) = (m.effective_sign_convention(Some(root)), m.effective_sign_convention(Some(child)));
    if rs != cs {
        return ChainRead::Unstated(format!(
            "{}'s rotaries {} and {} state different sign conventions",
            m.model, root.name, child.name
        ));
    }
    let rotary = |a: &AxisLimits, d: [f64; 3]| RotaryAxisConfig {
        name: a.name.clone(),
        axis: d,
        travel: a.travel,
        zero_offset_deg: a.zero_offset.unwrap_or(0.0),
        rollover: a.rollover.unwrap_or(false),
        // The machine-level `sign` below: the two links state the same one.
        sign: None,
    };
    let cfg = AcTrunnionConfig {
        a: rotary(root, root_dir),
        c: rotary(child, child_dir),
        a_pivot: [0.0; 3],
        c_offset: offset,
        work_datum: offset,
        sign: match rs {
            MchSign::TableRh => RotarySignConvention::TableRightHand,
            MchSign::ToolRh => RotarySignConvention::ToolRightHand,
        },
        ..AcTrunnionConfig::default()
    };
    if let Err(e) = AcSolver::new(&cfg) {
        return ChainRead::Unstated(format!("{}'s {}-{} chain cannot be solved: {e}", m.model, root.name, child.name));
    }
    ChainRead::Chain(Box::new(ChainMachine {
        root: root.clone(),
        child: child.clone(),
        root_dir,
        child_dir,
        offset,
        cfg,
    }))
}

impl ChainMachine {
    /// The chain's links in the world frame of a setup whose WCS origin
    /// is `wcs`: the A line at the origin less the child's offset, the C
    /// line through the origin.
    #[must_use]
    pub fn links(&self, wcs: [f64; 3]) -> Vec<ChainLink> {
        let o = self.offset;
        vec![
            ChainLink {
                name: self.root.name.clone(),
                line: RotaryAxis { origin: Point3::new(wcs[0] - o[0], wcs[1] - o[1], wcs[2] - o[2]), dir: self.root_dir },
            },
            ChainLink {
                name: self.child.name.clone(),
                line: RotaryAxis { origin: Point3::new(wcs[0], wcs[1], wcs[2]), dir: self.child_dir },
            },
        ]
    }

    /// The physical turn (radians, right-handed about the stated
    /// direction) a command of `deg` on link `i` makes.
    #[must_use]
    pub fn physical(&self, i: usize, deg: f64) -> f64 {
        let zero = if i == 0 { self.cfg.a.zero_offset_deg } else { self.cfg.c.zero_offset_deg };
        self.cfg.sign.factor() * (deg - zero).to_radians()
    }

    /// Whether a unit pose lies along the C line (C free).
    fn at_pole(&self, a: [f64; 3]) -> bool {
        let c = self.child_dir;
        let x = [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]];
        x[0].hypot(x[1]).hypot(x[2]) <= POLE_SIN
    }

    /// The command A the first leaning move of `path` asks for (degrees),
    /// by the post's solver; 0 when nothing leans or it cannot be solved.
    #[must_use]
    pub fn first_index(&self, path: &Toolpath) -> f64 {
        let Some(a) = path.moves.iter().find_map(|m| m.axis.filter(|a| !self.at_pole(*a))) else { return 0.0 };
        AcSolver::new(&self.cfg)
            .and_then(|mut s| {
                s.solve_pose(camcraft_post::kinematics::PartPose { tip: [0.0; 3], axis: a }, Default::default())
            })
            .map_or(0.0, |p| p.a_deg)
    }

    /// The track the post's solver runs `path` (world frame, WCS origin
    /// `wcs`) along: every move that leans at either end, as solved
    /// stretches. Moves upright at both ends stand at kinematic zero
    /// (the frames agree) and are left to the path-frame laws. Err names
    /// the solver's refusal.
    pub fn track(&self, path: &Toolpath, wcs: [f64; 3]) -> Result<Vec<ChainSpan>, String> {
        let (moves, owner) = self.path_moves(path, wcs);
        let solved = solve_path(&self.cfg, &moves, &PathOptions::default()).map_err(|e| e.to_string())?;
        let mut out = Vec::with_capacity(solved.len());
        for s in solved {
            let Some(&(at, leans)) = owner.get(s.source_index) else { continue };
            if !leans {
                continue;
            }
            let joints = |p: &camcraft_post::kinematics::MachinePose, axis: [f64; 3]| {
                let c = if self.at_pole(axis) { 0.0 } else { self.physical(1, p.c_deg) };
                vec![self.physical(0, p.a_deg), c]
            };
            let tip = |t: [f64; 3]| Point3::new(t[0] + wcs[0], t[1] + wcs[1], t[2] + wcs[2]);
            out.push(ChainSpan {
                at,
                tip: [tip(s.tip_from), tip(s.tip_to)],
                axis: [s.axis_from, s.axis_to],
                joints: [joints(&s.from, s.axis_from), joints(&s.to, s.axis_to)],
            });
        }
        Ok(out)
    }

    /// The path as the solver's straight moves (arcs as their chords),
    /// each with its owner move and whether that move leans.
    fn path_moves(&self, path: &Toolpath, wcs: [f64; 3]) -> (Vec<PathMove>, Vec<(usize, bool)>) {
        let rel = |p: Point3| [p.x - wcs[0], p.y - wcs[1], p.z - wcs[2]];
        let mut held = path.moves.first().and_then(|m| m.axis).unwrap_or([0.0, 0.0, 1.0]);
        let (mut out, mut owner) = (Vec::new(), Vec::new());
        for (i, m) in path.moves.iter().enumerate() {
            let (a0, a1) = (held, m.axis.unwrap_or(held));
            held = a1;
            let leans = !(self.at_pole(a0) && self.at_pole(a1));
            let chords = m.segments3(CHORD_MM);
            let n = chords.len().max(1) as f64;
            for (k, (p, q)) in chords.iter().enumerate() {
                let lerp = |t: f64| unit([0, 1, 2].map(|j| a0[j] + (a1[j] - a0[j]) * t)).unwrap_or(a1);
                let (f, t) = (rel(*p), rel(*q));
                let (from_axis, to_axis) = (lerp(k as f64 / n), lerp((k + 1) as f64 / n));
                let retract = m.kind == MoveKind::Rapid
                    && t[2] - f[2] > 1e-6
                    && (t[0] - f[0]).hypot(t[1] - f[1]) <= 1e-6
                    && from_axis == to_axis;
                out.push(PathMove { kind: m.kind, from_tip: f, to_tip: t, from_axis, to_axis, feed: m.feed, safe_retract: retract });
                owner.push((i, leans));
            }
        }
        (out, owner)
    }

    /// The chain with the track of `path` (world frame, WCS origin `wcs`);
    /// a path the solver refuses gets no track (its fixed steel keeps
    /// the path-frame verdict - the post refuses that path by name).
    #[must_use]
    pub fn turning(&self, path: &Toolpath, wcs: [f64; 3]) -> TurningChain {
        TurningChain { links: self.links(wcs), track: self.track(path, wcs).unwrap_or_default() }
    }
}
