<script lang="ts">
	import StatusState from '#lib/components/StatusState.svelte';
	import { getRiskStatusBadge } from '#lib/utils/riskStatus.ts';
	import type {
		RiskDispositionUpdateValue,
		RiskEvaluationSummary,
		RiskEvent
	} from '#lib/types.ts';

	let {
		events,
		evaluation = null,
		apiConnected = false,
		loading = false,
		errorMessage = null,
		previewMode = false,
		updatingId = null,
		dispositionFeedback = null,
		dispositionError = null,
		onChangeDisposition,
		onRetry
	}: {
		events: RiskEvent[];
		evaluation?: RiskEvaluationSummary | null;
		apiConnected?: boolean;
		loading?: boolean;
		errorMessage?: string | null;
		previewMode?: boolean;
		updatingId?: string | null;
		dispositionFeedback?: string | null;
		dispositionError?: string | null;
		onChangeDisposition: (id: string, disposition: RiskDispositionUpdateValue) => void;
		onRetry?: () => void;
	} = $props();

	let dispositionFilter = $state<RiskEvent['disposition'] | 'all'>('all');
	let selectedId = $state<string | null>(null);

	let filteredEvents = $derived(
		dispositionFilter === 'all'
			? events
			: events.filter((e) => e.disposition === dispositionFilter)
	);

	let selectedEvent = $derived(
		filteredEvents.find((e) => e.id === selectedId) ?? filteredEvents[0] ?? null
	);
	let openCount = $derived(events.filter((event) => event.disposition === 'open').length);
	let reviewedCount = $derived(events.length - openCount);
	let selectedRules = $derived(
		Array.isArray(selectedEvent?.explanation?.rules)
			? selectedEvent.explanation.rules.filter((rule): rule is string => typeof rule === 'string')
			: []
	);

	let isDenied = $derived(
		Boolean(errorMessage && (errorMessage.startsWith('HTTP 401:') || errorMessage.startsWith('HTTP 403:')))
	);
	let statusBadge = $derived(getRiskStatusBadge({ apiConnected, evaluation, previewMode }));

	function readableKey(key: string): string {
		return key.replaceAll('_', ' ').replace(/\b\w/g, (letter) => letter.toUpperCase());
	}

	function readableValue(value: unknown): string {
		if (Array.isArray(value)) return value.map(readableValue).join(' · ');
		if (value && typeof value === 'object') {
			return Object.entries(value).map(([key, part]) => `${readableKey(key)}: ${readableValue(part)}`).join(', ');
		}
		if (typeof value === 'boolean') return value ? 'Yes' : 'No';
		return String(value);
	}

	function explanationRows(exp: Record<string, unknown>): Array<[string, string]> {
		return Object.entries(exp).filter(([k]) => k !== 'lead_id' && k !== 'student_id').map(([k, v]) => [
			readableKey(k),
			readableValue(v)
		]);
	}

	function formatMetric(value: number | null | undefined): string {
		if (value === null || value === undefined || Number.isNaN(value)) {
			return 'Not measured yet';
		}
		return `${(value * 100).toFixed(1)}%`;
	}
</script>

