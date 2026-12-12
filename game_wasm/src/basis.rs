use crate::linalg::Vec2;

/// Matriks 2×2 dengan vektor a dan b sebagai kolom - Todo1
pub fn determinant(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

/// Dua kolom membentang R² jika determinannya tidak mendekati nol - Todo2
pub fn spans_plane(a: Vec2, b: Vec2) -> bool {
    determinant(a, b).abs() > 1e-6
}

/// Koordinat target dalam basis terurut (a, b) - Todo3
pub fn coordinates_in_basis(a: Vec2, b: Vec2, target: Vec2) -> Option<Vec2> {
    if !spans_plane(a, b) {
        return None;
    }
    let det = determinant(a, b);
    // Aturan Cramer untuk Bc = target (dengan B = [a b])
    let c1 = (target.x * b.y - target.y * b.x) / det;
    let c2 = (a.x * target.y - a.y * target.x) / det;
    Some(Vec2::new(c1, c2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependent_vectors_do_not_span_the_plane() {
        let a = Vec2::new(2.0, -1.0);
        let b = Vec2::new(6.0, -3.0);
        assert_eq!(determinant(a, b), 0.0);
        assert!(!spans_plane(a, b));
        assert_eq!(coordinates_in_basis(a, b, Vec2::new(5.0, 1.0)), None);
        assert!(!spans_plane(Vec2::new(1.0, 0.0), Vec2::new(1.0, 5e-7)));
    }

    #[test]
    fn coordinates_follow_the_column_order() {
        let a = Vec2::new(2.0, 1.0);
        let b = Vec2::new(3.0, 2.0);
        let target = Vec2::new(5.0, 1.0);
        assert_eq!(determinant(a, b), 1.0);
        assert!(spans_plane(a, b));
        assert_eq!(
            coordinates_in_basis(a, b, target),
            Some(Vec2::new(7.0, -3.0))
        );
        assert_eq!(
            coordinates_in_basis(b, a, target),
            Some(Vec2::new(-3.0, 7.0))
        );
        assert_eq!(
            coordinates_in_basis(
                Vec2::new(2.0, 0.0),
                Vec2::new(0.0, 4.0),
                Vec2::new(1.0, -3.0)
            ),
            Some(Vec2::new(0.5, -0.75)),
        );
    }
}
