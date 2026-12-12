// intermediate.rs — PyO3 Python Module：class + function + error handling
//
// 建置方式（需安裝 maturin）：
//   pip install maturin
//   maturin develop          # 開發模式安裝到當前 venv
//   maturin build --release  # 產出 wheel
//
// Python 端使用：
//   import my_geometry
//   v = my_geometry.Vec2(3.0, 4.0)
//   print(v.magnitude())          # 5.0
//   print(v.normalize())          # Vec2(x=0.6, y=0.8)
//   dists = my_geometry.batch_distances([(0,0), (3,4)])
//   print(dists)                  # [5.0]
//
// Cargo.toml 需要：
//   [lib]
//   crate-type = ["cdylib"]
//   [dependencies]
//   pyo3 = { version = "0.23", features = ["extension-module"] }

use pyo3::prelude::*;
use pyo3::exceptions::{PyValueError, PyTypeError};

// =============================
// #[pyclass]：Python 可見的 Rust 結構體
// =============================

/// 二維向量類別，支援基本向量運算
#[pyclass]
#[derive(Clone, Debug)]
struct Vec2 {
    /// x 分量（Python 端可直接讀寫）
    #[pyo3(get, set)]
    x: f64,
    /// y 分量（Python 端可直接讀寫）
    #[pyo3(get, set)]
    y: f64,
}

#[pymethods]
impl Vec2 {
    /// 建構子：Vec2(x, y)
    #[new]
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// 計算向量長度（L2 norm）
    fn magnitude(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    /// 回傳單位向量
    /// 零向量時拋出 Python ValueError
    fn normalize(&self) -> PyResult<Self> {
        let mag = self.magnitude();
        if mag < f64::EPSILON {
            return Err(PyValueError::new_err("無法正規化零向量"));
        }
        Ok(Self {
            x: self.x / mag,
            y: self.y / mag,
        })
    }

    /// 內積（dot product）
    fn dot(&self, other: &Vec2) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// 二維外積的 z 分量（純量）
    fn cross(&self, other: &Vec2) -> f64 {
        self.x * other.y - self.y * other.x
    }

    /// 向量加法，回傳新向量
    fn add(&self, other: &Vec2) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    /// 純量乘法
    fn scale(&self, factor: f64) -> Self {
        Self {
            x: self.x * factor,
            y: self.y * factor,
        }
    }

    /// Python repr：Vec2(x=1.0, y=2.0)
    fn __repr__(&self) -> String {
        format!("Vec2(x={}, y={})", self.x, self.y)
    }

    /// Python str：(1.0, 2.0)
    fn __str__(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }

    /// 支援 == 比較（浮點數容忍度）
    fn __eq__(&self, other: &Vec2) -> bool {
        (self.x - other.x).abs() < f64::EPSILON
            && (self.y - other.y).abs() < f64::EPSILON
    }
}

// =============================
// #[pyclass]：矩陣（2x2）範例
// =============================

/// 2x2 矩陣（以列優先儲存）
#[pyclass]
#[derive(Clone, Debug)]
struct Mat2 {
    /// 內部以 4 個元素儲存：[a, b, c, d] 代表 [[a, b], [c, d]]
    data: [f64; 4],
}

#[pymethods]
impl Mat2 {
    /// 建構子：Mat2(a, b, c, d) → [[a, b], [c, d]]
    #[new]
    fn new(a: f64, b: f64, c: f64, d: f64) -> Self {
        Self { data: [a, b, c, d] }
    }

    /// 建立單位矩陣
    #[staticmethod]
    fn identity() -> Self {
        Self { data: [1.0, 0.0, 0.0, 1.0] }
    }

    /// 行列式
    fn determinant(&self) -> f64 {
        self.data[0] * self.data[3] - self.data[1] * self.data[2]
    }

    /// 反矩陣，不存在時拋出 ValueError
    fn inverse(&self) -> PyResult<Self> {
        let det = self.determinant();
        if det.abs() < f64::EPSILON {
            return Err(PyValueError::new_err("矩陣不可逆（行列式為零）"));
        }
        let inv_det = 1.0 / det;
        Ok(Self {
            data: [
                self.data[3] * inv_det,
                -self.data[1] * inv_det,
                -self.data[2] * inv_det,
                self.data[0] * inv_det,
            ],
        })
    }

