// Polygon-to-bitmap rasterization

use nave_core::tile::bitmap::U32Bitmap;

const EARTH_RADIUS_METRES: f64 = 6_378_137.0;
const MAX_MERCATOR_LAT: f64 = 85.051_128_779_806_6;

fn project_4326_to_3857(lon: f64, lat: f64) -> (f64, f64) {
    let lon_clamped = lon.clamp(-180.0, 180.0);
    let lat_clamped = lat.clamp(-MAX_MERCATOR_LAT, MAX_MERCATOR_LAT);

    let x = EARTH_RADIUS_METRES * lon_clamped.to_radians();
    let y = EARTH_RADIUS_METRES
        * (std::f64::consts::FRAC_PI_4 + lat_clamped.to_radians() / 2.0)
            .tan()
            .ln();
    (x, y)
}

pub(crate) fn rasterize_polygon_into_bitmap(
    polygon: &shapefile::Polygon,
    side: u32,
    tile_width: u32,
    bitmap: &mut U32Bitmap,
    grid_rings: &mut Vec<Vec<(f64, f64)>>,
    intersections: &mut Vec<f64>,
) {
    let bbox = polygon.bbox();
    if bbox.max.y < -MAX_MERCATOR_LAT || bbox.min.y > MAX_MERCATOR_LAT {
        return;
    }

    let tile_width_f = tile_width as f64;
    let half_extent = (side / 2) as f64 * tile_width_f;

    grid_rings.clear();
    let mut min_gx = f64::INFINITY;
    let mut max_gx = f64::NEG_INFINITY;
    let mut min_gy = f64::INFINITY;
    let mut max_gy = f64::NEG_INFINITY;

    for ring in polygon.rings() {
        let points = ring.points();
        if points.len() < 2 {
            continue;
        }

        let mut projected = Vec::with_capacity(points.len());
        for pt in points {
            let (mx, my) = project_4326_to_3857(pt.x, pt.y);
            let gx = (mx + half_extent) / tile_width_f;
            let gy = (my + half_extent) / tile_width_f;
            min_gx = min_gx.min(gx);
            max_gx = max_gx.max(gx);
            min_gy = min_gy.min(gy);
            max_gy = max_gy.max(gy);
            projected.push((gx, gy));
        }
        grid_rings.push(projected);
    }

    if grid_rings.is_empty() {
        return;
    }

    rasterize_grid_rings(
        grid_rings,
        side,
        min_gx,
        max_gx,
        min_gy,
        max_gy,
        bitmap,
        intersections,
    );
}

#[allow(clippy::too_many_arguments)]
fn rasterize_grid_rings(
    grid_rings: &[Vec<(f64, f64)>],
    side: u32,
    min_gx: f64,
    max_gx: f64,
    min_gy: f64,
    max_gy: f64,
    bitmap: &mut U32Bitmap,
    intersections: &mut Vec<f64>,
) {
    let max_idx = (side - 1) as i64;

    for ring in grid_rings {
        for edge in ring.windows(2) {
            mark_segment_tiles(bitmap, side, edge[0].0, edge[0].1, edge[1].0, edge[1].1);
        }
        if let (Some(&first), Some(&last)) = (ring.first(), ring.last()) {
            if first != last {
                mark_segment_tiles(bitmap, side, last.0, last.1, first.0, first.1);
            }
        }
    }

    let min_col = (min_gx.floor() as i64).clamp(0, max_idx) as u32;
    let max_col = (max_gx.floor() as i64).clamp(0, max_idx) as u32;
    let min_row = (min_gy.floor() as i64).clamp(0, max_idx) as u32;
    let max_row = (max_gy.floor() as i64).clamp(0, max_idx) as u32;

    if min_col == max_col && min_row == max_row {
        return;
    }

    for row in min_row..=max_row {
        let y_mid = row as f64 + 0.5;
        intersections.clear();

        for ring in grid_rings {
            for edge in ring.windows(2) {
                push_scanline_intersection(edge[0], edge[1], y_mid, intersections);
            }
            if let (Some(&first), Some(&last)) = (ring.first(), ring.last()) {
                if first != last {
                    push_scanline_intersection(last, first, y_mid, intersections);
                }
            }
        }

        intersections.sort_unstable_by(f64::total_cmp);

        for span in intersections.chunks_exact(2) {
            let col_start = ((span[0] - 0.5).ceil() as i64).clamp(0, max_idx);
            let col_end = ((span[1] - 0.5).floor() as i64).clamp(0, max_idx);
            for col in col_start..=col_end {
                bitmap.set(row * side + col as u32);
            }
        }
    }
}

fn push_scanline_intersection(
    a: (f64, f64),
    b: (f64, f64),
    y_mid: f64,
    intersections: &mut Vec<f64>,
) {
    let (ax, ay) = a;
    let (bx, by) = b;
    if (ay <= y_mid && by > y_mid) || (by <= y_mid && ay > y_mid) {
        let t = (y_mid - ay) / (by - ay);
        intersections.push(ax + t * (bx - ax));
    }
}

