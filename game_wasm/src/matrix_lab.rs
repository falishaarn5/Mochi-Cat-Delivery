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
        todo!("Gunakan OBE dan perhitungkan pertukaran baris.")
    }
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        todo!("Gunakan eliminasi Gauss-Jordan. Periksa singularitas.")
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
