//! The bodies of one URDF link (#3640): each `<collision>` shape (or, when
//! the link states none, each `<visual>` shape, with a named note) as
//! closed outward triangles in the link frame, in mm.
//!
//! Provenance: the `<geometry>` shapes of the public URDF XML
//! specification (box, cylinder along z, sphere, mesh with scale, each
//! centred on its `<origin>`); meshes read with the STL and OBJ readers of
//! `camcraft-geometry`; the closed-mesh law of `crate::fixture_mesh`
//! (Botsch et al., "Polygon Mesh Processing", 2010).

use std::path::Path;

use camcraft_geometry::mesh_read::{obj, stl};

use super::doc::{UrdfGeometry, UrdfLink, UrdfShape};
use super::MM_PER_M;
use crate::fixture_mesh::{FixtureMesh, MAX_MESH_TRIS};
use crate::geometry::{Point3, Triangle};
use crate::machine_model::pose::Frame;
use crate::machine_model::shape;
use crate::machine_model::{Body, BodyKind, BodySource};

fn err(link: &str, why: String) -> String {
    format!("machine model: URDF link {link}: {why}")
}

/// The triangles of a mesh file, vertices scaled by `scale` and by
/// [`MM_PER_M`]. A mesh that cannot be read or that is not one closed
/// 2-manifold surface refuses by the link and the file name.
fn mesh(link: &str, filename: &str, scale: [f64; 3], base_dir: &Path) -> Result<Vec<Triangle>, String> {
    let ext = Path::new(filename).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    let path = base_dir.join(filename);
    let read = match ext.as_deref() {
        Some("stl") => stl::parse_file(&path),
        Some("obj") => std::fs::read(&path).map_err(Into::into).and_then(|bytes| obj::parse(&bytes)),
        _ => {
            return Err(err(
                link,
                format!("mesh {filename}: the format is not supported (supported: .stl, .obj, or an inline <box>, <cylinder> or <sphere>)"),
            ))
        }
    };
    let mesh = read.map_err(|e| err(link, format!("mesh {filename} cannot be read ({e})")))?;
    if mesh.facets.len() > MAX_MESH_TRIS {
        return Err(err(link, format!("mesh {filename} has {} facets, over {MAX_MESH_TRIS}", mesh.facets.len())));
    }
    FixtureMesh::build(&mesh.facets).map_err(|e| err(link, format!("mesh {filename} is refused: {e}")))?;
    let at = |p: Point3| {
        Point3::new(p.x * scale[0] * MM_PER_M, p.y * scale[1] * MM_PER_M, p.z * scale[2] * MM_PER_M)
    };
    Ok(mesh.facets.iter().map(|t| Triangle::new(at(t.a), at(t.b), at(t.c))).collect())
}

/// The triangles of one shape, in the frame of its `<origin>` (mm).
fn shape_triangles(link: &str, s: &UrdfShape, base_dir: &Path) -> Result<Vec<Triangle>, String> {
    let half = 0.5 * MM_PER_M;
    Ok(match s {
        UrdfShape::Box { size } => {
            let dirs = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            shape::block([0.0; 3], dirs, size.map(|v| v * half))
        }
        UrdfShape::Cylinder { radius, length } => {
            shape::cylinder(radius * MM_PER_M, -length * half, length * half)
        }
        UrdfShape::Sphere { radius } => shape::sphere(radius * MM_PER_M),
        UrdfShape::Mesh { filename, scale } => mesh(link, filename, *scale, base_dir)?,
    })
}

/// One body: the shape placed at its `<origin>` in the link frame.
fn body(link: &UrdfLink, part: usize, g: &UrdfGeometry, base_dir: &Path) -> Result<Body, String> {
    let rpy = g.origin.rpy.map(f64::to_degrees);
    let frame = Frame::origin(g.origin.xyz.map(|v| v * MM_PER_M), rpy);
    let at = |p: Point3| {
        let [x, y, z] = frame.apply([p.x, p.y, p.z]);
        Point3::new(x, y, z)
    };
    let triangles = shape_triangles(&link.name, &g.shape, base_dir)?
        .iter()
        .map(|t| Triangle::new(at(t.a), at(t.b), at(t.c)))
        .collect();
    Ok(Body { part, part_id: link.name.clone(), kind: BodyKind::Link, source: BodySource::Urdf, triangles })
}

/// The bodies of `link` (part `part`): its `<collision>` shapes first;
/// with none, its `<visual>` shapes and a named note; with neither, no
/// body and a named note.
pub(super) fn bodies(link: &UrdfLink, part: usize, base_dir: &Path, notes: &mut Vec<String>) -> Result<Vec<Body>, String> {
    let name = &link.name;
    let shapes = if !link.collisions.is_empty() {
        &link.collisions
    } else if !link.visuals.is_empty() {
        notes.push(format!(
            "machine model: URDF link {name}: no <collision> is stated; the <visual> geometry is its body"
        ));
        &link.visuals
    } else {
        notes.push(format!("machine model: URDF link {name}: no <collision> or <visual> is stated; no body is made"));
        return Ok(Vec::new());
    };
    shapes.iter().map(|g| body(link, part, g, base_dir)).collect()
}
