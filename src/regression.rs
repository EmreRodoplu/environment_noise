use pyo3::prelude::*;
use numpy::{PyReadonlyArray1, PyReadonlyArray2,PyArray1}; 
use faer::Mat;
use faer::prelude::*; 

#[pyclass]
pub struct LinearRegression {
    weights: Mat<f64>,
}

#[allow(unsafe_op_in_unsafe_fn)]
#[pymethods]
impl LinearRegression {
    #[new]
    pub fn new() -> Self {
        LinearRegression {
            weights: Mat::zeros(0, 0),
        }
    }
    pub fn fit(&mut self, x_py: PyReadonlyArray2<f64>, y_py: PyReadonlyArray1<f64>) {
        let x_numpy = x_py.as_array();
        let y_numpy = y_py.as_array();

        let n_samples = x_numpy.nrows();
        let n_features = x_numpy.ncols();

        
        let x_faer = Mat::from_fn(n_samples, n_features + 1, |row, col| {
            if col < n_features {
                x_numpy[[row, col]]
            } else {
                1.0 
            }
        });

        let y_faer = Mat::from_fn(n_samples, 1, |row, _| y_numpy[row]);

        let qr = x_faer.col_piv_qr();
        // X.w = y
        // w = (X^T X)^-1 X^T y
        // X = QR
        
        self.weights = qr.solve_lstsq(&y_faer);
    }

    pub fn predict<'py>(&self, py: Python<'py>, x_py: PyReadonlyArray2<f64>) -> Bound<'py, PyArray1<f64>> {
        
        let x_numpy = x_py.as_array();
        let n_samples = x_numpy.nrows();
        let n_features = x_numpy.ncols();

        
        let x_faer = faer::Mat::from_fn(n_samples, n_features + 1, |row, col| {
            if col < n_features {
                x_numpy[[row, col]]
            } else {
                1.0
            }
        });

        let y_pred_faer = &x_faer * &self.weights;

        let result_vec: Vec<f64> = (0..n_samples)
            .map(|row| y_pred_faer.read(row, 0))
            .collect();

       numpy::PyArray1::from_vec_bound(py, result_vec)
    }


    pub fn get_coeffs(&self) -> Vec<f64> {
        let n = self.weights.nrows();
        (0..n).map(|i| self.weights.read(i, 0)).collect()
    }
}