#![allow(unsafe_op_in_unsafe_fn)]
use pyo3::prelude::*;
mod regression;
use regression::LinearRegression;

// / Python modülü
// #[pymodule]
// fn rust_ml(m: &Bound<PyModule>) -> PyResult<()> {
//     m.add_class::<LinearRegression>()?;
//     Ok(())
// }

#[pymodule]
fn rust_ml(_py: Python, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<LinearRegression>()?;
    Ok(())
}

