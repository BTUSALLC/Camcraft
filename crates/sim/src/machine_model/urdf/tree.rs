//! The link tree of a URDF document (#3640): the links in parent-first
//! order, each with the joint that joins it to its parent.
//!
//! Provenance: the tree rule of the public URDF XML specification (one
//! root link; each other link is the child of one joint); a breadth-first
//! walk (any algorithms text).

use std::collections::HashMap;

use super::doc::UrdfDoc;

/// One link in parent-first order.
#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    /// The index of the link in [`UrdfDoc::links`].
    pub link: usize,
    /// The index in [`UrdfDoc::joints`] of the joint to its parent;
    /// `None` on the root.
    pub joint: Option<usize>,
    /// The position of the parent in the order; `None` on the root.
    pub parent: Option<usize>,
}

fn err(why: String) -> String {
    format!("machine model: URDF {why}")
}

/// The links of `doc` in parent-first order.
pub(super) fn order(doc: &UrdfDoc) -> Result<Vec<Node>, String> {
    let mut by_name: HashMap<&str, usize> = HashMap::with_capacity(doc.links.len());
    for (i, l) in doc.links.iter().enumerate() {
        by_name.entry(l.name.as_str()).or_insert(i);
    }
    // The (parent, child) link of each joint.
    let mut ends = Vec::with_capacity(doc.joints.len());
    for j in &doc.joints {
        let find = |name: &str, which: &str| {
            by_name
                .get(name)
                .copied()
                .ok_or_else(|| err(format!("joint {}: the {which} link {name} is not a <link> of the file", j.name)))
        };
        ends.push((find(&j.parent, "parent")?, find(&j.child, "child")?));
    }
    let mut is_child = vec![false; doc.links.len()];
    for &(_, c) in &ends {
        is_child[c] = true;
    }
    let Some(root) = is_child.iter().position(|c| !c) else {
        return Err(err("file: no root link".to_owned()));
    };
    let mut out = vec![Node { link: root, joint: None, parent: None }];
    let mut seen = vec![false; doc.links.len()];
    seen[root] = true;
    let mut at = 0;
    while let Some(node) = out.get(at).copied() {
        for (j, &(p, c)) in ends.iter().enumerate() {
            if p == node.link && !seen[c] {
                seen[c] = true;
                out.push(Node { link: c, joint: Some(j), parent: Some(at) });
            }
        }
        at += 1;
    }
    Ok(out)
}
