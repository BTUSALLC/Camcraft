//! Conservative stock covers follow the convex-hull contract and our original fixtures.
//! Gate map: covers camcraft_geometry::geometry::stock_cover, camcraft_geometry::geo2d.

use camcraft_geometry::geo2d::Point2;
use camcraft_geometry::geometry::{Point3, Triangle, cube, stock_cover};

#[test]
fn cover_contains_every_vertex_including_subgrid_thin_flange() {
    let column = cube(Point3::new(-1.0, -1.0, 0.0), Point3::new(1.0, 1.0, 16.0));
    let flange = cube(
        Point3::new(-130.0000004, -129.9999996, 7.0),
        Point3::new(129.9999996, 130.0000004, 7.1),
    );
    let facets: Vec<_> = column
        .facets
        .iter()
        .chain(flange.facets.iter())
        .copied()
        .collect();
    let cover = stock_cover::footprint(Some(&facets), &[], |f| f.to_vec()).expect("complete cover");
    for point in facets.iter().flat_map(|f| [f.a, f.b, f.c]) {
        assert!(
            cover.contains(Point2::new(point.x, point.y)),
            "vertex outside cover: {point:?}"
        );
    }
}

#[test]
fn invalid_or_unrepresentable_chosen_stock_fails_closed() {
    let valid = cube(Point3::new(-1.0, -1.0, 0.0), Point3::new(1.0, 1.0, 1.0))
        .facets
        .to_vec();
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for axis in 0..3 {
            let mut bad = valid.clone();
            match axis {
                0 => bad[0].a.x = value,
                1 => bad[0].a.y = value,
                _ => bad[0].a.z = value,
            }
            assert!(stock_cover::footprint(Some(&bad), &valid, |f| f.to_vec()).is_none());
        }
    }
    let beyond_grid = cube(
        Point3::new(1.0e12, 0.0, 0.0),
        Point3::new(1.0e12 + 1.0, 1.0, 1.0),
    )
    .facets
    .to_vec();
    assert!(stock_cover::footprint(Some(&beyond_grid), &valid, |f| f.to_vec()).is_none());
    let pad_crosses_limit = cube(
        Point3::new(1.0e12 - 1.0, 0.0, 0.0),
        Point3::new(1.0e12 - 0.001, 1.0, 1.0),
    )
    .facets
    .to_vec();
    assert!(stock_cover::footprint(Some(&pad_crosses_limit), &valid, |f| f.to_vec()).is_none());
    assert!(stock_cover::footprint(Some(&[]), &valid, |f| f.to_vec()).is_none());
    let point = Point3::new(1.0, 2.0, 3.0);
    assert!(
        stock_cover::footprint(Some(&[Triangle::new(point, point, point)]), &valid, |f| f
            .to_vec())
        .is_none()
    );
}

#[test]
fn stock_is_transformed_and_invalid_transform_fails_closed() {
    let stock = cube(Point3::new(-1.0, -1.0, 0.0), Point3::new(1.0, 1.0, 1.0))
        .facets
        .to_vec();
    let transformed = cube(Point3::new(9.0, 19.0, 0.0), Point3::new(11.0, 21.0, 1.0))
        .facets
        .to_vec();
    let cover = stock_cover::footprint(Some(&stock), &[], |_| transformed.clone())
        .expect("transformed cover");
    assert!(cover.contains(Point2::new(10.0, 20.0)));
    assert!(!cover.contains(Point2::new(0.0, 0.0)));
    let mut bad = transformed;
    bad[0].a.z = f64::NAN;
    assert!(stock_cover::footprint(Some(&stock), &[], |_| bad).is_none());
}

#[test]
fn absent_stock_uses_material_without_applying_stock_transform() {
    let material = cube(Point3::new(-1.0, -1.0, 0.0), Point3::new(1.0, 1.0, 1.0))
        .facets
        .to_vec();
    let cover = stock_cover::footprint(None, &material, |_| panic!("no stock to transform"))
        .expect("material cover");
    assert!(cover.contains(Point2::new(0.0, 0.0)));
    let mut invalid = material;
    invalid[0].a.z = f64::NAN;
    assert!(stock_cover::footprint(None, &invalid, |_| panic!("no stock to transform")).is_none());
}
