//! Vercel-compatible advisory rules scorer.
//!
//! Mirrors `ml/src/evaluate.py::rules_score`; this module performs no database I/O.
//! Scores never alter access, CRM state, or staff permissions.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SessionFeatures {
    pub record_view_count: f64,
    pub unique_lead_ratio: f64,
    pub pagination_depth_max: f64,
    pub denied_export_attempts: f64,
    pub denied_scope_attempts: f64,
    pub off_hours_fraction: f64,
    pub mean_inter_view_ms: f64,
    pub device_ip_switch_count: f64,
}

#[derive(Clone, Debug, Deserialize)]
struct ParityCase {
    name: String,
    features: SessionFeatures,
    score: u8,
    flagged: bool,
    rules: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RuleExplanation {
    pub code: &'static str,
    pub observed: String,
    pub threshold: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdvisoryScore {
    pub score: u8,
    pub flagged: bool,
    pub advisory_only: bool,
    pub rules: Vec<RuleExplanation>,
}

pub fn validate(features: &SessionFeatures) -> Result<(), &'static str> {
    let values = [
        features.record_view_count,
        features.unique_lead_ratio,
        features.pagination_depth_max,
        features.denied_export_attempts,
        features.denied_scope_attempts,
        features.off_hours_fraction,
        features.mean_inter_view_ms,
        features.device_ip_switch_count,
    ];
    if values.iter().any(|value| !value.is_finite() || *value < 0.0) {
        return Err("features must be finite and non-negative");
    }
    if features.unique_lead_ratio > 1.0 || features.off_hours_fraction > 1.0 {
        return Err("ratio features must be between zero and one");
    }
    for value in [
        features.record_view_count,
        features.pagination_depth_max,
        features.denied_export_attempts,
        features.denied_scope_attempts,
        features.device_ip_switch_count,
    ] {
        if value.fract() != 0.0 {
            return Err("count features must be integers");
        }
    }
    Ok(())
}

pub fn score(features: &SessionFeatures) -> Result<AdvisoryScore, &'static str> {
    validate(features)?;
    let mut rules = Vec::new();
    if features.record_view_count >= 80.0 {
        rules.push(RuleExplanation { code: "high_record_view_count", observed: features.record_view_count.to_string(), threshold: "80".into() });
    }
    if features.pagination_depth_max >= 15.0 {
        rules.push(RuleExplanation { code: "deep_pagination", observed: features.pagination_depth_max.to_string(), threshold: "15".into() });
    }
    if features.denied_export_attempts >= 2.0 {
        rules.push(RuleExplanation { code: "repeated_export_denial", observed: features.denied_export_attempts.to_string(), threshold: "2".into() });
    }
    if features.denied_scope_attempts >= 3.0 {
        rules.push(RuleExplanation { code: "repeated_scope_denial", observed: features.denied_scope_attempts.to_string(), threshold: "3".into() });
    }
    if features.off_hours_fraction >= 0.8 && features.device_ip_switch_count >= 2.0 {
        rules.push(RuleExplanation { code: "off_hours_device_switch", observed: format!("{},{}", features.off_hours_fraction, features.device_ip_switch_count), threshold: "0.8,2".into() });
    }
    let score = rules.len() as u8;
    Ok(AdvisoryScore { score, flagged: score >= 1, advisory_only: true, rules })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_shared_rule_fixtures_have_exact_parity() {
        let fixtures: Vec<ParityCase> = serde_json::from_str(include_str!("../tests/fixtures/rules_parity.json")).unwrap();
        for case in fixtures {
            let actual = score(&case.features).unwrap();
            assert_eq!(actual.score, case.score, "{}", case.name);
            assert_eq!(actual.flagged, case.flagged, "{}", case.name);
            assert_eq!(actual.advisory_only, true, "{}", case.name);
            assert_eq!(actual.rules.iter().map(|r| r.code).collect::<Vec<_>>(), case.rules.iter().map(String::as_str).collect::<Vec<_>>(), "{}", case.name);
        }
    }

    #[test]
    fn invalid_values_fail_closed() {
        let invalid = SessionFeatures {
            record_view_count: 1.0, unique_lead_ratio: 1.2, pagination_depth_max: 0.0,
            denied_export_attempts: 0.0, denied_scope_attempts: 0.0,
            off_hours_fraction: 0.0, mean_inter_view_ms: 1.0, device_ip_switch_count: 0.0,
        };
        assert!(score(&invalid).is_err());
    }
}