    /// 矩陣乘以向量
    fn mul_vec(&self, v: &Vec2) -> Vec2 {
        Vec2 {
            x: self.data[0] * v.x + self.data[1] * v.y,
            y: self.data[2] * v.x + self.data[3] * v.y,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Mat2([[{}, {}], [{}, {}]])",
            self.data[0], self.data[1], self.data[2], self.data[3]
        )
    }
}

// =============================
// #[pyfunction]：獨立函式
// =============================

/// 批次計算點對之間的距離
/// 輸入格式：[(x1,y1), (x2,y2), (x3,y3), (x4,y4), ...]
/// 每兩個連續的點計算一次距離
/// 點數必須為偶數，否則拋出 ValueError
#[pyfunction]
fn batch_distances(points: Vec<(f64, f64)>) -> PyResult<Vec<f64>> {
    if points.len() % 2 != 0 {
        return Err(PyValueError::new_err(
            format!("點數必須為偶數，收到 {} 個", points.len()),
        ));
    }
    let distances = points
        .chunks(2)
        .map(|pair| {
            let (x1, y1) = pair[0];
            let (x2, y2) = pair[1];
            ((x1 - x2).powi(2) + (y1 - y2).powi(2)).sqrt()
        })
        .collect();
    Ok(distances)
}

/// 使用 Rust 的 Kahan 求和演算法計算浮點陣列總和（降低累積誤差）
/// 適合 Python 端處理大量浮點數加總
#[pyfunction]
fn kahan_sum(values: Vec<f64>) -> f64 {
    let mut sum = 0.0_f64;
    let mut compensation = 0.0_f64;
    for v in values {
        let y = v - compensation;
        let t = sum + y;
        compensation = (t - sum) - y;
        sum = t;
    }
    sum
}

// =============================
// #[pymodule]：Python 模組進入點
// =============================

/// Python 模組定義
/// Python 端：`import my_geometry`
#[pymodule]
fn my_geometry(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // 註冊類別
    m.add_class::<Vec2>()?;
    m.add_class::<Mat2>()?;
    // 註冊函式
    m.add_function(wrap_pyfunction!(batch_distances, m)?)?;
    m.add_function(wrap_pyfunction!(kahan_sum, m)?)?;
    // 模組常數
    m.add("PI", std::f64::consts::PI)?;
    m.add("__version__", "0.1.0")?;
    Ok(())
}

// =============================
// Rust 端單元測試
// =============================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec2_magnitude() {
        let v = Vec2::new(3.0, 4.0);
        assert!((v.magnitude() - 5.0).abs() < 1e-10);
    }

    #[test]
    fn test_vec2_normalize_zero() {
        let v = Vec2::new(0.0, 0.0);
        // 零向量正規化應回傳 Err
        assert!(v.normalize().is_err());
    }

    #[test]
    fn test_vec2_dot() {
        let a = Vec2::new(1.0, 0.0);
        let b = Vec2::new(0.0, 1.0);
        assert!((a.dot(&b)).abs() < 1e-10, "正交向量內積應為 0");
    }

    #[test]
    fn test_mat2_inverse() {
        let m = Mat2::new(2.0, 1.0, 1.0, 1.0);
        let inv = m.inverse().unwrap();
        // M * M^-1 應接近單位矩陣
        let det = inv.determinant();
        assert!((det - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_mat2_singular() {
        let m = Mat2::new(1.0, 2.0, 2.0, 4.0); // 行列式 = 0
        assert!(m.inverse().is_err(), "奇異矩陣不可逆");
    }

    #[test]
    fn test_kahan_sum_accuracy() {
        // 大量小數相加，Kahan 求和應比 naive 更準確
        let values: Vec<f64> = (0..10_000).map(|_| 0.1).collect();
        let result = kahan_sum(values);
        assert!((result - 1000.0).abs() < 1e-10, "Kahan 求和精度不足");
    }
}
