//! Decoder `setSpec` heksadesimal yang aman (tidak pernah panic).

/// Mendekode satu segmen bila seluruhnya heksadesimal berpanjang genap.
#[must_use]
pub fn decode_segment(seg: &str) -> String {
    let is_hex = !seg.is_empty()
        && seg.len().is_multiple_of(2)
        && seg.bytes().all(|b| b.is_ascii_hexdigit());
    if !is_hex {
        return seg.to_owned();
    }
    let bytes: Option<Vec<u8>> = (0..seg.len())
        .step_by(2)
        .map(|i| {
            seg.get(i..i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect();
    match bytes.and_then(|b| String::from_utf8(b).ok()) {
        Some(text) if !text.chars().any(char::is_control) => text,
        _ => seg.to_owned(),
    }
}

/// Mendekode seluruh `setSpec` per segmen (`:` sebagai pemisah).
#[must_use]
pub fn decode_set_spec(raw: &str) -> String {
    raw.split(':')
        .map(decode_segment)
        .collect::<Vec<_>>()
        .join(":")
}

/// Klasifikasi jenis set dari bentuk yang sudah didekode.
#[must_use]
pub fn classify_set_kind(decoded: &str) -> &'static str {
    if decoded.starts_with("status=") {
        "status"
    } else if decoded.starts_with("subjects=") {
        "subject"
    } else if decoded.starts_with("types=") {
        "type"
    } else if decoded == "driver" {
        "driver"
    } else {
        "other"
    }
}

/// Mengambil status publikasi dari daftar `setSpec` mentah.
#[must_use]
pub fn extract_status(set_specs: &[String]) -> unimal_model::StatusCode {
    use unimal_model::StatusCode;
    for raw in set_specs {
        let decoded = decode_set_spec(raw);
        let value = decoded.trim_start_matches("status=");
        match value {
            "pub" => return StatusCode::Published,
            "unpub" => return StatusCode::Unpublished,
            "submitted" => return StatusCode::Submitted,
            "inpress" => return StatusCode::InPress,
            _ => {}
        }
    }
    StatusCode::Unknown
}

/// Mengambil subjek dari `subjects=...` (mis. `subjects=T:TK` → `T:TK`).
#[must_use]
pub fn extract_subjects(set_specs: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in set_specs {
        let decoded = decode_set_spec(raw);
        if let Some(rest) = decoded.strip_prefix("subjects=")
            && !rest.is_empty()
            && !out.iter().any(|existing| existing == rest)
        {
            out.push(rest.to_owned());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pseudo-acak deterministik (LCG) supaya tabel input stabil antarjalan.
    fn pseudo_random_hex(seed: u64, len: usize) -> String {
        let mut state = seed | 1;
        let mut out = String::with_capacity(len);
        for _ in 0..len {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let digit = (state >> 33) % 16;
            out.push(char::from_digit(digit as u32, 16).expect("hex"));
        }
        out
    }

    #[test]
    fn property_decode_set_spec_never_panics() {
        let mut cases: Vec<String> = [
            "",
            "::::",
            "ABC",
            "FFFE",
            "ffff",
            "zzzz",
            "0",
            "=",
            "status=",
            "%3D",
            "  ",
            "-1",
            "🔥",
            "\u{0}\u{1}",
            "7374617475733D707562",
            "7375626A656374733D54:544B",
            "74797065733D746865736973",
            "status=pub\n",
        ]
        .iter()
        .map(|case| (*case).to_owned())
        .collect();
        cases.push("A".repeat(4_096));
        for seed in 0..64_u64 {
            cases.push(pseudo_random_hex(seed, (seed as usize % 17) + 1));
        }

        for case in &cases {
            let decoded = decode_set_spec(case);
            let _ = classify_set_kind(&decoded);
            let _ = extract_status(std::slice::from_ref(case));
            let _ = extract_subjects(std::slice::from_ref(case));
            assert!(!decoded.is_empty() || case.trim().is_empty());
        }
    }

    #[test]
    fn ss_primary_decoding() {
        assert_eq!(decode_set_spec("7374617475733D707562"), "status=pub");
        assert_eq!(
            decode_set_spec("7375626A656374733D54:544B"),
            "subjects=T:TK"
        );
        assert_eq!(decode_set_spec("74797065733D746865736973"), "types=thesis");
    }

    #[test]
    fn ss_01_to_ss_07() {
        assert_eq!(decode_set_spec("7374617475733D756E707562"), "status=unpub");
        assert_eq!(
            decode_set_spec("7374617475733D7375626D6974746564"),
            "status=submitted"
        );
        assert_eq!(decode_set_spec("ABC"), "ABC");
        assert_eq!(decode_set_spec("FFFE"), "FFFE");
        assert_eq!(decode_set_spec(""), "");
        assert_eq!(decode_set_spec("::::"), "::::");
        assert_eq!(decode_set_spec("7374617475733d707562"), "status=pub");
        assert_eq!(
            decode_set_spec("7374617475733D696E7072657373"),
            "status=inpress"
        );
    }

    #[test]
    fn driver_literal_is_preserved() {
        assert_eq!(decode_set_spec("driver"), "driver");
        assert_eq!(classify_set_kind("driver"), "driver");
    }

    #[test]
    fn kinds_are_classified() {
        assert_eq!(classify_set_kind("status=pub"), "status");
        assert_eq!(classify_set_kind("subjects=T:TK"), "subject");
        assert_eq!(classify_set_kind("types=thesis"), "type");
        assert_eq!(classify_set_kind("lain"), "other");
    }

    #[test]
    fn status_and_subjects_are_extracted() {
        let specs = vec![
            "7374617475733D707562".to_owned(),
            "7375626A656374733D54:544B".to_owned(),
            "driver".to_owned(),
        ];
        assert_eq!(extract_status(&specs), unimal_model::StatusCode::Published);
        assert_eq!(extract_subjects(&specs), vec!["T:TK".to_owned()]);
    }

    #[test]
    fn hostile_input_never_panics() {
        for raw in [
            "zz",
            "ff",
            "::::ff::::",
            "c3a9",
            "00",
            "e9",
            "7375626A656374733D",
            "𝔘𝔫𝔦",
        ] {
            let decoded = decode_set_spec(raw);
            assert!(!decoded.is_empty() || raw.is_empty());
        }
    }
}
