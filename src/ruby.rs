//! Magnus bindings for the Ruby extension tier: `Omml::Native` carries the
//! transport queries and the parse-and-serialize round trip as module
//! functions. XML conventions stay in `bindings`/`document`; this module
//! only moves bytes.

use magnus::{function, Error, Module, RString, Ruby};

fn abi_version() -> u32 {
    crate::transport::ABI_VERSION
}

fn engine_version() -> String {
    env!("CARGO_PKG_VERSION").to_owned()
}

fn round_trip(input: RString) -> Result<String, Error> {
    let xml = input.to_string()?;
    crate::transport::round_trip(&xml).map_err(|message| {
        Error::new(
            Ruby::get()
                .expect("the magnus init ran")
                .exception_runtime_error(),
            message,
        )
    })
}

/// Defines `Omml::Native` on the running Ruby. `rb_define_module` reuses the
/// gem's `Omml` module when it is already defined.
pub fn init(ruby: &Ruby) -> Result<(), Error> {
    let native = ruby.define_module("Omml")?.define_module("Native")?;
    native.define_module_function("abi_version", function!(abi_version, 0))?;
    native.define_module_function("engine_version", function!(engine_version, 0))?;
    native.define_module_function("round_trip", function!(round_trip, 1))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn queries_match_the_transport() {
        assert_eq!(super::abi_version(), crate::transport::ABI_VERSION);
        assert!(!super::engine_version().is_empty());
    }
}
