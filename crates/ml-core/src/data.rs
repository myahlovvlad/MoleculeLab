//! Scientific Data Hub: bounded offline PUG REST fixture ingestion; network adapter deliberately deferred.
use crate::{provenance::bytes_sha256, CoreError, ErrorCode, Result};
use serde::{Deserialize, Serialize};

const MAX_RAW_BYTES: usize = 1024 * 1024;
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceRecord {
    pub source: String,
    pub source_id: String,
    pub source_url: String,
    pub retrieved_at: String,
    pub raw_sha256: String,
    pub molecular_formula_reported: String,
    pub molecular_weight_reported_da: f64,
    pub scientific_scope: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Response { property_table: PropertyTable }
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct PropertyTable { properties: Vec<Record> }
#[derive(Deserialize)]
struct Record {
    #[serde(rename = "CID")] cid: u64,
    #[serde(rename = "MolecularFormula")] formula: String,
    // PUG REST may serialize this property as a string or JSON number.
    #[serde(rename = "MolecularWeight")] weight: serde_json::Value,
}

pub fn pubchem_url(cid: u64) -> Result<String> {
    if cid == 0 { return Err(CoreError::new(ErrorCode::InvalidInput, "CID must be positive")); }
    Ok(format!("https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/cid/{cid}/property/MolecularFormula,MolecularWeight/JSON"))
}

pub fn parse_pubchem_properties(cid: u64, retrieved_at: &str, raw: &[u8]) -> Result<SourceRecord> {
    let source_url = pubchem_url(cid)?;
    if raw.len() > MAX_RAW_BYTES || retrieved_at.trim().is_empty() {
        return Err(CoreError::new(ErrorCode::InvalidInput, "Raw response exceeds limit or retrieval time missing"));
    }
    let response: Response = serde_json::from_slice(raw).map_err(|e| CoreError::new(ErrorCode::InvalidInput, format!("PUG REST response schema: {e}")))?;
    if response.property_table.properties.len() != 1 {
        return Err(CoreError::new(ErrorCode::InvalidInput, "Expected exactly one property record"));
    }
    let p = &response.property_table.properties[0];
    let weight = p.weight.as_f64().or_else(|| p.weight.as_str()?.parse().ok())
        .filter(|w| w.is_finite() && *w > 0.0)
        .ok_or_else(|| CoreError::new(ErrorCode::InvalidInput, "Missing or invalid reported molecular weight"))?;
    if p.cid != cid || p.formula.trim().is_empty() {
        return Err(CoreError::new(ErrorCode::InvalidInput, "CID mismatch or empty formula"));
    }
    Ok(SourceRecord { source: "PubChem".into(), source_id: cid.to_string(), source_url,
        retrieved_at: retrieved_at.into(), raw_sha256: bytes_sha256(raw),
        molecular_formula_reported: p.formula.clone(), molecular_weight_reported_da: weight,
        scientific_scope: "Source-reported properties, not recalculated; retrieval timestamp is caller-supplied; fixture does not prove online access".into() })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_fixture() {
        let raw = include_bytes!("../../../fixtures/pubchem_water_synthetic.json");
        let r = parse_pubchem_properties(962, "fixture", raw).unwrap();
        assert_eq!(r.molecular_formula_reported, "H2O");
        assert_eq!(r.raw_sha256, bytes_sha256(raw));
        assert!(parse_pubchem_properties(1, "fixture", raw).is_err());
    }
    #[test]
    fn malformed_response_rejected() {
        assert!(parse_pubchem_properties(962, "fixture", b"<html>rate limited</html>").is_err());
    }
}
