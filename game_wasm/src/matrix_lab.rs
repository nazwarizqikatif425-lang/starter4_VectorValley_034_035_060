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
    
    // Menghitung perkalian dua matriks
    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        // Memeriksa kesesuaian dimensi matriks
        if self.cols != rhs.rows {
            return None;
        }

        // Membuat matriks hasil
        let mut result = Matrix::new(
            self.rows, rhs.cols,
            vec![0.0; self.rows * rhs.cols],
        );

        // Melakukan perkalian baris dan kolom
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
    
    // Mencari pivot dengan nilai absolut terbesar
    fn find_pivot(&self, col: usize) -> Option<usize> {
        let mut best = col;

        for row in col + 1..self.rows {
            if self.get(row, col).abs()
                > self.get(best, col).abs()
            {
                best = row;
            }
        }

        (self.get(best, col).abs() > EPS).then_some(best)
    }

    // Menukar dua baris matriks
    fn swap_rows(&mut self, a: usize, b: usize) {
        for j in 0..self.cols {
            self.data.swap(
                a * self.cols + j,
                b * self.cols + j,
            );
        }
    }

    // Menghitung determinan menggunakan Operasi Baris Elementer (OBE)
    pub fn det_obe(&self) -> Option<f64> {
        // Memeriksa apakah matriks berbentuk persegi
        if self.rows != self.cols {
            return None;
        }

        let n = self.rows;
        let mut a = self.clone();
        let mut det = 1.0;

        for k in 0..n {
            // Mencari pivot dengan nilai absolut terbesar
            let Some(row) = a.find_pivot(k) else {
                // Matriks singular memiliki determinan nol
                return Some(0.0);
            };

            // Pertukaran baris mengubah tanda determinan
            if row != k {
                a.swap_rows(row, k);
                det = -det;
            }

            // Mengalikan determinan dengan elemen pivot
            let pivot = a.get(k, k);
            det *= pivot;

            // Mengeliminasi elemen di bawah pivot
            for i in k + 1..n {
                let factor = a.get(i, k) / pivot;

                a.set(i, k, 0.0);

                for j in k + 1..n {
                    let value = a.get(i, j) - factor * a.get(k, j);
                    a.set(i, j, value);
                }
            }
        }
        // Mengembalikan hasil determinan
        Some(det)
    }

        // Menghitung invers menggunakan metode Gauss-Jordan
    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        // Memeriksa apakah matriks berbentuk persegi
        if self.rows != self.cols {
            return None;
        }

        let n = self.rows;
        let mut a = self.clone();

        // Membuat matriks identitas
        let mut inv = Matrix::new(
            n,
            n,
            vec![0.0; n * n],
        );

        for i in 0..n {
            inv.set(i, i, 1.0);
        }

        for k in 0..n {
            // Mencari pivot dengan nilai absolut terbesar
            let row = a.find_pivot(k)?;

            // Menukar baris pada kedua matriks
            if row != k {
                a.swap_rows(row, k);
                inv.swap_rows(row, k);
            }

            let pivot = a.get(k, k);

            // Normalisasi baris pivot
            for j in 0..n {
                a.set(k, j, a.get(k, j) / pivot);
                inv.set(k, j, inv.get(k, j) / pivot);
            }

            // Mengeliminasi elemen selain pivot
            for i in 0..n {
                if i == k {
                    continue;
                }

                let factor = a.get(i, k);

                for j in 0..n {
                    let value = a.get(i, j)
                        - factor * a.get(k, j);

                    let inv_value = inv.get(i, j)
                        - factor * inv.get(k, j);

                    a.set(i, j, value);
                    inv.set(i, j, inv_value);
                }
            }
        }

        // Mengembalikan hasil invers matriks
        Some(inv)
    }

    pub fn rank_and_nullity(&self) -> (usize, usize) {
        let mut a = self.clone();
        let mut rank = 0;

        for col in 0..a.cols {
            if rank == a.rows {
                break;
            }

            let mut pivot = rank;

            for row in rank..a.rows {
                if a.get(row, col).abs() > a.get(pivot, col).abs() {
                    pivot = row;
                }
            }

            if a.get(pivot, col).abs() <= EPS {
                continue;
            }

            for j in 0..a.cols {
                let temp = a.get(rank, j);
                a.set(rank, j, a.get(pivot, j));
                a.set(pivot, j, temp);
            }

            for row in (rank + 1)..a.rows {
                let factor = a.get(row, col) / a.get(rank, col);

                for j in col..a.cols {
                    let value = a.get(row, j)
                        - factor * a.get(rank, j);

                    a.set(row, j, value);
                }
            }

            rank += 1;
        }

        let nullity = self.cols - rank;

        (rank, nullity)
    }
}

