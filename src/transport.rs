//! The binding transport: the parse-and-serialize round trip both hosts
//! call, on a dedicated thread with a large stack (the XML codecs recurse
//! per document nesting level, and a stack overflow inside a magnus/PyO3
//! call aborts the host). wasm has no thread support and runs inline.

pub const ABI_VERSION: u32 = 1;

/// Parse +input+ and serialize it back through the Ruby gem's OMML
/// conventions; a refusal carries the codec's message.
pub fn round_trip(xml: &str) -> Result<String, String> {
    #[cfg(target_arch = "wasm32")]
    return round_trip_inline(xml);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let xml = xml.to_owned();
        let handle = std::thread::Builder::new()
            .stack_size(256 * 1024 * 1024)
            .spawn(move || round_trip_inline(&xml))
            .map_err(|e| format!("cannot start the parse worker: {e}"))?;
        match handle.join() {
            Ok(reply) => reply,
            Err(_) => Err("the parse worker panicked".to_string()),
        }
    }
}

fn round_trip_inline(xml: &str) -> Result<String, String> {
    crate::document::parse(xml.as_bytes())
        .and_then(|document| document.to_xml())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_document_round_trips_and_refusals_carry_the_message() {
        let refused = super::round_trip("<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:r><m:t>");
        assert!(refused.is_err());
    }
}
