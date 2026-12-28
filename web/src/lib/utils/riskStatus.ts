import type { RiskEvaluationSummary } from '#lib/types.ts';

export type RiskStatusBadge = {
	label: string;
	tone: 'accent' | 'warn' | 'neutral';
};

export function getRiskStatusBadge({
	apiConnected,
	evaluation,
	previewMode
}: {
	apiConnected: boolean;
	evaluation: RiskEvaluationSummary | null;
	previewMode: boolean;
}): RiskStatusBadge {
	if (evaluation?.rules_fallback) return { label: 'Rules-Only Fallback', tone: 'warn' };
	if (evaluation) return { label: `Model: ${evaluation.model_version}`, tone: 'accent' };
	if (apiConnected && !previewMode) {
		return { label: 'Live Risk API: advisory; synthetic reference', tone: 'accent' };
	}
	return {
		label: `Model Status: ${previewMode ? 'Preview Fixture' : 'Pending Backend'}`,
		tone: 'neutral'
	};
}
