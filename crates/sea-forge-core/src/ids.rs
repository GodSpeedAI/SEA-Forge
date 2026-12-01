use getrandom::fill;

use crate::errors::ForgeError;

fn random_hex() -> Result<String, ForgeError> {
    let mut bytes = [0_u8; 3];
    fill(&mut bytes).map_err(|error| ForgeError::Internal(format!("OS RNG failed: {error}")))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// 4 random bytes as 8 lowercase hex chars.
fn random_hex_4() -> Result<String, ForgeError> {
    let mut bytes = [0_u8; 4];
    fill(&mut bytes).map_err(|error| ForgeError::Internal(format!("OS RNG failed: {error}")))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// `cell_<8 hex>` — generated once per `.sea-forge/cell.json` (spec-full §7.4).
pub fn cell_id() -> Result<String, ForgeError> {
    Ok(format!("cell_{}", random_hex_4()?))
}

/// `bundle_<8 hex>` — federation bundle identifier.
pub fn bundle_id() -> Result<String, ForgeError> {
    Ok(format!("bundle_{}", random_hex_4()?))
}

pub fn run_id() -> Result<String, ForgeError> {
    timestamped("run")
}
pub fn case_id() -> Result<String, ForgeError> {
    timestamped("case")
}
/// `smsnap_<timestamp>_<6hex>` — self-model snapshot identifier (spec-adlc-thoth §7.6).
pub fn snapshot_id() -> Result<String, ForgeError> {
    timestamped("smsnap")
}
pub fn random_id(prefix: &str) -> Result<String, ForgeError> {
    Ok(format!("{prefix}_{}", random_hex()?))
}
fn timestamped(prefix: &str) -> Result<String, ForgeError> {
    let now = crate::timefmt::now();
    Ok(format!(
        "{prefix}_{:04}{:02}{:02}T{:02}{:02}{:02}Z_{}",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second(),
        random_hex()?
    ))
}
pub fn seq_id(prefix: &str, width: usize, sequence: usize) -> String {
    format!("{prefix}_{sequence:0width$}")
}
pub fn valid_run_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 27
        && &bytes[..4] == b"run_"
        && bytes[4..12].iter().all(u8::is_ascii_digit)
        && bytes[12] == b'T'
        && bytes[13..19].iter().all(u8::is_ascii_digit)
        && bytes[19] == b'Z'
        && bytes[20] == b'_'
        && bytes[21..]
            .iter()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        && crate::timefmt::parse_rfc3339(&format!(
            "{}-{}-{}T{}:{}:{}Z",
            &value[4..8],
            &value[8..10],
            &value[10..12],
            &value[13..15],
            &value[15..17],
            &value[17..19]
        ))
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids_follow_the_persisted_grammar() {
        let run = run_id().unwrap();
        assert!(run.starts_with("run_") && run.len() == 27);
        assert_eq!(seq_id("tev", 4, 1), "tev_0001");
        assert!(valid_run_id(&run));
        assert!(!valid_run_id("run_99999999T999999Z_abcdef"));
    }
}
