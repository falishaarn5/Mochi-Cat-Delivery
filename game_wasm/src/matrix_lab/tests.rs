use super::*;

fn approx(actual: &[f64], expected: &[f64]) {
    assert_eq!(actual.len(), expected.len());
    for (&a, &b) in actual.iter().zip(expected) {
        assert!((a - b).abs() <= EPS, "{a} differs from {b}");
    }
}
#[test]
fn rectangular_product_transpose_and_access() {
    let mut a = Matrix::new(2, 3, vec![2., 3., 1., 4., 5., 7.]);
    a.set(0, 2, -1.);
    assert_eq!(a.get(0, 2), -1.);
    let t = a.transpose();
    assert_eq!((t.rows, t.cols), (3, 2));
    approx(&t.data, &[2., 4., 3., 5., -1., 7.]);
    let p = a.multiply(&Matrix::new(3, 1, vec![1., -2., 3.])).unwrap();
    assert_eq!((p.rows, p.cols), (2, 1));
    approx(&p.data, &[-7., 15.]);
    assert!(a.multiply(&a).is_none());
    assert!(a.det_obe().is_none());
    assert!(a.inverse_gauss_jordan().is_none());
}
#[test]
fn determinant_accounts_for_row_swaps_and_singularity() {
    for (data, det) in [(vec![0., 3., 4., 2.], -12.), (vec![1., 2., 3., 6.], 0.)] {
        approx(&[Matrix::new(2, 2, data).det_obe().unwrap()], &[det]);
    }
    let a = Matrix::new(3, 3, vec![1., 2., 3., 0., 4., 5., 1., 0., 6.]);
    approx(&[a.det_obe().unwrap()], &[22.]);
}
#[test]
fn inverse_satisfies_identity_using_independent_product() {
    let a = Matrix::new(3, 3, vec![0., 1., 2., 1., 2., 1., 2., 0., 1.]);
    let inv = a.inverse_gauss_jordan().unwrap();
    assert_eq!((inv.rows, inv.cols), (3, 3));
    for i in 0..3 {
        for j in 0..3 {
            let product = (0..3)
                .map(|k| a.data[i * 3 + k] * inv.data[k * 3 + j])
                .sum();
            approx(&[product], &[if i == j { 1. } else { 0. }]);
        }
    }
    assert!(Matrix::new(2, 2, vec![0., 1., 0., 2.])
        .inverse_gauss_jordan()
        .is_none());
}
#[test]
fn rank_and_nullity_include_free_columns() {
    for (a, expected) in [
        (
            Matrix::new(2, 4, vec![0., 1., 2., 0., 0., 0., 1., 3.]),
            (2, 2),
        ),
        (Matrix::new(3, 2, vec![0.; 6]), (0, 2)),
    ] {
        assert_eq!(a.rank_and_nullity(), expected);
    }
}
#[test]
fn nonhomogeneous_unique_infinite_inconsistent() {
    let a = Matrix::new(3, 2, vec![0., 1., 1., 2., 2., 0.]);
    let NonHomogenSolution::Unique(x) = solve_spl_non_homogen(&a, &[3., 8., 4.]) else {
        panic!("expected unique")
    };
    approx(&x, &[2., 3.]);
    let b = Matrix::new(2, 3, vec![0., 1., 1., 0., 2., 2.]);
    assert_eq!(
        solve_spl_non_homogen(&b, &[4., 8.]),
        NonHomogenSolution::Infinite
    );
    assert_eq!(
        solve_spl_non_homogen(&b, &[4., 7.]),
        NonHomogenSolution::Inconsistent
    );
}
#[test]
fn homogeneous_witness_is_nonzero_and_has_zero_residual() {
    let a = Matrix::new(2, 3, vec![1., 3., 0., 0., 1., 2.]);
    let HomogenSolution::NonTrivial(v) = solve_spl_homogen(&a) else {
        panic!("expected kernel vector")
    };
    assert_eq!(v.len(), 3);
    assert!(v.iter().any(|x| x.abs() > EPS));
    approx(&[v[0] + 3. * v[1], v[1] + 2. * v[2]], &[0., 0.]);
    assert_eq!(
        solve_spl_homogen(&Matrix::new(2, 2, vec![0., 2., 1., 1.])),
        HomogenSolution::TrivialOnly
    );
}
#[test]
fn cross_product_has_orientation_and_is_orthogonal() {
    let a = [1., -2., 3.];
    let b = [4., 1., 2.];
    let c = cross_product_3d(a, b);
    approx(&c, &[-7., 10., 9.]);
    for v in [a, b] {
        approx(&[v.iter().zip(c).map(|(x, y)| x * y).sum()], &[0.]);
    }
    approx(&cross_product_3d(a, a), &[0.; 3]);
}

#[test]
fn one_by_one_matrix_operations_are_correct() {
    let a = Matrix::new(1, 1, vec![4.]);
    let b = Matrix::new(1, 1, vec![3.]);

    let product = a.multiply(&b).unwrap();
    assert_eq!((product.rows, product.cols), (1, 1));
    approx(&product.data, &[12.]);

    let transposed = a.transpose();
    assert_eq!((transposed.rows, transposed.cols), (1, 1));
    approx(&transposed.data, &[4.]);

    let determinant = a.det_obe().unwrap();
    approx(&[determinant], &[4.]);

    let inverse = a.inverse_gauss_jordan().unwrap();
    assert_eq!((inverse.rows, inverse.cols), (1, 1));
    approx(&inverse.data, &[0.25]);
}

#[test]
fn cross_product_basis_anticommutative_and_panel_b3() {
    let i = [1., 0., 0.];
    let j = [0., 1., 0.];
    let k = [0., 0., 1.];
    approx(&cross_product_3d(i, j), &k);
    approx(&cross_product_3d(j, i), &[0., 0., -1.]);

    let a = [2., -1., 3.];
    let b = [1., 4., -2.];
    let ab = cross_product_3d(a, b);
    let ba = cross_product_3d(b, a);
    approx(&ab, &[-10., 7., 9.]);
    approx(&ba, &[10., -7., -9.]);
}

#[test]
fn rank_and_nullity_theorem_and_panel_b4() {
    let b4 = Matrix::new(2, 3, vec![1., 2., -1., 2., 4., -2.]);
    let (rank, nullity) = b4.rank_and_nullity();
    assert_eq!((rank, nullity), (1, 2));
    assert_eq!(rank + nullity, b4.cols);

    let eye = Matrix::new(3, 3, vec![1., 0., 0., 0., 1., 0., 0., 0., 1.]);
    let (r_id, n_id) = eye.rank_and_nullity();
    assert_eq!((r_id, n_id), (3, 0));
    assert_eq!(r_id + n_id, eye.cols);
}