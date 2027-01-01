//! PyO3 bindings for the CPython extension tier: the transport queries, the
//! document round trip and the root-selected round trip the C ABI serves,
//! mirroring the magnus tier's module functions.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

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

/// The root-selected round trip the C ABI serves (`omml_roundtrip_json_v1`):
/// the reply JSON envelope whose `result` carries the serialized model JSON
/// and the re-serialized XML, or whose `error` carries the structured category
/// (`invalid_argument`, `contract`, `serialization`, `runtime`).
#[pyfunction]
fn roundtrip(root: &str, xml: &Bound<'_, PyBytes>) -> String {
    crate::ffi::reply(root, xml.as_bytes()).to_string()
}

/// Defines the transport functions on the extension's module.
pub fn init(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_wrapped(wrap_pyfunction!(abi_version))?;
    module.add_wrapped(wrap_pyfunction!(engine_version))?;
    module.add_wrapped(wrap_pyfunction!(round_trip))?;
    module.add_wrapped(wrap_pyfunction!(roundtrip))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    const NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";

    #[test]
    fn roundtrip_reply_is_the_c_abi_envelope() {
        let xml = format!(r#"<m:oMath xmlns:m="{NS}"><m:r><m:t>x</m:t></m:r></m:oMath>"#);
        let reply = crate::ffi::reply("OMath", xml.as_bytes());
        assert_eq!(reply["abi_version"], json!(1));
        assert_eq!(reply["ok"], json!(true));
        assert!(reply["result"]["model"].is_object());
        let written = reply["result"]["xml"].as_str().expect("XML string");
        assert!(written.contains("<m:oMath"));
    }

    #[test]
    fn roundtrip_reply_carries_the_structured_error_categories() {
        let malformed = crate::ffi::reply("OMath", b"<broken>");
        assert_eq!(malformed["abi_version"], json!(1));
        assert_eq!(malformed["ok"], json!(false));
        assert_eq!(malformed["error"]["category"], json!("contract"));
        let unknown = crate::ffi::reply("Unknown", b"<x/>");
        assert_eq!(unknown["ok"], json!(false));
        assert_eq!(unknown["error"]["category"], json!("invalid_argument"));
        let mismatch = crate::ffi::reply(
            "OMathPara",
            format!(r#"<m:oMath xmlns:m="{NS}"/>"#).as_bytes(),
        );
        assert_eq!(mismatch["ok"], json!(false));
        assert!(mismatch["error"]["category"].is_string());
    }

    #[test]
    fn roundtrip_reply_accepts_a_generated_model_root() {
        let xml = format!(r#"<m:CT_Anchor xmlns:m="{NS}" m:simplePos="true"/>"#);
        let reply = crate::ffi::reply("CTAnchor", xml.as_bytes());
        assert_eq!(reply["ok"], json!(true));
        assert!(reply["result"]["model"].is_object());
    }
}
