pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }
    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }
    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        if self.cols != rhs.rows {
            return None;
        }

        let mut result = Matrix::new(
            self.rows,
            rhs.cols,
            vec![0.0; self.rows * rhs.cols],
        );

        for i in 0..self.rows {
            for j in 0..rhs.cols {
                let mut sum = 0.0;

                for k in 0..self.cols {
                    sum += self.get(i, k) * rhs.get(k, j);
                }

                result.set(i, j, sum);
            }
        }

        Some(result)
    }

    pub fn transpose(&self) -> Matrix {
        let mut result = Matrix::new(
            self.cols,
            self.rows,
            vec![0.0; self.rows * self.cols],
        );

        for i in 0..self.rows {
            for j in 0..self.cols {
                result.set(j, i, self.get(i, j));
            }
        }

        result
    }
    pub fn det_obe(&self) -> Option<f64> {
        if self.rows != self.cols {
            return None;
        }

        let n = self.rows;
        let mut a = self.clone();
        let mut sign = 1.0;

        for col in 0..n {
            let mut pivot_row = col;

            for row in (col + 1)..n {
                if a.get(row, col).abs() > a.get(pivot_row, col).abs() {
                    pivot_row = row;
                }
            }

            if a.get(pivot_row, col).abs() <= EPS {
                return Some(0.0);
            }

            if pivot_row != col {
                for j in 0..n {
                    let temp = a.get(col, j);
                    a.set(col, j, a.get(pivot_row, j));
                    a.set(pivot_row, j, temp);
                }

                sign *= -1.0;
            }

            let pivot = a.get(col, col);

            for row in (col + 1)..n {
                let factor = a.get(row, col) / pivot;

                for j in col..n {
                    let value = a.get(row, j)
                        - factor * a.get(col, j);

                    a.set(row, j, value);
                }
            }
        }

        let mut det = sign;

        for i in 0..n {
            det *= a.get(i, i);
        }

        if det.abs() <= EPS {
            Some(0.0)
        } else {
            Some(det)
        }
    }
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }

        let n = self.rows;

        let mut left = self.clone();
        let mut right = Matrix::new(
            n,
            n,
            vec![0.0; n * n],
        );

        for i in 0..n {
            right.set(i, i, 1.0);
        }

        for col in 0..n {
            let mut pivot_row = col;

            for row in (col + 1)..n {
                if left.get(row, col).abs()
                    > left.get(pivot_row, col).abs()
                {
                    pivot_row = row;
                }
            }

            if left.get(pivot_row, col).abs() <= EPS {
                return None;
            }

            if pivot_row != col {
                for j in 0..n {
                    let temp_left = left.get(col, j);
                    left.set(col, j, left.get(pivot_row, j));
                    left.set(pivot_row, j, temp_left);

                    let temp_right = right.get(col, j);
                    right.set(col, j, right.get(pivot_row, j));
                    right.set(pivot_row, j, temp_right);
                }
            }

            let pivot = left.get(col, col);

            for j in 0..n {
                left.set(col, j, left.get(col, j) / pivot);
                right.set(col, j, right.get(col, j) / pivot);
            }

            for row in 0..n {
                if row == col {
                    continue;
                }

                let factor = left.get(row, col);

                for j in 0..n {
                    let new_left = left.get(row, j)
                        - factor * left.get(col, j);

                    let new_right = right.get(row, j)
                        - factor * right.get(col, j);

                    left.set(row, j, new_left);
                    right.set(row, j, new_right);
                }
            }
        }

        Some(right)
    }

    pub fn rref_with_pivots(
        &self,
        max_pivot_cols: usize
    ) -> (Matrix, Vec<usize>) {
        let mut m = self.clone();
        let mut pivot_cols = Vec::new();
        let mut lead_row = 0;

        let limit_cols = max_pivot_cols.min(m.cols);

        for col in 0..limit_cols {
            if lead_row >= m.rows {
                break;
            }

            // Mencari elemen pivot terbesar pada kolom
            let mut pivot_row = lead_row;
            let mut max_val = m.get(lead_row, col).abs();

            for r in (lead_row + 1)..m.rows {
                let val = m.get(r, col).abs();

                if val > max_val {
                    max_val = val;
                    pivot_row = r;
                }
            }

            // Jika pivot mendekati nol, lanjut ke kolom berikutnya
            if max_val <= EPS {
                continue;
            }

            // Menukar baris jika diperlukan
            if pivot_row != lead_row {
                for c in 0..m.cols {
                    let temp = m.get(lead_row, c);
                    m.set(lead_row, c, m.get(pivot_row, c));
                    m.set(pivot_row, c, temp);
                }
            }

            // Membuat elemen pivot menjadi 1
            let pivot_val = m.get(lead_row, col);

            for c in 0..m.cols {
                m.set(
                    lead_row,
                    c,
                    m.get(lead_row, c) / pivot_val
                );
            }

            // Menghilangkan elemen lain pada kolom pivot
            for r in 0..m.rows {
                if r == lead_row {
                    continue;
                }

                let factor = m.get(r, col);

                if factor.abs() > EPS {
                    for c in 0..m.cols {
                        let val = m.get(r, c)
                            - factor * m.get(lead_row, c);

                        m.set(r, c, val);
                    }
                }
            }

            pivot_cols.push(col);
            lead_row += 1;
        }

        // Membersihkan nilai yang mendekati nol
        for value in &mut m.data {
            if value.abs() <= EPS {
                *value = 0.0;
            }
        }

        (m, pivot_cols)
    }

    pub fn rank_and_nullity(&self) -> (usize, usize) {
        let (_rref, pivots) = self.rref_with_pivots(self.cols);
        let rank = pivots.len();
        let nullity = self.cols - rank;
        (rank, nullity)
    }
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    if a.rows != b.len() {
        return NonHomogenSolution::Inconsistent;
    }

    let mut augmented = Matrix::new(
        a.rows,
        a.cols + 1,
        vec![0.0; a.rows * (a.cols + 1)],
    );

    // Membentuk matriks augmented [A | b]
    for i in 0..a.rows {
        for j in 0..a.cols {
            augmented.set(i, j, a.get(i, j));
        }

        augmented.set(i, a.cols, b[i]);
    }

    // Melakukan eliminasi Gauss-Jordan
    let (rref, pivots) = augmented.rref_with_pivots(a.cols);

    // Memeriksa apakah sistem tidak konsisten
    for i in 0..rref.rows {
        let mut all_zero = true;

        for j in 0..a.cols {
            if rref.get(i, j).abs() > EPS {
                all_zero = false;
                break;
            }
        }

        if all_zero && rref.get(i, a.cols).abs() > EPS {
            return NonHomogenSolution::Inconsistent;
        }
    }

    // Memeriksa apakah terdapat variabel bebas
    if pivots.len() < a.cols {
        return NonHomogenSolution::Infinite;
    }

    // Mengambil nilai solusi unik
    let mut solution = vec![0.0; a.cols];

    for (row, &col) in pivots.iter().enumerate() {
        solution[col] = rref.get(row, a.cols);
    }

    NonHomogenSolution::Unique(solution)
}

pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    let (rref, pivots) = a.rref_with_pivots(a.cols);

    // Jika semua kolom memiliki pivot,
    // solusi yang diperoleh hanya solusi trivial.
    if pivots.len() == a.cols {
        return HomogenSolution::TrivialOnly;
    }

    // Mencari kolom variabel bebas pertama.
    let free_col = (0..a.cols)
        .find(|col| !pivots.contains(col))
        .unwrap();

    // Membentuk salah satu vektor solusi non-trivial.
    let mut solution = vec![0.0; a.cols];
    solution[free_col] = 1.0;

    // Menentukan nilai variabel pivot.
    for (row, &pivot_col) in pivots.iter().enumerate() {
        solution[pivot_col] = -rref.get(row, free_col);
    }

    HomogenSolution::NonTrivial(solution)
}

pub fn cross_product_3d(_a: [f64; 3], _b: [f64; 3]) -> [f64; 3] {
    let cx = _a[1] * _b[2] - _a[2] * _b[1];
    let cy = _a[2] * _b[0] - _a[0] * _b[2];
    let cz = _a[0] * _b[1] - _a[1] * _b[0];

    [
        if cx.abs() <= EPS { 0.0 } else { cx },
        if cy.abs() <= EPS { 0.0 } else { cy },
        if cz.abs() <= EPS { 0.0 } else { cz },
    ]
}

#[cfg(test)]
mod tests;