fn mark_segment_tiles(
    bitmap: &mut U32Bitmap,
    side: u32,
    mut x0: f64,
    mut y0: f64,
    mut x1: f64,
    mut y1: f64,
) {
    let max_coord = side as f64;
    x0 = x0.clamp(0.0, max_coord);
    y0 = y0.clamp(0.0, max_coord);
    x1 = x1.clamp(0.0, max_coord);
    y1 = y1.clamp(0.0, max_coord);

    let max_idx = (side - 1) as i64;
    let mut col = (x0.floor() as i64).clamp(0, max_idx);
    let mut row = (y0.floor() as i64).clamp(0, max_idx);
    let end_col = (x1.floor() as i64).clamp(0, max_idx);
    let end_row = (y1.floor() as i64).clamp(0, max_idx);

    bitmap.set((row as u32) * side + (col as u32));

    if col == end_col && row == end_row {
        return;
    }

    let dx = x1 - x0;
    let dy = y1 - y0;

    let step_x: i64 = if dx > 0.0 {
        1
    } else if dx < 0.0 {
        -1
    } else {
        0
    };
    let step_y: i64 = if dy > 0.0 {
        1
    } else if dy < 0.0 {
        -1
    } else {
        0
    };

    let mut t_max_x = if step_x > 0 {
        ((col + 1) as f64 - x0) / dx
    } else if step_x < 0 {
        (col as f64 - x0) / dx
    } else {
        f64::INFINITY
    };

    let mut t_max_y = if step_y > 0 {
        ((row + 1) as f64 - y0) / dy
    } else if step_y < 0 {
        (row as f64 - y0) / dy
    } else {
        f64::INFINITY
    };

    let t_delta_x = if step_x != 0 {
        (1.0 / dx).abs()
    } else {
        f64::INFINITY
    };
    let t_delta_y = if step_y != 0 {
        (1.0 / dy).abs()
    } else {
        f64::INFINITY
    };

    let max_steps = (end_col - col).abs() + (end_row - row).abs();
    for _ in 0..max_steps {
        if col == end_col && row == end_row {
            break;
        }
        if t_max_x < t_max_y {
            col += step_x;
            t_max_x += t_delta_x;
        } else {
            row += step_y;
            t_max_y += t_delta_y;
        }
        if col >= 0 && col <= max_idx && row >= 0 && row <= max_idx {
            bitmap.set((row as u32) * side + (col as u32));
        }
    }

    bitmap.set((end_row as u32) * side + (end_col as u32));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rasterize_test_rings(side: u32, rings: Vec<Vec<(f64, f64)>>) -> U32Bitmap {
        let mut bitmap = U32Bitmap::new(side * side);
        let mut intersections = Vec::new();
        let mut min_gx = f64::INFINITY;
        let mut max_gx = f64::NEG_INFINITY;
        let mut min_gy = f64::INFINITY;
        let mut max_gy = f64::NEG_INFINITY;
        for ring in &rings {
            for &(x, y) in ring {
                min_gx = min_gx.min(x);
                max_gx = max_gx.max(x);
                min_gy = min_gy.min(y);
                max_gy = max_gy.max(y);
            }
        }
        rasterize_grid_rings(
            &rings,
            side,
            min_gx,
            max_gx,
            min_gy,
            max_gy,
            &mut bitmap,
            &mut intersections,
        );
        bitmap
    }

    #[test]
    fn concave_l_shape_excludes_empty_bbox_corner() {
        let side = 8;
        let ring = vec![
            (1.2, 1.2),
            (5.8, 1.2),
            (5.8, 2.8),
            (2.8, 2.8),
            (2.8, 5.8),
            (1.2, 5.8),
            (1.2, 1.2),
        ];
        let bitmap = rasterize_test_rings(side, vec![ring]);

        assert!(bitmap.get(1 * side + 1));
        assert!(bitmap.get(2 * side + 4));
        assert!(bitmap.get(4 * side + 2));

        assert!(!bitmap.get(4 * side + 4));
        assert!(!bitmap.get(5 * side + 5));
    }

    #[test]
    fn polygon_with_hole_excludes_pure_hole_interior() {
        let side = 10;
        let outer = vec![(1.2, 1.2), (8.8, 1.2), (8.8, 8.8), (1.2, 8.8), (1.2, 1.2)];
        let hole = vec![(3.2, 3.2), (3.2, 6.8), (6.8, 6.8), (6.8, 3.2), (3.2, 3.2)];
        let bitmap = rasterize_test_rings(side, vec![outer, hole]);

        assert!(bitmap.get(2 * side + 2));
        assert!(bitmap.get(3 * side + 3));
        assert!(!bitmap.get(4 * side + 4));
        assert!(!bitmap.get(5 * side + 5));
    }

    #[test]
    fn tiny_island_inside_single_tile_is_marked() {
        let side = 10;
        let island = vec![(4.4, 4.4), (4.6, 4.4), (4.6, 4.6), (4.4, 4.6), (4.4, 4.4)];
        let bitmap = rasterize_test_rings(side, vec![island]);

        assert!(bitmap.get(4 * side + 4));
        assert!(!bitmap.get(4 * side + 5));
        assert!(!bitmap.get(5 * side + 4));
    }
}
