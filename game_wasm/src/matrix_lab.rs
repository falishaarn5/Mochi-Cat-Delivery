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
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        todo!("Tentukan rank dan dimensi kernel.")
    }
}

pub fn solve_spl_non_homogen(_a: &Matrix, _b: &[f64]) -> NonHomogenSolution {
    todo!("Bedakan solusi unik, tak hingga, dan sistem tidak konsisten.")
}
pub fn solve_spl_homogen(_a: &Matrix) -> HomogenSolution {
    todo!("Jika ada variabel bebas, kembalikan satu vektor kernel bukan nol.")
}
pub fn cross_product_3d(_a: [f64; 3], _b: [f64; 3]) -> [f64; 3] {
    todo!("Hitung hasil kali silang dengan kaidah tangan kanan.")
}

#[cfg(test)]
mod tests;
