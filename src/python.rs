//! PyO3 bindings for the CPython extension tier: the transport queries and
//! the round trip, mirroring the magnus tier's module functions.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

#[pyfunction]
fn abi_version() -> u32 {
    crate::transport::ABI_VERSION
}

#[pyfunction]
fn engine_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

#[pyfunction]
fn round_trip(input: &str) -> PyResult<String> {
    crate::transport::round_trip(input).map_err(PyValueError::new_err)
}

/// Defines the transport functions on the extension's module.
pub fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_wrapped(wrap_pyfunction!(abi_version))?;
    module.add_wrapped(wrap_pyfunction!(engine_version))?;
    module.add_wrapped(wrap_pyfunction!(round_trip))?;
    Ok(())
}
