pub const EPS: f64 = 1e-6;

pub type Mat2 = [[f64; 2]; 2];
pub type Vec3 = [f64; 3];

/// PROGRAM 8 (Minggu 10): Periksa syarat subruang pada sampel.
///
/// `in_set` adalah aturan keanggotaan himpunan bagian dari R^3.
/// Kembalikan `true` hanya jika ketiga syarat terpenuhi pada sampel:
/// 1. vektor nol anggota himpunan,
/// 2. untuk setiap pasangan sampel yang anggota, u + v juga anggota,
/// 3. untuk setiap skalar dan sampel yang anggota, k * u juga anggota.
///
/// Sampel yang bukan anggota diabaikan. Skalar `NaN` atau ±∞ membuat hasil `false`.
/// Hasil `true` hanya berlaku untuk sampel yang diperiksa.

pub fn is_subspace_under_samples(
    in_set: impl Fn(Vec3) -> bool,
    samples: &[Vec3],
    scalars: &[f64],
) -> bool {
    // Semua skalar harus bernilai hingga.
    if scalars.iter().any(|k| !k.is_finite()) {
        return false;
    }

    // Syarat 1: vektor nol harus menjadi anggota himpunan.
    let zero = [0.0, 0.0, 0.0];

    if !in_set(zero) {
        return false;
    }

    // Ambil hanya sampel yang merupakan anggota himpunan.
    let members: Vec<Vec3> = samples
        .iter()
        .copied()
        .filter(|&v| in_set(v))
        .collect();

    // Syarat 2: tertutup terhadap penjumlahan.
    for &u in &members {
        for &v in &members {
            let sum = [
                u[0] + v[0],
                u[1] + v[1],
                u[2] + v[2],
            ];

            if !in_set(sum) {
                return false;
            }
        }
    }

    // Syarat 3: tertutup terhadap perkalian skalar.
    for &u in &members {
        for &k in scalars {
            let scaled = [
                k * u[0],
                k * u[1],
                k * u[2],
            ];

            if !in_set(scaled) {
                return false;
            }
        }
    }

    true
}

/// PROGRAM 10 (Minggu 12): Ortogonalisasi dan normalisasi Gram-Schmidt di R^3.
///
/// Kembalikan `[e1, e2, e3]` yang ortonormal dan menjangkau ruang yang sama
/// dengan vektor input, dengan `e1` sejajar `v1` dan `span(e1, e2) = span(v1, v2)`.
/// Tanda tiap vektor basis bebas.
/// Kembalikan `None` jika ada residual yang normanya <= EPS atau ada masukan
/// yang tidak berhingga.

pub fn gram_schmidt_3d(v1: Vec3, v2: Vec3, v3: Vec3) -> Option<[Vec3; 3]> {
    // Memeriksa seluruh komponen input.
    if v1.iter()
        .chain(v2.iter())
        .chain(v3.iter())
        .any(|x| !x.is_finite())
    {
        return None;
    }

    // Fungsi hasil kali titik.
    let dot = |a: Vec3, b: Vec3| -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    };

    // Fungsi norma vektor.
    let norm = |v: Vec3| -> f64 {
        v[0].hypot(v[1]).hypot(v[2])
    };

    // Normalisasi dengan batas EPS.
    let normalize = |v: Vec3| -> Option<Vec3> {
        let length = norm(v);

        if !length.is_finite() || length <= EPS {
            return None;
        }

        let result = [
            v[0] / length,
            v[1] / length,
            v[2] / length,
        ];

        if result.iter().all(|x| x.is_finite()) {
            Some(result)
        } else {
            None
        }
    };

    // Membentuk basis pertama.
    let e1 = normalize(v1)?;

    // Menghilangkan proyeksi v2 terhadap e1.
    let p21 = dot(v2, e1);

    if !p21.is_finite() {
        return None;
    }

    let u2 = [
        v2[0] - p21 * e1[0],
        v2[1] - p21 * e1[1],
        v2[2] - p21 * e1[2],
    ];

    let e2 = normalize(u2)?;

    // Menghilangkan proyeksi v3 terhadap e1 dan e2.
    let p31 = dot(v3, e1);
    let p32 = dot(v3, e2);

    if !p31.is_finite() || !p32.is_finite() {
        return None;
    }

    let u3 = [
        v3[0] - p31 * e1[0] - p32 * e2[0],
        v3[1] - p31 * e1[1] - p32 * e2[1],
        v3[2] - p31 * e1[2] - p32 * e2[2],
    ];

    let e3 = normalize(u3)?;

    Some([e1, e2, e3])
}