<section class="risk-workspace" aria-labelledby="risk-heading">
	<div class="section-head">
		<div>
			<p class="eyebrow">Staff-session protection</p>
			<h2 id="risk-heading">Advisory Session Risk Review</h2>
			<p class="muted caption">
				Staff-session telemetry for human review. Alerts do not trigger automatic disciplinary action or student scoring.
			</p>
		</div>
		<div class="header-badges">
			<span class="badge badge-warn">Advisory only · Human review required</span>
			<span class={['badge', statusBadge.tone === 'warn' && 'badge-warn', statusBadge.tone === 'accent' && 'badge-accent']}>{statusBadge.label}</span>
		</div>
	</div>

	{#if !loading && !errorMessage}
		<div class="risk-summary" aria-label="Loaded risk event summary">
			<div><span>Open advisories</span><strong>{openCount}</strong><small>Awaiting review in loaded events</small></div>
			<div><span>Reviewed events</span><strong>{reviewedCount}</strong><small>Acknowledged, benign or escalated</small></div>
			<div><span>Loaded events</span><strong>{events.length}</strong><small>Returned by the manager risk API</small></div>
		</div>
	{/if}

	{#if loading}
		<StatusState kind="loading" message="Loading advisory risk queue..." />
	{:else if errorMessage}
		<StatusState
			kind={isDenied ? 'denied' : 'error'}
			title={isDenied ? 'Risk Review Access Restricted' : 'Risk Queue Status'}
			message={errorMessage}
			{onRetry}
		/>
	{:else}
		<div class="queue-controls">
			<div>
				<h3>Advisory risk events</h3>
				<p class="muted caption">Select a session to inspect its observed features and detection rules.</p>
			</div>
			<div class="field filter-field">
				<label for="risk-disposition-filter">Filter by disposition</label>
				<select id="risk-disposition-filter" bind:value={dispositionFilter}>
					<option value="all">All alerts ({events.length})</option>
					<option value="open">Open</option>
					<option value="acknowledged">Acknowledged</option>
					<option value="benign">Benign</option>
					<option value="escalated">Escalated</option>
				</select>
			</div>
		</div>

		{#if filteredEvents.length === 0}
			<StatusState kind="empty" message="No advisory session alerts match the selected disposition." />
		{:else}
			<div class="risk-grid">
				<ul class="queue-list" aria-label="Advisory risk queue">
					{#each filteredEvents as evt (evt.id)}
						<li>
							<button
								type="button"
								class={['queue-item', selectedEvent?.id === evt.id && 'selected']}
								aria-pressed={selectedEvent?.id === evt.id}
								onclick={() => (selectedId = evt.id)}
							>
								<div class="item-top">
									<strong>Session <span class="mono">{evt.session_id.slice(0, 8)}</span></strong>
									<span class="badge badge-accent">{evt.score.toFixed(0)} {evt.score === 1 ? 'rule' : 'rules'}</span>
								</div>
								<div class="item-meta">
									<span>{new Date(evt.created_at).toLocaleString()}</span>
									<span class="badge">{evt.disposition}</span>
								</div>
							</button>
						</li>
					{/each}
				</ul>

				{#if selectedEvent}
					<div class="detail-panel" aria-live="polite">
						<div class="detail-head">
							<div>
								<p class="eyebrow">Selected advisory event</p>
								<h3>Observed Session Context</h3>
								<p class="muted sub">
									Rule version: <strong>{selectedEvent.model_version}</strong> · Logged{' '}
									{new Date(selectedEvent.created_at).toLocaleString()}
								</p>
							</div>
							<span class="badge badge-accent">{selectedEvent.disposition}</span>
						</div>

						<div class="rule-panel">
							<h4>Triggered detection rules</h4>
							{#if selectedRules.length > 0}
								<ul>{#each selectedRules as rule}<li>{readableKey(rule)}</li>{/each}</ul>
							{:else}
								<p>No named rule list was returned for this event.</p>
							{/if}
						</div>
						<h4 class="features-heading">Observed feature values</h4>
						<dl class="feature-grid">
							{#each explanationRows(selectedEvent.explanation) as [label, val]}
								<div class="feature-row">
									<dt>{label}</dt>
									<dd>{val}</dd>
								</div>
							{/each}
						</dl>

						<div class="disposition-actions" role="group" aria-label="Manager review disposition">
							<button
								type="button"
								class="btn btn-secondary"
								disabled={updatingId === selectedEvent.id}
								onclick={() => onChangeDisposition(selectedEvent.id, 'acknowledged')}
							>
								Acknowledge
							</button>
							<button
								type="button"
								class="btn btn-secondary"
								disabled={updatingId === selectedEvent.id}
								onclick={() => onChangeDisposition(selectedEvent.id, 'benign')}
							>
								Mark Benign
							</button>
							<button
								type="button"
								class="btn btn-secondary"
								disabled={updatingId === selectedEvent.id}
								onclick={() => onChangeDisposition(selectedEvent.id, 'escalated')}
							>
								Escalate for Review
							</button>
						</div>

						{#if dispositionFeedback}
							<p class="alert alert-ok feedback" role="status">{dispositionFeedback}</p>
						{/if}
						{#if dispositionError}
							<p class="alert alert-warn feedback" role="alert">{dispositionError}</p>
						{/if}
					</div>
				{/if}
			</div>
		{/if}
	{/if}

	<div class="eval-card">
		<div class="eval-head">
			<h3>Held-Out Evaluation Summary</h3>
			<span class="badge">Synthetic Evaluation Only</span>
		</div>
		<p class="muted caption">
			Synthetic held-out evaluation measures behaviour on generated session fixtures and does not
			measure production effectiveness.
		</p>
		{#if previewMode && evaluation}
			<p class="muted caption">Offline measured result from seed 20261228; the illustrative alert cards above do not come from this model run.</p>
		{/if}
		{#if evaluation}
			<dl class="eval-grid">
				<div>
					<dt>Precision</dt>
					<dd>{formatMetric(evaluation.precision)}</dd>
				</div>
				<div>
					<dt>Recall</dt>
					<dd>{formatMetric(evaluation.recall)}</dd>
				</div>
				<div>
					<dt>False Positive Rate</dt>
					<dd>{formatMetric(evaluation.false_positive_rate)}</dd>
				</div>
				<div>
					<dt>Threshold</dt>
					<dd>{evaluation.threshold !== null ? evaluation.threshold.toFixed(3) : 'Not set'}</dd>
				</div>
			</dl>
			{#if evaluation.rules_baseline_note}
				<p class="muted eval-note">{evaluation.rules_baseline_note}</p>
			{/if}
		{:else}
			<p class="muted eval-note">
				No measured evaluation metrics were returned by the live risk API. The local synthetic
				Phase 6 experiment is documented separately in `docs/ML_EVALUATION.md`.
			</p>
		{/if}
	</div>
</section>

<style>
	.risk-workspace { display: grid; gap: 1rem; }
	.eyebrow { margin: 0 0 .35rem; color: var(--primary-ink); text-transform: uppercase; letter-spacing: .08em; font-size: 11px; font-weight: 700; }
	.header-badges { display: flex; align-items: center; gap: .5rem; flex-wrap: wrap; }
	.risk-summary { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: .75rem; }
	.risk-summary > div { display: grid; gap: .25rem; padding: 1rem 1.15rem; border: 1px solid var(--border); border-radius: var(--radius); background: var(--card); }
	.risk-summary span { color: var(--text-muted); text-transform: uppercase; letter-spacing: .04em; font-size: 11px; font-weight: 700; }
	.risk-summary strong { color: var(--text); font-size: 26px; font-weight: 650; font-variant-numeric: tabular-nums; line-height: 1.2; }
	.risk-summary small { color: var(--text-muted); font-size: 11px; }
	h2 {
		margin: 0;
		font-size: 1.1rem;
	}

	h3 {
		margin: 0;
		font-size: 0.96rem;
	}

	.section-head {
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 1.15rem;
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 0.75rem;
		flex-wrap: wrap;
		margin-bottom: 0;
	}

	.caption {
		margin: 0.2rem 0 0;
		font-size: 0.8125rem;
	}

	.queue-controls {
		display: flex;
		align-items: end;
		justify-content: space-between;
		gap: 1rem;
		flex-wrap: wrap;
		margin-bottom: 0;
		padding: .9rem 1rem;
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	.filter-field {
		max-width: 240px;
	}

	.risk-grid {
		display: grid;
		grid-template-columns: minmax(280px, 1.05fr) minmax(0, 1fr);
		gap: 0.9rem;
		align-items: start;
	}

	@media (max-width: 900px) {
		.risk-grid {
			grid-template-columns: 1fr;
		}
	}

	.queue-list {
		list-style: none;
		padding: 0;
		margin: 0;
		display: flex;
		flex-direction: column;
		gap: 0;
		background: var(--card);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		overflow: hidden;
	}

	.queue-item {
		width: 100%;
		text-align: left;
		background: var(--card);
		border: 0;
		border-bottom: 1px solid var(--border);
		border-radius: 0;
		padding: .9rem 1rem;
		cursor: pointer;
		font: inherit;
		color: inherit;
		transition: border-color 0.15s ease, background-color 0.15s ease;
	}

	.queue-item:hover {
		background: var(--bg);
	}

	.queue-item.selected {
		background: var(--primary-soft);
		box-shadow: inset 3px 0 0 var(--primary);
	}

	.item-top,
	.item-meta {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.4rem;
		flex-wrap: wrap;
	}

	.item-meta {
		margin-top: 0.35rem;
		font-size: 0.78rem;
		color: var(--text-muted);
	}

	.detail-panel {
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 1rem;
		background: var(--card);
	}

	.detail-head {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		gap: 0.5rem;
	}

	.sub {
		margin: 0.2rem 0 0;
		font-size: 0.78rem;
	}

	.feature-grid {
		margin: 0.85rem 0 0;
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: .5rem;
	}

	.feature-row {
		display: grid;
		gap: .25rem;
		font-size: 0.84rem;
		padding: .6rem;
		border: 1px solid var(--border);
		border-radius: 8px;
		background: var(--surface-subtle);
		min-width: 0;
	}

	dt {
		text-transform: capitalize;
		color: var(--text-muted);
	}

	dd {
		margin: 0;
		font-weight: 600;
		text-align: left;
		overflow-wrap: anywhere;
	}
	.rule-panel { margin-top: 1rem; padding: .85rem; border: 1px solid var(--border); border-radius: 8px; background: var(--surface-subtle); }
	.rule-panel h4, .features-heading { margin: 0; color: var(--text-muted); text-transform: uppercase; letter-spacing: .05em; font-size: 11px; }
	.rule-panel ul { margin: .6rem 0 0; padding-left: 1.1rem; }
	.rule-panel li { margin-top: .25rem; font-weight: 600; }
	.rule-panel p { margin: .5rem 0 0; color: var(--text-muted); font-size: 12px; }
	.features-heading { margin-top: 1rem; }

	.disposition-actions {
		margin-top: 0.85rem;
		display: flex;
		gap: 0.45rem;
		flex-wrap: wrap;
	}

	.feedback {
		margin: 0.75rem 0 0;
	}

	.eval-card {
		padding: 1rem;
		border: 1px solid var(--border);
		border-radius: var(--radius);
		background: var(--card);
	}

	.eval-head {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.eval-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(120px, 1fr));
		gap: 0.6rem;
		margin: 0.75rem 0 0;
	}

	.eval-grid dt {
		font-size: 0.72rem;
		text-transform: uppercase;
	}

	.eval-grid dd {
		text-align: left;
		margin-top: 0.15rem;
	}

	.eval-note {
		margin: 0.65rem 0 0;
		font-size: 0.82rem;
	}
	@media (max-width: 620px) { .risk-summary, .feature-grid { grid-template-columns: 1fr; } }
</style>