// Eliminasi Gauss-Jordan pada kolom koefisien, dengan pivot parsial.
// Mengembalikan indeks kolom pivot dalam urutan baris pivot.
fn spl_rref(aug: &mut [Vec<f64>], n: usize) -> Vec<usize> {
    let mut pivots = Vec::new();
    for col in 0..n {
        let row = pivots.len();
        if row == aug.len() {
            break;
        }
        let mut best = row;
        for r in row + 1..aug.len() {
            if aug[r][col].abs() > aug[best][col].abs() {
                best = r;
            }
        }
        if aug[best][col].abs() <= EPS {
            continue;
        }
        aug.swap(row, best);
        let pivot = aug[row][col];
        for value in &mut aug[row] {
            *value /= pivot;
        }
        let normalized = aug[row].clone();
        for r in 0..aug.len() {
            if r == row {
                continue;
            }
            let factor = aug[r][col];
            for (value, &p) in aug[r].iter_mut().zip(&normalized) {
                *value -= factor * p;
            }
            aug[r][col] = 0.0;
        }
        pivots.push(col);
    }
    pivots
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    if b.len() != a.rows {
        return NonHomogenSolution::Inconsistent;
    }
    // Bentuk matriks augmented [A | b].
    let mut aug: Vec<Vec<f64>> = (0..a.rows)
        .map(|i| {
            let mut row: Vec<f64> = (0..a.cols).map(|j| a.get(i, j)).collect();
            row.push(b[i]);
            row
        })
        .collect();
    let pivots = spl_rref(&mut aug, a.cols);

    // Baris koefisien nol dengan ruas kanan bukan nol adalah kontradiksi.
    for row in &aug {
        if row[..a.cols].iter().all(|v| v.abs() <= EPS)
            && row[a.cols].abs() > EPS
        {
            return NonHomogenSolution::Inconsistent;
        }
    }
    if pivots.len() < a.cols {
        return NonHomogenSolution::Infinite;
    }
    let mut x = vec![0.0; a.cols];
    for (r, &col) in pivots.iter().enumerate() {
        x[col] = aug[r][a.cols];
    }
    NonHomogenSolution::Unique(x)
}
pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    let mut coeff: Vec<Vec<f64>> = (0..a.rows)
        .map(|i| (0..a.cols).map(|j| a.get(i, j)).collect())
        .collect();
    let pivots = spl_rref(&mut coeff, a.cols);
    if pivots.len() == a.cols {
        return HomogenSolution::TrivialOnly;
    }
    // Pilih satu variabel bebas bernilai 1, sisanya 0.
    let free = (0..a.cols).find(|j| !pivots.contains(j)).unwrap();
    let mut v = vec![0.0; a.cols];
    v[free] = 1.0;
    // Dari RREF, setiap variabel pivot adalah negatif koefisien variabel bebas.
    for (r, &col) in pivots.iter().enumerate() {
        v[col] = -coeff[r][free];
    }
    HomogenSolution::NonTrivial(v)
}
pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let x = a[1] * b[2] - a[2] * b[1];
    let y = a[2] * b[0] - a[0] * b[2];
    let z = a[0] * b[1] - a[1] * b[0];

    [x, y, z]
}

#[cfg(test)]
mod matrix_operation_tests {
    use super::*;

    // Membuat matriks sesuai soal panel B1
    fn b1() -> Matrix {
        Matrix::new(
            3,
            3,
            vec![
                0., 2., 0.,
                1., 3., 0.,
                0., 1., 1.,
            ],
        )
    }

    // Menguji perkalian matriks dan ketidaksesuaian dimensi
    #[test]
    fn rectangular_product_and_bad_dimensions() {
        let a = Matrix::new(
            2,
            3,
            vec![2., 3., -1., 4., 5., 7.],
        );

        let b = Matrix::new(
            3,
            1,
            vec![1., -2., 3.],
        );

        assert_eq!(
            a.multiply(&b),
            Some(Matrix::new(2, 1, vec![-7., 15.]))
        );

        // Menguji dimensi matriks yang tidak sesuai
        assert_eq!(a.multiply(&a), None);

        // Menguji matriks nonpersegi
        assert_eq!(a.det_obe(), None);
        assert_eq!(a.inverse_gauss_jordan(), None);
    }

    // Menguji penanganan matriks singular
    #[test]
    fn singular_matrix() {
        let a = Matrix::new(
            2,
            2,
            vec![1., 2., 3., 6.],
        );

        assert_eq!(a.det_obe(), Some(0.0));
        assert_eq!(a.inverse_gauss_jordan(), None);
    }