/// PROGRAM 11 (Minggu 13): Transformasi linear pada vektor, T(v) = A v.
///
/// `col0` dan `col1` adalah kolom pertama dan kedua dari A.
pub fn apply_linear_transform(_col0: [f64; 2], _col1: [f64; 2], _v: [f64; 2]) -> [f64; 2] {
    [
        col0[0] * v[0] + col1[0] * v[1],
        col0[1] * v[0] + col1[1] * v[1],
    ]
}

/// Transformasi linear pada ruang matriks 2 x 2, T(M) = A M B.
///
/// `a`, `m`, `b` disimpan baris per baris: `a[0]` adalah baris pertama A.
/// Perkalian dari kiri (A) dan dari kanan (B) keduanya diterapkan.
pub fn apply_matrix_operator(_a: Mat2, _m: Mat2, _b: Mat2) -> Mat2 {
    // Helper untuk perkalian dua matriks 2x2 (row-major)
    let mul = |x: Mat2, y: Mat2| -> Mat2 {
        [
            [
                x[0][0] * y[0][0] + x[0][1] * y[1][0],
                x[0][0] * y[0][1] + x[0][1] * y[1][1],
            ],
            [
                x[1][0] * y[0][0] + x[1][1] * y[1][0],
                x[1][0] * y[0][1] + x[1][1] * y[1][1],
            ],
        ]
    };

    mul(mul(_a, _m), _b)
}

/// MINGGU 14: Nilai eigen matriks 2 x 2 dari persamaan karakteristik.
///
/// `det(A - lambda I) = lambda^2 - tr(A) lambda + det(A) = 0`.
/// Kembalikan `Some((kecil, besar))` terurut menaik. Diskriminan dalam toleransi
/// EPS dianggap nol. Kembalikan `None` jika nilai eigen kompleks atau masukan tak hingga.
pub fn eigenvalues_2x2(_a: Mat2) -> Option<(f64, f64)> {
    todo!("Hitung trace dan determinan, lalu selesaikan persamaan kuadratnya.")
}

/// MINGGU 14: Satu vektor basis ruang eigen untuk `lambda`, yaitu penyelesaian
/// tak nol dari `(A - lambda I) x = 0`.
///
/// Kembalikan `None` jika `lambda` bukan nilai eigen dari A.
/// Kelipatan skalar tak nol dari vektor eigen juga merupakan jawaban yang benar.
pub fn eigenspace_basis_2x2(_a: Mat2, _lambda: f64) -> Option<[f64; 2]> {
    todo!("Bentuk A - lambda I, lalu cari satu penyelesaian tak nol.")
}

/// MINGGU 14: Periksa apakah `v` bukan nol adalah vektor eigen untuk `lambda`.
///
/// Syaratnya `||v|| > EPS` dan `||A v - lambda v|| <= tol * ||v||`.
/// Di atas ambang norma tersebut, toleransi residu bersifat relatif terhadap
/// skala vektor. Kembalikan `false` jika ada masukan yang tidak berhingga
/// atau jika `tol < 0`.
pub fn verify_eigenvector(_a: Mat2, _lambda: f64, _v: [f64; 2], _tol: f64) -> bool {
    todo!("Periksa ||A v - lambda v|| relatif terhadap ||v||.")
}

#[cfg(test)]
mod tests;
