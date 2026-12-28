import type { RiskEvaluationSummary } from '#lib/types.ts';

/** Measured local run documented in docs/ML_EVALUATION.md; never a live API result. */
export const OFFLINE_SYNTHETIC_EVALUATION: RiskEvaluationSummary = {
	model_version: 'synthetic-session-iforest-1.0.0',
	threshold: null,
	precision: 1,
	recall: 0.4,
	false_positive_rate: 0,
	sample_counts: { train: 280, validation: 160, test: 160, test_anomalous: 40 },
	rules_baseline_note:
		'Offline seed 20261228: validation selected rules due to a 5.8% model false-positive rate versus 0.0% for rules. Held-out rules recall was 40.0% on 40 synthetic anomalies. The illustrative alerts above are separate preview fixtures.',
	is_synthetic_evaluation: true,
	rules_fallback: true
};