    // Menguji determinan, invers, dan matriks identitas
    #[test]
    fn b1_inverse_and_identity() {
        let a = b1();

        // Memeriksa hasil determinan
        assert!(
            (a.det_obe().unwrap() + 2.0).abs() <= EPS
        );

        // Menghitung invers matriks
        let inv = a.inverse_gauss_jordan().unwrap();

        // Hasil invers yang diharapkan
        let expected = [
            -1.5, 1., 0.,
             0.5, 0., 0.,
            -0.5, 0., 1.,
        ];

        // Memeriksa ukuran matriks invers
        assert_eq!((inv.rows, inv.cols), (3, 3));

        // Membandingkan setiap elemen dengan toleransi EPS
        for (value, target) in inv.data.iter().zip(expected) {
            assert!((*value - target).abs() <= EPS);
        }

        // Memverifikasi A × A⁻¹ = I dan A⁻¹ × A = I
        for p in [
            a.multiply(&inv).unwrap(),
            inv.multiply(&a).unwrap(),
        ] {
            for i in 0..3 {
                for j in 0..3 {
                    let target =
                        if i == j { 1.0 } else { 0.0 };

                    assert!(
                        (p.get(i, j) - target).abs() <= EPS
                    );
                }
            }
        }
    }

    // Menguji penerimaan dan penolakan jawaban panel B1
    #[test]
    fn b1_accepts_correct_and_rejects_wrong_entry() {
        // Memasukkan jawaban yang benar
        let mut fields = [
            "-2", "-1.5", "1", "0",
            "0.5", "0", "0",
            "-0.5", "0", "1",
        ];

        assert!(crate::lab_check(
            1,
            &serde_json::to_string(&fields).unwrap()
        ));

        // Mengubah salah satu elemen menjadi jawaban salah
        fields[1] = "1.5";

        // Memastikan jawaban salah ditolak
        assert!(!crate::lab_check(
            1,
            &serde_json::to_string(&fields).unwrap()
        ));
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod alfina_spl_tests {
    use super::*;

    // Menguji SPL nonhomogen dengan solusi unik
    // pada matriks persegi panjang.
    #[test]
    fn spl_unique_rectangular_system() {
        let a = Matrix::new(
            3,
            2,
            vec![
                1.0, 2.0,
                2.0, -1.0,
                3.0, 1.0,
            ],
        );

        let b = vec![0.0, 5.0, 5.0];

        match solve_spl_non_homogen(&a, &b) {
            NonHomogenSolution::Unique(x) => {
                assert_eq!(x.len(), 2);
                assert!((x[0] - 2.0).abs() <= EPS);
                assert!((x[1] + 1.0).abs() <= EPS);
            }
            _ => panic!("SPL seharusnya memiliki solusi unik"),
        }
    }

    // Menguji klasifikasi SPL tak hingga
    // dan SPL tidak konsisten.
    #[test]
    fn spl_infinite_and_inconsistent_system() {
        let a = Matrix::new(
            2,
            2,
            vec![
                1.0, 2.0,
                2.0, 4.0,
            ],
        );

        let b_infinite = vec![3.0, 6.0];

        assert_eq!(
            solve_spl_non_homogen(&a, &b_infinite),
            NonHomogenSolution::Infinite
        );

        let b_inconsistent = vec![3.0, 7.0];

        assert_eq!(
            solve_spl_non_homogen(&a, &b_inconsistent),
            NonHomogenSolution::Inconsistent
        );
    }

    // Menguji SPL homogen yang hanya
    // memiliki solusi trivial.
    #[test]
    fn spl_homogeneous_trivial_only() {
        let a = Matrix::new(
            2,
            2,
            vec![
                1.0, 2.0,
                2.0, -1.0,
            ],
        );

        assert_eq!(
            solve_spl_homogen(&a),
            HomogenSolution::TrivialOnly
        );
    }

    // Menguji solusi nontrivial ketika
    // terdapat lebih dari satu variabel bebas.
    #[test]
    fn spl_homogeneous_multiple_free_variables() {
        let a = Matrix::new(
            2,
            3,
            vec![
                1.0, 2.0, -1.0,
                2.0, 4.0, -2.0,
            ],
        );

        match solve_spl_homogen(&a) {
            HomogenSolution::NonTrivial(v) => {
                assert_eq!(v.len(), a.cols);

                // Memastikan v bukan vektor nol.
                assert!(
                    v.iter().any(|x| x.abs() > EPS)
                );

                // Memastikan A * v = 0.
                for i in 0..a.rows {
                    let mut residual = 0.0;

                    for j in 0..a.cols {
                        residual += a.get(i, j) * v[j];
                    }

                    assert!(residual.abs() <= EPS);
                }
            }
            _ => panic!("SPL harus memiliki solusi nontrivial"),
        }
    }
}
