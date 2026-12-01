//! RebaseModelLinks (#3691): a save into another folder keeps each
//! relative model link on the same file. A relative link is read against
//! the folder of the project file (#3686), so after a save into a new
//! folder the same text names a file that is not there. Before such a
//! save, each relative link is written again relative to the new folder;
//! when no relative path joins the two (another drive), the link becomes
//! the absolute path. Absolute links and the recorded digests do not
//! change. One undo step.
//! Provenance: our own command over the app's model links; the path
//! arithmetic is plain component work on `std::path`, no file is read.

use std::path::{Component, Path, PathBuf};

use flecs_ecs::prelude::World;

use crate::commands::{Command, History};
use crate::model;
use crate::schema::ModelSource;

/// One link rewrite: the model, the source before and after.
type Rewrite = (String, ModelSource, ModelSource);

pub struct RebaseModelLinks {
    links: Vec<Rewrite>,
}

/// `path` with `.` dropped and each `..` taking off the part before it,
/// made absolute against the working folder. No file is read.
fn normal(path: &Path) -> PathBuf {
    let abs = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push(c);
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// The link text that names `target` from folder `dir`: a relative path
/// with `/` between parts (read the same on each system), or the absolute
/// path when the two have no common root (another drive).
#[must_use]
pub fn link_from(dir: &Path, target: &Path) -> String {
    let (dir, target) = (normal(dir), normal(target));
    let (d, t): (Vec<Component>, Vec<Component>) = (dir.components().collect(), target.components().collect());
    let roots = |c: &[Component]| c.iter().take_while(|c| matches!(c, Component::Prefix(_) | Component::RootDir)).count();
    let (rd, rt) = (roots(&d), roots(&t));
    if rd != rt || d.get(..rd) != t.get(..rt) {
        return target.to_string_lossy().into_owned();
    }
    let common = d.iter().zip(&t).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".to_owned(); d.len().saturating_sub(common)];
    parts.extend(t.iter().skip(common).map(|c| c.as_os_str().to_string_lossy().into_owned()));
    parts.join("/")
}

impl RebaseModelLinks {
    /// The rewrites a save of the project from `from` (the file it was
    /// opened or last saved as) to `to` needs. `None` when nothing
    /// changes: a project not saved before, the same folder, or no
    /// relative link.
    #[must_use]
    pub fn new(world: &World, from: Option<&Path>, to: &Path) -> Option<Self> {
        let old_dir = normal(from?.parent()?);
        let new_dir = normal(to.parent()?);
        if old_dir == new_dir {
            return None;
        }
        let links: Vec<Rewrite> = model::model_entities(world)
            .into_iter()
            .filter(|(_, e)| !model::is_stock(world, e))
            .filter_map(|(name, e)| {
                let prev = crate::model_source::of(world, &e)?;
                if !Path::new(&prev.path).is_relative() || prev.path.is_empty() {
                    return None;
                }
                let path = link_from(&new_dir, &old_dir.join(&prev.path));
                (path != prev.path).then(|| (name, prev.clone(), ModelSource { path, sha256: prev.sha256 }))
            })
            .collect();
        (!links.is_empty()).then_some(RebaseModelLinks { links })
    }

    /// How many links the command rewrites.
    #[must_use]
    pub fn count(&self) -> usize {
        self.links.len()
    }

    fn write(&self, world: &World, after: bool) {
        for (name, before, next) in &self.links {
            if let Some(e) = model::find_by_name(world, name) {
                crate::model_source::set(world, &e, Some(if after { next } else { before }));
            }
        }
    }
}

impl Command for RebaseModelLinks {
    fn apply(&self, world: &World) {
        self.write(world, true);
    }

    fn invert(&self, world: &World) {
        self.write(world, false);
    }
}

/// The save law of #3691, for each save door (the window, the script and
/// MCP): run the rewrites `from` -> `to` need as one history step, then
/// `save`. A failed save undoes the step, so the links stay right for the
/// project file that is still current. Returns the save's result and the
/// number of links rewritten.
pub fn save_rebased<E>(
    world: &World,
    history: &mut History,
    from: Option<&Path>,
    to: &Path,
    save: impl FnOnce(&World) -> Result<(), E>,
) -> (Result<(), E>, usize) {
    let rebase = RebaseModelLinks::new(world, from, to);
    let count = rebase.as_ref().map_or(0, RebaseModelLinks::count);
    if let Some(cmd) = rebase {
        history.execute(world, cmd);
    }
    let result = save(world);
    if result.is_err() && count > 0 {
        history.undo(world);
    }
    (result, count)
}
